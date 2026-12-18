//! Single-use Native Messaging relay. No vault access or storage.
use nacar::*;
use std::{
    fs::OpenOptions,
    io::{self, Read, Write},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
};
use windows_sys::Win32::System::{Console::*, Pipes::*};
use zeroize::Zeroizing;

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
        image(a)
            .and_then(|p| p.file_name().map(|n| n.to_ascii_lowercase()))
            .is_some_and(|p| p == "chrome.exe" || p == "msedge.exe" || p == "brave.exe")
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
        .open(pipe())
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
