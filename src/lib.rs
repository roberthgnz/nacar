use sha2::{Digest, Sha256};
use std::{env, ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::*};

pub const ORIGIN: &str = "chrome-extension://pjcdhfhlnebhjnkbgghaldnalemdamgg/";
pub const HOST: &str = "local.nacar.assistant";
pub fn app_dir() -> PathBuf {
    env::current_exe().unwrap().parent().unwrap().into()
}
pub fn pipe() -> String {
    let digest = Sha256::digest(app_dir().to_string_lossy().to_lowercase().as_bytes());
    format!(
        r"\\.\pipe\Nacar-{}",
        data_encoding::HEXLOWER.encode(&digest[..16])
    )
}
pub fn image(pid: u32) -> Option<PathBuf> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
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
