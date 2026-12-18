use sha2::{Digest, Sha256};
use std::{env, ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    Security::{
        GetTokenInformation, TOKEN_QUERY, TOKEN_STATISTICS, TokenSessionId, TokenStatistics,
    },
    System::Threading::*,
};

pub const ORIGIN: &str = "chrome-extension://pjcdhfhlnebhjnkbgghaldnalemdamgg/";
pub const HOST: &str = "local.nacar.assistant";
pub fn app_dir() -> PathBuf {
    env::current_exe().unwrap().parent().unwrap().into()
}
// Installations in Program Files can be shared. Check the logon LUID and
// terminal session on the same process handle that supplies the image path.
// A pipe name is only for routing, never proof of the caller's identity.
fn logon(process: HANDLE) -> Option<[u8; 12]> {
    let mut token = std::ptr::null_mut();
    let mut stats = TOKEN_STATISTICS::default();
    let mut session = 0u32;
    let mut n = 0;
    unsafe {
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let ok = GetTokenInformation(
            token,
            TokenStatistics,
            (&raw mut stats).cast(),
            size_of_val(&stats) as u32,
            &mut n,
        ) != 0
            && n as usize == size_of_val(&stats)
            && GetTokenInformation(
                token,
                TokenSessionId,
                (&raw mut session).cast(),
                size_of_val(&session) as u32,
                &mut n,
            ) != 0
            && n as usize == size_of_val(&session);
        CloseHandle(token);
        if !ok {
            return None;
        }
    }
    let mut stamp = [0; 12];
    stamp[..4].copy_from_slice(&stats.AuthenticationId.HighPart.to_le_bytes());
    stamp[4..8].copy_from_slice(&stats.AuthenticationId.LowPart.to_le_bytes());
    stamp[8..].copy_from_slice(&session.to_le_bytes());
    Some(stamp)
}
fn local_logon() -> Option<[u8; 12]> {
    logon(unsafe { GetCurrentProcess() })
}
pub fn pipe() -> std::io::Result<String> {
    let stamp = local_logon().ok_or(std::io::ErrorKind::PermissionDenied)?;
    Ok(pipe_for(stamp))
}
fn pipe_for(stamp: [u8; 12]) -> String {
    let digest = Sha256::new()
        .chain_update(stamp)
        .chain_update(app_dir().to_string_lossy().to_lowercase().as_bytes())
        .finalize();
    format!(
        r"\\.\pipe\Nacar-{}",
        data_encoding::HEXLOWER.encode(&digest[..16])
    )
}
pub fn image(pid: u32) -> Option<PathBuf> {
    let stamp = local_logon()?;
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        if logon(h) != Some(stamp) {
            CloseHandle(h);
            return None;
        }
        let mut size = 32768;
        let mut path = vec![0u16; size as usize];
        let ok = QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut size);
        CloseHandle(h);
        (ok != 0).then(|| PathBuf::from(OsString::from_wide(&path[..size as usize])))
    }
}
pub fn peer(pid: u32, file: &str) -> bool {
    let Some(p) = image(pid).and_then(|p| p.canonicalize().ok()) else {
        return false;
    };
    app_dir().join(file).canonicalize().is_ok_and(|f| p == f)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_messages_are_scoped_to_the_windows_logon() {
        let stamp = local_logon().unwrap();
        assert_eq!(pipe().unwrap(), pipe_for(stamp));
        assert!(image(std::process::id()).is_some());
        assert!(image(0).is_none());
        for i in [0, 4, 8] {
            let mut other = stamp;
            other[i] ^= 1;
            assert_ne!(pipe_for(stamp), pipe_for(other));
        }
    }
}
