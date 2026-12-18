//! Windows Hello quick unlock. Only the wrapped key lives through a soft lock.
//! CNG owns the non-exportable RSA key. No master password or cache on disk.
use crate::vault::{Key, Res, random};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use std::time::{Duration, Instant};
use windows_sys::{
    Win32::{Foundation::*, Security::Cryptography::*},
    core::{PCWSTR, w},
};
use zeroize::Zeroizing;

fn key_name() -> Res<Vec<u16>> {
    use windows_sys::Win32::Security::{
        Authorization::ConvertSidToStringSidW, GetTokenInformation, TOKEN_USER, TokenUser,
    };
    let mut buffer = [0usize; 128];
    let mut n = 0;
    // GetCurrentProcessToken() is a pseudo-handle, never closed.
    unsafe {
        if GetTokenInformation(
            (-4isize) as HANDLE,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            std::mem::size_of_val(&buffer) as _,
            &mut n,
        ) == 0
        {
            return Err(ERROR);
        }
        let token = &*buffer.as_ptr().cast::<TOKEN_USER>();
        let mut raw = std::ptr::null_mut();
        if ConvertSidToStringSidW(token.User.Sid, &mut raw) == 0 || raw.is_null() {
            return Err(ERROR);
        }
        let mut result = Vec::new();
        while *raw.add(result.len()) != 0 {
            result.push(*raw.add(result.len()));
        }
        LocalFree(raw.cast());
        result.extend("//Nacar//QuickUnlock.v1".encode_utf16().chain([0]));
        Ok(result)
    }
}
const CACHE: PCWSTR = w!("NgcCacheType");
const GESTURE: PCWSTR = w!("PinCacheIsGestureRequired");
const ERROR: &str = "Windows Hello no está disponible o se canceló la verificación.";
struct Handle(usize);
impl Drop for Handle {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                NCryptFreeObject(self.0);
            }
        }
    }
}
#[track_caller]
fn check(hr: i32) -> Res<()> {
    #[cfg(test)]
    if hr != 0 {
        eprintln!("CNG {hr:08x} at {}", std::panic::Location::caller());
    }
    (hr == 0).then_some(()).ok_or(ERROR)
}
impl Handle {
    fn set(&self, prop: PCWSTR, bytes: &[u8]) -> Res<()> {
        if prop == NCRYPT_WINDOW_HANDLE_PROPERTY && bytes.iter().all(|b| *b == 0) {
            return Ok(());
        }
        // All property values are copied by CNG during the call.
        check(unsafe { NCryptSetProperty(self.0, prop, bytes.as_ptr(), bytes.len() as u32, 0) })
    }
    fn get(&self, prop: PCWSTR) -> Res<u32> {
        let mut bytes = [0u8; 4];
        let mut len = 0;
        check(unsafe { NCryptGetProperty(self.0, prop, bytes.as_mut_ptr(), 4, &mut len, 0) })?;
        if len != 4 {
            return Err(ERROR);
        }
        Ok(u32::from_ne_bytes(bytes))
    }
    fn acquire(hwnd: HWND, create: bool) -> Res<Self> {
        let name = key_name()?;
        let mut provider = Handle(0);
        let mut key = Handle(0);
        // Only the Microsoft Passport KSP is acceptable. Never overwrite another key.
        unsafe {
            check(NCryptOpenStorageProvider(
                &mut provider.0,
                MS_NGC_KEY_STORAGE_PROVIDER,
                0,
            ))?;
            let result = NCryptOpenKey(
                provider.0,
                &mut key.0,
                name.as_ptr(),
                0,
                if create { NCRYPT_SILENT_FLAG } else { 0 },
            );
            if create && matches!(result, NTE_BAD_KEYSET | NTE_NO_KEY | NTE_NOT_FOUND) {
                check(NCryptCreatePersistedKey(
                    provider.0,
                    &mut key.0,
                    BCRYPT_RSA_ALGORITHM,
                    name.as_ptr(),
                    0,
                    0,
                ))?;
                key.set(
                    NCRYPT_WINDOW_HANDLE_PROPERTY,
                    &(hwnd as usize).to_ne_bytes(),
                )?;
                key.set(NCRYPT_LENGTH_PROPERTY, &2048u32.to_ne_bytes())?;
                key.set(
                    NCRYPT_KEY_USAGE_PROPERTY,
                    &NCRYPT_ALLOW_DECRYPT_FLAG.to_ne_bytes(),
                )?;
                key.set(CACHE, &1u32.to_ne_bytes())?;
                check(NCryptFinalizeKey(key.0, 0))?;
            } else {
                check(result)?;
            }
        }
        let usage = key.get(NCRYPT_KEY_USAGE_PROPERTY)?;
        if key.get(CACHE)? != 1
            || usage & (NCRYPT_ALLOW_DECRYPT_FLAG | NCRYPT_ALLOW_KEY_IMPORT_FLAG)
                != NCRYPT_ALLOW_DECRYPT_FLAG
            || key.get(NCRYPT_LENGTH_PROPERTY)? != 2048
        {
            return Err(ERROR);
        }
        key.set(
            NCRYPT_WINDOW_HANDLE_PROPERTY,
            &(hwnd as usize).to_ne_bytes(),
        )?;
        Ok(key)
    }
    fn apply(&self, encrypt: bool, input: &[u8]) -> Res<Zeroizing<Vec<u8>>> {
        #[cfg(test)]
        eprintln!("CNG encrypt={encrypt}");
        let f = if encrypt {
            NCryptEncrypt
        } else {
            NCryptDecrypt
        };
        if !encrypt {
            self.set(GESTURE, &1u32.to_ne_bytes())?;
        }
        // Passport KSP supports RSAES-PKCS1-v1_5 here. Never decrypt external input.
        let mut out = Zeroizing::new(vec![0u8; 256]);
        let mut len = 0;
        // Only a random session secret is wrapped, never the vault key itself.
        check(unsafe {
            f(
                self.0,
                input.as_ptr(),
                input.len() as u32,
                std::ptr::null(),
                out.as_mut_ptr(),
                256,
                &mut len,
                NCRYPT_PAD_PKCS1_FLAG,
            )
        })?;
        if len != if encrypt { 256 } else { 32 } {
            return Err(ERROR);
        }
        out.truncate(len as usize);
        Ok(out)
    }
}

pub struct Session {
    envelope: Zeroizing<Vec<u8>>,
    nonce: [u8; 24],
    sealed: Zeroizing<Vec<u8>>,
    started: Instant,
    pub confirm: bool,
    pub locked_digest: Option<[u8; 32]>,
}
impl Session {
    pub fn enable(hwnd: HWND, secret: &Key, confirm: bool) -> Res<Self> {
        let session_key = Zeroizing::new(random::<32>());
        let envelope = Handle::acquire(hwnd, true)?.apply(true, &session_key[..])?;
        let nonce = random();
        let cipher = XChaCha20Poly1305::new((&*session_key).into());
        let sealed = Zeroizing::new(
            cipher
                .encrypt(
                    XNonce::from_slice(&nonce),
                    Payload {
                        msg: &secret[..],
                        aad: &envelope,
                    },
                )
                .map_err(|_| ERROR)?,
        );
        let session = Self {
            nonce,
            envelope,
            sealed,
            started: Instant::now(),
            confirm,
            locked_digest: None,
        };
        session.verify(hwnd, secret)?;
        Ok(session)
    }
    pub fn deadline(&self) -> Instant {
        self.started + Duration::from_secs(8 * 3600)
    }
    pub fn live(&self) -> bool {
        Instant::now() < self.deadline()
    }
    pub fn unlock(&self, hwnd: HWND) -> Res<Key> {
        if !self.live() {
            return Err(ERROR);
        }
        let session_key = Handle::acquire(hwnd, false)?.apply(false, &self.envelope)?;
        let cipher = XChaCha20Poly1305::new_from_slice(&session_key).map_err(|_| ERROR)?;
        let plain = Zeroizing::new(
            cipher
                .decrypt(
                    XNonce::from_slice(&self.nonce),
                    Payload {
                        msg: &self.sealed,
                        aad: &self.envelope,
                    },
                )
                .map_err(|_| ERROR)?,
        );
        if plain.len() != 32 || !self.live() {
            return Err(ERROR);
        }
        let mut result = Key::default();
        result.copy_from_slice(&plain);
        Ok(result)
    }
    pub fn verify(&self, hwnd: HWND, expected: &Key) -> Res<()> {
        let key = self.unlock(hwnd)?;
        if key[..] != expected[..] {
            return Err(ERROR);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "Interactive Windows Hello enrollment with a synthetic key"]
    fn interactive_session() {
        let key = zeroize::Zeroizing::new(crate::vault::random::<32>());
        let owner = crate::win::TestWindow::new();
        let session = super::Session::enable(owner.0, &key, true).expect("enable Hello");
        session.verify(owner.0, &key).expect("unlock through Hello");
    }
}
