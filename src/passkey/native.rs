//! Windows WebAuthn plugin ABI (webauthnplugin.h, webauthn.h API v9).
//! Resolve optional APIs lazily so old Windows installations can still open vaults.
use super::*;
use std::{
    ptr::{null, null_mut},
    sync::OnceLock,
};
use windows_sys::{
    Win32::{
        Networking::WindowsWebServices::*,
        Security::Cryptography::*,
        Storage::Packaging::Appx::GetCurrentPackageFullName,
        System::{Com::CoTaskMemFree, LibraryLoader::*},
    },
    core::{PCWSTR, w},
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
#[track_caller]
fn ok(hr: i32) -> Res<()> {
    #[cfg(test)]
    if hr != 0 {
        eprintln!("WebAuthn {hr:08x} at {}", std::panic::Location::caller());
    }
    (hr == 0).then_some(()).ok_or(ERROR)
}
fn proc(name: &'static [u8]) -> Res<unsafe extern "system" fn() -> isize> {
    static DLL: OnceLock<usize> = OnceLock::new();
    let module = *DLL.get_or_init(|| unsafe {
        LoadLibraryExW(w!("webauthn.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) as usize
    });
    if module == 0 {
        return Err(ERROR);
    }
    unsafe { GetProcAddress(module as _, name.as_ptr()).ok_or(ERROR) }
}
// Signatures below match the Windows SDK. The module reference lives for the process.
macro_rules! api{
    ($name:ident,($($ty:ty),*) -> $out:ty) => {{
        let ptr=proc(concat!(stringify!($name),"\0").as_bytes())?;
        unsafe {std::mem::transmute::<unsafe extern "system" fn()->isize,unsafe extern "system" fn($($ty),*) -> $out>(ptr)}
    }}
}
pub fn packaged() -> bool {
    let mut size = 0;
    unsafe { GetCurrentPackageFullName(&mut size, null_mut()) == 122 && size > 0 }
}
fn supported() -> bool {
    (unsafe { WebAuthNGetApiVersionNumber() >= 9 })
        && proc(b"WebAuthNPluginGetOperationSigningPublicKey\0").is_ok()
}
fn query() -> Res<i32> {
    let f = api!(WebAuthNPluginGetAuthenticatorState,(*const GUID,*mut i32)->i32);
    let mut state = 0;
    ok(unsafe { f(&CLSID, &mut state) })?;
    Ok(state)
}
pub fn enabled() -> bool {
    packaged() && supported() && query() == Ok(1)
}
pub fn state() -> &'static str {
    if !supported() {
        return "unsupported";
    }
    if !packaged() {
        return "portable";
    }
    if !server::READY.load(Ordering::Acquire) {
        return "unavailable";
    }
    match query() {
        Ok(1) => "on",
        Ok(_) => "disabled",
        Err(_) => "off",
    }
}
#[repr(C)]
struct Options {
    name: PCWSTR,
    clsid: *const GUID,
    rp: PCWSTR,
    light: PCWSTR,
    dark: PCWSTR,
    len: u32,
    info: *const u8,
    count: u32,
    sites: *const PCWSTR,
}
#[repr(C)]
struct Buffer {
    len: u32,
    ptr: *mut u8,
}
pub fn register(on: bool) -> Res<()> {
    if !packaged() || !supported() || !server::READY.load(Ordering::Acquire) {
        return Err(ERROR);
    }
    if !on {
        let remove = api!(WebAuthNPluginRemoveAuthenticator,(*const GUID)->i32);
        return ok(unsafe { remove(&CLSID) });
    }
    // authenticatorGetInfo. ES256, internal, resident, UP and UV. No PRF advertised.
    let mut info = b"\xa5\x01\x82\x68FIDO_2_0\x68FIDO_2_1\x03\x50".to_vec();
    info.extend(AAGUID);
    info.extend(b"\x04\xa3\x62rk\xf5\x62up\xf5\x62uv\xf5\x09\x81\x68internal\x0a\x81\xa2\x63alg\x26\x64type\x6apublic-key");
    let opts = Options {
        name: w!("Nácar"),
        clsid: &CLSID,
        rp: w!("vault.nacar.invalid"),
        light: null(),
        dark: null(),
        len: info.len() as _,
        info: info.as_ptr(),
        count: 0,
        sites: null(),
    };
    let add = api!(WebAuthNPluginAddAuthenticator,(*const Options,*mut *mut Buffer)->i32);
    let free = api!(WebAuthNPluginFreeAddAuthenticatorResponse,(*mut Buffer)->());
    let mut output = null_mut();
    let status = unsafe { add(&opts, &mut output) };
    if !output.is_null() {
        unsafe { free(output) }
    }
    ok(status)
}
#[repr(C)]
struct Metadata {
    id_len: u32,
    id: *const u8,
    rp: PCWSTR,
    title: PCWSTR,
    user_len: u32,
    user: *const u8,
    name: PCWSTR,
    display: PCWSTR,
}
pub fn sync(list: &[Credential]) -> Res<()> {
    if !packaged() || !supported() || query().is_err() {
        return Err(ERROR);
    }
    let clear = api!(WebAuthNPluginAuthenticatorRemoveAllCredentials,(*const GUID)->i32);
    let add =
        api!(WebAuthNPluginAuthenticatorAddCredentials,(*const GUID,u32,*const Metadata)->i32);
    let strings: Vec<_> = list.iter().map(|c| (wide(&c.rp), wide(&c.name))).collect();
    let meta: Vec<_> = list
        .iter()
        .zip(&strings)
        .map(|(c, (rp, name))| Metadata {
            id_len: 32,
            id: c.id.as_ptr(),
            rp: rp.as_ptr(),
            title: rp.as_ptr(),
            user_len: c.user.len() as _,
            user: c.user.as_ptr(),
            name: name.as_ptr(),
            display: name.as_ptr(),
        })
        .collect();
    ok(unsafe { clear(&CLSID) })?;
    if !meta.is_empty() {
        ok(unsafe { add(&CLSID, meta.len() as _, meta.as_ptr()) })?;
    }
    Ok(())
}
unsafe fn bounded<'a>(p: *const u8, n: u32, max: u32) -> Res<&'a [u8]> {
    if p.is_null() || n == 0 || n > max {
        return Err(ERROR);
    }
    Ok(unsafe { std::slice::from_raw_parts(p, n as usize) })
}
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
fn verify(public: &[u8], message: &[u8], signature: &[u8]) -> Res<()> {
    let mut ksp = Handle(0);
    let mut key = Handle(0);
    let digest = Sha256::digest(message);
    let padding = BCRYPT_PSS_PADDING_INFO {
        pszAlgId: BCRYPT_SHA256_ALGORITHM,
        cbSalt: 32,
    };
    let (ptr, flags) = if public.starts_with(&BCRYPT_RSAPUBLIC_MAGIC.to_le_bytes()) {
        ((&raw const padding).cast(), NCRYPT_PAD_PSS_FLAG)
    } else {
        (null(), 0)
    };
    // The operation/UV keys come from Windows, never from a requesting COM client.
    unsafe {
        ok(NCryptOpenStorageProvider(&mut ksp.0, null(), 0))?;
        ok(NCryptImportKey(
            ksp.0,
            0,
            BCRYPT_PUBLIC_KEY_BLOB,
            null(),
            &mut key.0,
            public.as_ptr(),
            public.len() as _,
            0,
        ))?;
        ok(NCryptVerifySignature(
            key.0,
            ptr,
            digest.as_ptr(),
            32,
            signature.as_ptr(),
            signature.len() as _,
            flags,
        ))
    }
}
fn public(uv: bool) -> Res<Vec<u8>> {
    let f = if uv {
        api!(WebAuthNPluginGetUserVerificationPublicKey,(*const GUID,*mut u32,*mut *mut u8)->i32)
    } else {
        api!(WebAuthNPluginGetOperationSigningPublicKey,(*const GUID,*mut u32,*mut *mut u8)->i32)
    };
    let free = api!(WebAuthNPluginFreePublicKeyResponse,(*mut u8)->());
    let mut key = null_mut();
    let mut size = 0;
    unsafe {
        ok(f(&CLSID, &mut size, &mut key))?;
        let copy = bounded(key, size, 16384).map(<[u8]>::to_vec);
        if !key.is_null() {
            free(key)
        }
        copy
    }
}
pub fn verify_request(data: &[u8], sig: &[u8]) -> Res<()> {
    if !enabled() {
        return Err(ERROR);
    }
    verify(&public(false)?, data, sig)
}
#[repr(C)]
struct UserCheck {
    hwnd: HWND,
    tx: *const GUID,
    user: PCWSTR,
    hint: PCWSTR,
}
pub fn verify_user(hwnd: HWND, tx: &GUID, name: &str, rp: &str, data: &[u8]) -> Res<()> {
    let key = public(true)?;
    let f =
        api!(WebAuthNPluginPerformUserVerification,(*const UserCheck,*mut u32,*mut *mut u8)->i32);
    let free = api!(WebAuthNPluginFreeUserVerificationResponse,(*mut u8)->());
    let mut size = 0;
    let mut ptr = null_mut();
    let (user, hint) = (wide(name), wide(rp));
    let input = UserCheck {
        hwnd,
        tx,
        user: user.as_ptr(),
        hint: hint.as_ptr(),
    };
    unsafe {
        ok(f(&input, &mut size, &mut ptr))?;
        let result = bounded(ptr, size, 4096).and_then(|s| verify(&key, data, s));
        if !ptr.is_null() {
            free(ptr)
        }
        result
    }
}

// Only read the immutable SDK prefixes that the OS decoders return.
#[repr(C)]
struct Get {
    version: u32,
    site: PCWSTR,
    rp: Buffer,
    hash: Buffer,
    list: WEBAUTHN_CREDENTIAL_LIST,
}
// Make has no alignment gap between version and cbRpId, unlike a nested Buffer.
#[repr(C)]
struct MakePrefix {
    version: u32,
    rp_len: u32,
    rp: *mut u8,
    hash: Buffer,
    site: *const WEBAUTHN_RP_ENTITY_INFORMATION,
    user: *const WEBAUTHN_USER_ENTITY_INFORMATION,
    algs: WEBAUTHN_COSE_CREDENTIAL_PARAMETERS,
    list: WEBAUTHN_CREDENTIAL_LIST,
}
unsafe fn text(ptr: PCWSTR) -> Res<String> {
    if ptr.is_null() {
        return Err(ERROR);
    }
    for n in 0..=256 {
        if unsafe { *ptr.add(n) } == 0 {
            return String::from_utf16(unsafe { std::slice::from_raw_parts(ptr, n) })
                .map_err(|_| ERROR);
        }
    }
    Err(ERROR)
}
unsafe fn operation(rp: &Buffer, hash: &Buffer, list: &WEBAUTHN_CREDENTIAL_LIST) -> Res<Operation> {
    let rp = std::str::from_utf8(unsafe { bounded(rp.ptr, rp.len, 253)? })
        .map_err(|_| ERROR)?
        .to_owned();
    if !valid_rp(&rp) || hash.len != 32 || list.cCredentials > 256 {
        return Err(ERROR);
    }
    let hash = unsafe { bounded(hash.ptr, hash.len, 32)? }
        .try_into()
        .map_err(|_| ERROR)?;
    let mut ids = Vec::new();
    if list.cCredentials > 0 {
        if list.ppCredentials.is_null() {
            return Err(ERROR);
        }
        for ptr in
            unsafe { std::slice::from_raw_parts(list.ppCredentials, list.cCredentials as usize) }
        {
            let entry = unsafe { ptr.as_ref() }.ok_or(ERROR)?;
            ids.push(unsafe { bounded(entry.pbId, entry.cbId, 1024)? }.to_vec())
        }
    }
    Ok(Operation {
        rp,
        hash,
        ids,
        make: None,
    })
}
pub fn decode(make: bool, input: &[u8]) -> Res<Operation> {
    if input.is_empty() || input.len() > 65536 {
        return Err(ERROR);
    }
    if make {
        let f = api!(WebAuthNDecodeMakeCredentialRequest,(u32,*const u8,*mut *mut MakePrefix)->i32);
        let free = api!(WebAuthNFreeDecodedMakeCredentialRequest,(*mut MakePrefix)->());
        let mut ptr = null_mut();
        ok(unsafe { f(input.len() as _, input.as_ptr(), &mut ptr) })?;
        let req = unsafe { ptr.as_ref() }.ok_or(ERROR)?;
        let result = (|| unsafe {
            let mut op = operation(
                &Buffer {
                    len: req.rp_len,
                    ptr: req.rp,
                },
                &req.hash,
                &req.list,
            )?;
            let n = req.algs.cCredentialParameters;
            if n == 0
                || n > 128
                || req.algs.pCredentialParameters.is_null()
                || !std::slice::from_raw_parts(req.algs.pCredentialParameters, n as usize)
                    .iter()
                    .any(|a| {
                        a.lAlg == -7 && text(a.pwszCredentialType).as_deref() == Ok("public-key")
                    })
            {
                return Err(ERROR);
            }
            let user = req.user.as_ref().ok_or(ERROR)?;
            let name = text(user.pwszName)?;
            let handle = bounded(user.pbId, user.cbId, 64)?.to_vec();
            if !valid_user(&name, &handle) {
                return Err(ERROR);
            }
            op.make = Some((handle, name));
            Ok(op)
        })();
        unsafe { free(ptr) }
        result
    } else {
        let f = api!(WebAuthNDecodeGetAssertionRequest,(u32,*const u8,*mut *mut Get)->i32);
        let free = api!(WebAuthNFreeDecodedGetAssertionRequest,(*mut Get)->());
        let mut ptr = null_mut();
        ok(unsafe { f(input.len() as _, input.as_ptr(), &mut ptr) })?;
        let req = unsafe { ptr.as_ref() }.ok_or(ERROR)?;
        let result = unsafe { operation(&req.rp, &req.hash, &req.list) };
        unsafe { free(ptr) }
        result
    }
}
fn encode<T>(
    f: unsafe extern "system" fn(*const T, *mut u32, *mut *mut u8) -> i32,
    data: &T,
) -> Res<Vec<u8>> {
    let mut ptr = null_mut();
    let mut size = 0;
    unsafe {
        ok(f(data, &mut size, &mut ptr))?;
        let result = bounded(ptr, size, 65536).map(<[u8]>::to_vec);
        CoTaskMemFree(ptr.cast());
        result
    }
}
pub fn encode_creation(auth: &mut [u8]) -> Res<Vec<u8>> {
    #[repr(C)]
    struct Creation {
        v6: WEBAUTHN_CREDENTIAL_ATTESTATION,
        hmac: usize,
        third: i32,
        transports: u32,
        client: Buffer,
        json: Buffer,
    }
    let f = api!(WebAuthNEncodeMakeCredentialResponse,(*const Creation,*mut u32,*mut *mut u8)->i32);
    let response = WEBAUTHN_CREDENTIAL_ATTESTATION {
        dwVersion: 8,
        pwszFormatType: WEBAUTHN_ATTESTATION_TYPE_NONE,
        cbAuthenticatorData: auth.len() as _,
        pbAuthenticatorData: auth.as_mut_ptr(),
        ..Default::default()
    };
    encode(
        f,
        &Creation {
            v6: response,
            hmac: 0,
            third: 0,
            transports: 0,
            client: Buffer {
                len: 0,
                ptr: null_mut(),
            },
            json: Buffer {
                len: 0,
                ptr: null_mut(),
            },
        },
    )
}
#[repr(C)]
struct Answer {
    assertion: WEBAUTHN_ASSERTION,
    // windows-sys 0.61 ends at assertion v5. WebAuthn API v9 embeds the v6 tail.
    client_json: Buffer,
    response_json: Buffer,
    user: *const WEBAUTHN_USER_ENTITY_INFORMATION,
    count: u32,
    chosen: i32,
    large_blob: Buffer,
    extensions: Buffer,
}
pub fn encode_assertion(c: &Credential, auth: &mut [u8], sig: &mut [u8]) -> Res<Vec<u8>> {
    let f = api!(WebAuthNEncodeGetAssertionResponse,(*const Answer,*mut u32,*mut *mut u8)->i32);
    let username = wide(&c.name);
    let assertion = WEBAUTHN_ASSERTION {
        dwVersion: 6,
        cbAuthenticatorData: auth.len() as _,
        pbAuthenticatorData: auth.as_mut_ptr(),
        cbSignature: sig.len() as _,
        pbSignature: sig.as_mut_ptr(),
        cbUserId: c.user.len() as _,
        pbUserId: c.user.as_ptr().cast_mut(),
        Credential: WEBAUTHN_CREDENTIAL {
            dwVersion: 1,
            cbId: 32,
            pbId: c.id.as_ptr().cast_mut(),
            pwszCredentialType: WEBAUTHN_CREDENTIAL_TYPE_PUBLIC_KEY,
        },
        ..Default::default()
    };
    let user = WEBAUTHN_USER_ENTITY_INFORMATION {
        dwVersion: 1,
        cbId: assertion.cbUserId,
        pbId: assertion.pbUserId,
        pwszName: username.as_ptr(),
        pwszDisplayName: username.as_ptr(),
        ..Default::default()
    };
    let empty = || Buffer {
        len: 0,
        ptr: null_mut(),
    };
    encode(
        f,
        &Answer {
            assertion,
            client_json: empty(),
            response_json: empty(),
            user: &user,
            count: 1,
            chosen: 1,
            large_blob: empty(),
            extensions: empty(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cng_verifies_platform_signatures_and_rejects_modified_data() {
        let key = signing_key(random_key).unwrap();
        let point = key.verifying_key().to_encoded_point(false);
        let mut blob = BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes().to_vec();
        blob.extend(32u32.to_le_bytes());
        blob.extend(&point.as_bytes()[1..]);
        let request = b"synthetic transaction";
        let signature: Signature = key.try_sign(request).unwrap();
        let sig = signature.to_bytes();
        verify(&blob, request, &sig).unwrap();
        assert!(verify(&blob, b"other transaction", &sig).is_err());
        assert!(verify(&blob, request, &sig[1..]).is_err());
        assert!(verify(&blob[..8], request, &sig).is_err());
    }
}
