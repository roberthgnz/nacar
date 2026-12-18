//! Native WebAuthn PRF. An application-specific .invalid RP keeps the key
//! separate from web sign-ins. Verification and PIN entry belong to Windows.
use crate::vault::{
    Key, Res,
    protection::{Device, USB_ERROR},
    random,
};
use sha2::{Digest, Sha256};
use std::ptr::null_mut;
use windows_sys::{
    Win32::{Foundation::HWND, Networking::WindowsWebServices::*, UI::WindowsAndMessaging::*},
    core::w,
};
use zeroize::Zeroize;

pub struct Usb(pub HWND, pub crate::Deadline);
pub const RP: &str = "vault.nacar.invalid";
const RP16: *const u16 = w!("vault.nacar.invalid");
fn client(create: bool) -> Res<(Vec<u8>, WEBAUTHN_CLIENT_DATA)> {
    let challenge = data_encoding::BASE64URL_NOPAD.encode(&random::<32>()?);
    let mut json=serde_json::json!({"type":if create{"webauthn.create"}else{"webauthn.get"},"origin":format!("https://{RP}"),"challenge":challenge,"crossOrigin":false}).to_string().into_bytes();
    let data = WEBAUTHN_CLIENT_DATA {
        dwVersion: 1,
        cbClientDataJSON: json.len() as _,
        pbClientDataJSON: json.as_mut_ptr(),
        pwszHashAlgId: WEBAUTHN_HASH_ALGORITHM_SHA_256,
    };
    Ok((json, data))
}
fn ids(list: &[&[u8]]) -> Vec<WEBAUTHN_CREDENTIAL> {
    list.iter()
        .map(|id| WEBAUTHN_CREDENTIAL {
            dwVersion: 1,
            cbId: id.len() as u32,
            pbId: id.as_ptr().cast_mut(),
            pwszCredentialType: WEBAUTHN_CREDENTIAL_TYPE_PUBLIC_KEY,
        })
        .collect()
}
fn valid_data(data: &[u8]) -> bool {
    data.len() >= 37 && data[..32] == Sha256::digest(RP.as_bytes())[..] && data[32] & 5 == 5
}
unsafe fn bytes<'a>(p: *const u8, n: u32, max: u32) -> Res<&'a [u8]> {
    if p.is_null() || n == 0 || n > max {
        return Err(USB_ERROR);
    }
    Ok(unsafe { std::slice::from_raw_parts(p, n as usize) })
}
struct Attestation(*mut WEBAUTHN_CREDENTIAL_ATTESTATION);
impl Drop for Attestation {
    fn drop(&mut self) {
        unsafe { WebAuthNFreeCredentialAttestation(self.0) }
    }
}
struct Assertion(*mut WEBAUTHN_ASSERTION);
impl Drop for Assertion {
    fn drop(&mut self) {
        unsafe { WebAuthNFreeAssertion(self.0) }
    }
}
pub fn available() -> bool {
    unsafe { WebAuthNGetApiVersionNumber() >= 6 }
}
impl Device for Usb {
    fn check(&self) -> Res<()> {
        self.1.check()
    }
    fn enroll(&self, exclude: Option<&[u8]>) -> Res<Vec<u8>> {
        self.check()?;
        if !available() {
            return Err(USB_ERROR);
        }
        if exclude.is_some()
            && unsafe {
                MessageBoxW(
                    self.0,
                    w!(
                        "Retira la primera llave y conecta una segunda llave de respaldo.\nRemove your first key and connect a different backup key."
                    ),
                    w!("Nácar · FIDO2"),
                    MB_OKCANCEL | MB_ICONINFORMATION,
                )
            } != IDOK
        {
            return Err(USB_ERROR);
        }
        self.check()?;
        let rp = WEBAUTHN_RP_ENTITY_INFORMATION {
            dwVersion: 1,
            pwszId: RP16,
            pwszName: w!("Nácar"),
            ..Default::default()
        };
        let mut handle = random::<32>()?;
        let label = if cfg!(test) {
            "Nacar-test".to_string()
        } else {
            format!("Nácar · {}", data_encoding::HEXUPPER.encode(&handle[..4]))
        };
        let label: Vec<_> = label.encode_utf16().chain([0]).collect();
        let user = WEBAUTHN_USER_ENTITY_INFORMATION {
            dwVersion: 1,
            cbId: 32,
            pbId: handle.as_mut_ptr(),
            pwszName: label.as_ptr(),
            pwszDisplayName: label.as_ptr(),
            ..Default::default()
        };
        let mut alg = WEBAUTHN_COSE_CREDENTIAL_PARAMETER {
            dwVersion: 1,
            pwszCredentialType: WEBAUTHN_CREDENTIAL_TYPE_PUBLIC_KEY,
            lAlg: -7,
        };
        let algs = WEBAUTHN_COSE_CREDENTIAL_PARAMETERS {
            cCredentialParameters: 1,
            pCredentialParameters: &mut alg,
        };
        let (_json, cd) = client(true)?;
        let mut excluded = ids(exclude.as_slice());
        // Windows requires a discoverable credential to provision hmac-secret.
        let mut yes = 1i32;
        let mut extension = WEBAUTHN_EXTENSION {
            pwszExtensionIdentifier: WEBAUTHN_EXTENSIONS_IDENTIFIER_HMAC_SECRET,
            cbExtension: 4,
            pvExtension: (&raw mut yes).cast(),
        };
        let opts = WEBAUTHN_AUTHENTICATOR_MAKE_CREDENTIAL_OPTIONS {
            bRequireResidentKey: 1,
            Extensions: WEBAUTHN_EXTENSIONS {
                cExtensions: 1,
                pExtensions: &mut extension,
            },
            dwVersion: 6,
            dwTimeoutMilliseconds: 60000,
            CredentialList: WEBAUTHN_CREDENTIALS {
                cCredentials: excluded.len() as _,
                pCredentials: if excluded.is_empty() {
                    null_mut()
                } else {
                    excluded.as_mut_ptr()
                },
            },
            dwAuthenticatorAttachment: WEBAUTHN_AUTHENTICATOR_ATTACHMENT_CROSS_PLATFORM,
            dwUserVerificationRequirement: WEBAUTHN_USER_VERIFICATION_REQUIREMENT_REQUIRED,
            dwAttestationConveyancePreference: WEBAUTHN_ATTESTATION_CONVEYANCE_PREFERENCE_NONE,
            bEnablePrf: 1,
            ..Default::default()
        };
        let mut p = null_mut();
        // All input buffers outlive the synchronous OS call. Returned memory belongs to WebAuthn.
        unsafe {
            let result =
                WebAuthNAuthenticatorMakeCredential(self.0, &rp, &user, &algs, &cd, &opts, &mut p);
            #[cfg(test)]
            eprintln!("Windows make {result:08x}");
            if result != 0 || p.is_null() {
                return Err(USB_ERROR);
            }
            let _guard = Attestation(p);
            #[cfg(test)]
            eprintln!(
                "WebAuthn version {}, transport {}, PRF {}",
                (*p).dwVersion,
                (*p).dwUsedTransport,
                (*p).bPrfEnabled
            );
            if (*p).dwVersion < 5
                || (*p).bResidentKey == 0
                || (*p).dwUsedTransport != WEBAUTHN_CTAP_TRANSPORT_USB
                || !valid_data(bytes(
                    (*p).pbAuthenticatorData,
                    (*p).cbAuthenticatorData,
                    65536,
                )?)
            {
                return Err(USB_ERROR);
            }
            Ok(bytes((*p).pbCredentialId, (*p).cbCredentialId, 1024)?.to_vec())
        }
    }
    fn secret(&self, allowed: &[&[u8]], mut salt: [u8; 32]) -> Res<(Vec<u8>, Key)> {
        self.check()?;
        if !available() || allowed.is_empty() || allowed.len() > 2 {
            return Err(USB_ERROR);
        }
        let (_json, cd) = client(false)?;
        let mut permitted = ids(allowed);
        let mut value = WEBAUTHN_HMAC_SECRET_SALT {
            cbFirst: 32,
            pbFirst: salt.as_mut_ptr(),
            ..Default::default()
        };
        let mut salts = WEBAUTHN_HMAC_SECRET_SALT_VALUES {
            pGlobalHmacSalt: &mut value,
            ..Default::default()
        };
        let options = WEBAUTHN_AUTHENTICATOR_GET_ASSERTION_OPTIONS {
            dwVersion: 6,
            dwTimeoutMilliseconds: 60000,
            CredentialList: WEBAUTHN_CREDENTIALS {
                cCredentials: permitted.len() as _,
                pCredentials: permitted.as_mut_ptr(),
            },
            dwAuthenticatorAttachment: WEBAUTHN_AUTHENTICATOR_ATTACHMENT_CROSS_PLATFORM,
            dwUserVerificationRequirement: WEBAUTHN_USER_VERIFICATION_REQUIREMENT_REQUIRED,
            pHmacSecretSaltValues: &mut salts,
            ..Default::default()
        };
        let mut p = null_mut();
        unsafe {
            let result = WebAuthNAuthenticatorGetAssertion(self.0, RP16, &cd, &options, &mut p);
            #[cfg(test)]
            eprintln!("Windows get {result:08x}");
            if result != 0 || p.is_null() {
                return Err(USB_ERROR);
            }
            let _guard = Assertion(p);
            if (*p).dwVersion < 4
                || (*p).dwUsedTransport != WEBAUTHN_CTAP_TRANSPORT_USB
                || !valid_data(bytes(
                    (*p).pbAuthenticatorData,
                    (*p).cbAuthenticatorData,
                    65536,
                )?)
            {
                return Err(USB_ERROR);
            }
            let got = bytes((*p).Credential.pbId, (*p).Credential.cbId, 1024)?;
            let hmac = (*p).pHmacSecret.as_ref().ok_or(USB_ERROR)?;
            if !allowed.contains(&got) || hmac.cbFirst != 32 || hmac.pbFirst.is_null() {
                return Err(USB_ERROR);
            }
            let mut out = Key::default();
            let raw = std::slice::from_raw_parts_mut(hmac.pbFirst, 32);
            out.copy_from_slice(raw);
            raw.zeroize();
            if out.iter().all(|v| *v == 0) {
                return Err(USB_ERROR);
            }
            // Only a secret that authenticates both the slot and the vault grants access.
            self.check()?;
            Ok((got.to_vec(), out))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn client_data_has_fresh_challenges_and_a_scoped_origin() {
        let mut seen = std::collections::HashSet::new();
        for create in [true, true, false, false] {
            let (json, data) = client(create).unwrap();
            assert_eq!(data.cbClientDataJSON as usize, json.len());
            assert_eq!(data.pbClientDataJSON.cast_const(), json.as_ptr());
            let body: serde_json::Value = serde_json::from_slice(&json).unwrap();
            assert_eq!(body["origin"], format!("https://{RP}"));
            assert_eq!(body["crossOrigin"], false);
            assert_eq!(
                body["type"],
                if create {
                    "webauthn.create"
                } else {
                    "webauthn.get"
                }
            );
            let challenge = data_encoding::BASE64URL_NOPAD
                .decode(body["challenge"].as_str().unwrap().as_bytes())
                .unwrap();
            assert_eq!(challenge.len(), 32);
            assert!(seen.insert(challenge));
        }
    }

    #[test]
    #[ignore = "Interactive USB PRF test using a new resident test credential"]
    fn interactive_usb() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test-only.nacar");
        let pass = "synthetic test passphrase";
        let owner = crate::win::TestWindow::new();
        let d = Usb(owner.0, crate::Deadline::default());
        let mut v = crate::vault::Vault::create(&path, pass).unwrap();
        v.reconfigure(&path, pass, pass, crate::vault::protection::Mode::Quick, &d)
            .unwrap();
        let bytes = crate::vault::read(&path).unwrap();
        let _ = crate::vault::Vault::access(&bytes, "", Some(&d)).unwrap();
    }
}
