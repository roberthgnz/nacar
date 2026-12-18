//! Single-use Native Messaging relay. No vault access or storage.
use nacar::*;
use std::{
    fs::OpenOptions,
    io::{self, Read, Write},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
};
use windows_sys::Win32::System::{Console::*, Pipes::*};
use zeroize::Zeroizing;

fn signed_image(path: &std::path::Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Security::WinTrust::*;
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: path.as_ptr(),
        ..Default::default()
    };
    let mut policy = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        dwStateAction: WTD_STATEACTION_VERIFY,
        ..Default::default()
    };
    // Path and both backing structures live through VERIFY and CLOSE.
    unsafe {
        let result = WinVerifyTrust(std::ptr::null_mut(), &mut policy, (&raw mut data).cast());
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(std::ptr::null_mut(), &mut policy, (&raw mut data).cast());
        result == 0
    }
}

fn installed_browser(path: &std::path::Path) -> bool {
    const BROWSERS: [&str; 3] = [
        r"Google\Chrome\Application\chrome.exe",
        r"Microsoft\Edge\Application\msedge.exe",
        r"BraveSoftware\Brave-Browser\Application\brave.exe",
    ];
    let Ok(actual) = path.canonicalize() else {
        return false;
    };
    let expected = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(std::path::PathBuf::from)
        .any(|base| {
            BROWSERS.iter().any(|name| {
                base.join(name)
                    .canonicalize()
                    .is_ok_and(|candidate| candidate == actual)
            })
        });
    expected && signed_image(&actual)
}

fn browser() -> bool {
    // Require the real pair of anonymous Chromium pipes, even if a command-line origin is forged.
    unsafe {
        let (mut a, mut b) = (0, 0);
        if GetNamedPipeServerProcessId(GetStdHandle(STD_INPUT_HANDLE), &mut a) == 0
            || GetNamedPipeServerProcessId(GetStdHandle(STD_OUTPUT_HANDLE), &mut b) == 0
            || a != b
        {
            return false;
        }
        image(a).is_some_and(|p| installed_browser(&p))
    }
}
fn recv(mut r: impl Read, limit: usize) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut head = [0; 4];
    r.read_exact(&mut head)?;
    let n = u32::from_le_bytes(head) as usize;
    if n == 0 || n > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut data = Zeroizing::new(vec![0; n]);
    r.read_exact(&mut data)?;
    Ok(data)
}
fn send(mut w: impl Write, data: &[u8]) -> io::Result<()> {
    w.write_all(&(data.len() as u32).to_le_bytes())?;
    w.write_all(data)?;
    w.flush()
}
fn run() -> io::Result<()> {
    if std::env::args().nth(1).as_deref() != Some(ORIGIN) {
        return Ok(());
    }
    let req = recv(io::stdin().lock(), 4096)?;
    if !browser() {
        return send(
            io::stdout().lock(),
            br#"{"error":"Navegador sin verificar."}"#,
        );
    }
    // SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION prevents server impersonation.
    let mut stream = match OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(0x00110000)
        .open(pipe()?)
    {
        Ok(s) => s,
        Err(_) => return send(
            io::stdout().lock(),
            br#"{"error":"Abre la app de escritorio de N\u00e1car e int\u00e9ntalo de nuevo."}"#,
        ),
    };
    let mut pid = 0;
    if unsafe { GetNamedPipeServerProcessId(stream.as_raw_handle(), &mut pid) } == 0
        || !peer(pid, "Nacar.exe")
    {
        return Ok(());
    }
    unsafe {
        AllowSetForegroundWindow(pid);
    }
    send(&mut stream, &req)?;
    let data = recv(stream, 65536)?;
    send(io::stdout().lock(), &data)
}
use windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
fn main() {
    let _ = run();
}

#[cfg(test)]
mod tests {
    #[test]
    fn refuses_unrelated_executable() {
        let own = std::env::current_exe().unwrap();
        assert!(!super::installed_browser(&own));
    }
    #[test]
    #[ignore = "Optional check on a machine with signed Google Chrome installed"]
    fn accepts_installed_chrome() {
        let path = std::path::PathBuf::from(std::env::var_os("ProgramFiles").unwrap())
            .join(r"Google\Chrome\Application\chrome.exe");
        assert!(super::installed_browser(&path));
    }
}
