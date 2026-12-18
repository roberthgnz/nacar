//! Windows passkey provider. Private scalars are only serialized inside the vault.
//! The webview receives account labels and random IDs, never a signing primitive.
mod native;
mod server;
use crate::vault::{Key, Res, Vault, random, random_key};
pub use native::{packaged, register, state, sync};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
pub use server::{UNLOCKED, listen};
use sha2::{Digest, Sha256};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::SyncSender,
};
use std::time::{Duration, Instant};
use windows_core::GUID;
use windows_sys::Win32::Foundation::HWND;
use zeroize::{Zeroize, ZeroizeOnDrop};

const ERROR: &str = "Windows no pudo confirmar la solicitud de passkey.";
const EMPTY: &str = "No hay una cuenta compatible para este sitio.";
const EXISTS: &str = "Ya hay una passkey para esta cuenta.";
const CLSID: GUID = GUID::from_u128(0x56bb3c3a_3f4a_4b1a_b1de_8667fe73ef31);
const AAGUID: [u8; 16] = 0x42c73848_694c_462d_918e_5819b4207d25u128.to_be_bytes();
const MAX: usize = 512;

#[derive(Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub struct Credential {
    id: [u8; 32],
    rp: String,
    user: Vec<u8>,
    name: String,
    secret: [u8; 32],
}
impl Credential {
    pub fn id(&self) -> String {
        data_encoding::HEXLOWER.encode(&self.id)
    }
    pub fn summary(&self) -> Value {
        json!({"id":self.id(),"rp":self.rp,"name":self.name})
    }
    fn signed(&self, hash: &[u8; 32]) -> Res<(Vec<u8>, Vec<u8>)> {
        let mut data = auth(&self.rp, false);
        data.extend(hash);
        let key = SigningKey::from_slice(&self.secret).map_err(|_| ERROR)?;
        let signature: Signature = key.try_sign(&data).map_err(|_| ERROR)?;
        data.truncate(37);
        Ok((data, signature.to_der().as_bytes().to_vec()))
    }
}
fn valid_rp(rp: &str) -> bool {
    rp != crate::usb::RP
        && rp.len() <= 253
        && !rp.is_empty()
        && (rp == "localhost" || rp.contains('.'))
        && rp.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}
fn valid_user(name: &str, user: &[u8]) -> bool {
    (1..=64).contains(&user.len())
        && (1..=256).contains(&name.len())
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}
pub fn validate(all: &[Credential]) -> Res<()> {
    if all.len() > MAX {
        return Err(ERROR);
    }
    let mut ids = std::collections::HashSet::new();
    let mut owners = std::collections::HashSet::new();
    for c in all {
        if !valid_rp(&c.rp)
            || !valid_user(&c.name, &c.user)
            || !ids.insert(c.id)
            || !owners.insert((&c.rp, &c.user))
            || SigningKey::from_slice(&c.secret).is_err()
        {
            return Err(ERROR);
        }
    }
    Ok(())
}
fn auth(rp: &str, make: bool) -> Vec<u8> {
    let mut data = Sha256::digest(rp.as_bytes()).to_vec();
    // UP + UV + backup eligible (vault backups are portable). Counter unsupported.
    data.push(if make { 0x4d } else { 0x0d });
    data.extend([0u8; 4]);
    data
}
// p256 uses an older, infallible RNG interface. Let it validate each fresh
// 32-byte scalar directly. Never reduce invalid input or fall back on failure.
fn signing_key(mut draw: impl FnMut() -> Res<Key>) -> Res<SigningKey> {
    for _ in 0..8 {
        let candidate = draw()?;
        if let Ok(key) = SigningKey::from_slice(&candidate[..]) {
            return Ok(key);
        }
    }
    Err(ERROR)
}
fn create(rp: &str, user: &[u8], name: &str) -> Res<(Credential, Vec<u8>)> {
    if !valid_rp(rp) || !valid_user(name, user) {
        return Err(ERROR);
    }
    let id = random()?;
    let key = signing_key(random_key)?;
    let point = key.verifying_key().to_encoded_point(false);
    let mut secret = key.to_bytes();
    let cred = Credential {
        id,
        rp: rp.into(),
        name: name.into(),
        user: user.to_vec(),
        secret: secret.into(),
    };
    secret.zeroize();
    let mut data = auth(rp, true);
    data.extend(AAGUID);
    data.extend(32u16.to_be_bytes());
    data.extend(cred.id);
    // Canonical COSE EC2 key, ES256, P-256, x and y.
    data.extend([0xa5, 0x01, 0x02, 0x03, 0x26, 0x20, 0x01, 0x21, 0x58, 0x20]);
    data.extend(point.x().ok_or(ERROR)?);
    data.extend([0x22, 0x58, 0x20]);
    data.extend(point.y().ok_or(ERROR)?);
    Ok((cred, data))
}
pub(super) struct Operation {
    rp: String,
    hash: [u8; 32],
    ids: Vec<Vec<u8>>,
    make: Option<(Vec<u8>, String)>,
}
impl Operation {
    fn candidate(&self, c: &Credential) -> bool {
        c.rp == self.rp && (self.ids.is_empty() || self.ids.iter().any(|id| id.as_slice() == c.id))
    }
    fn check(&self, v: &[Credential]) -> Res<()> {
        if let Some((user, _)) = &self.make {
            if v.len() >= MAX {
                return Err(ERROR);
            }
            if v.iter().any(|c| {
                c.rp == self.rp && (user == &c.user || (!self.ids.is_empty() && self.candidate(c)))
            }) {
                return Err(EXISTS);
            }
        } else if !v.iter().any(|c| self.candidate(c)) {
            return Err(EMPTY);
        }
        Ok(())
    }
}
pub struct Request {
    op: Operation,
    encoded: Vec<u8>,
    tx: GUID,
    token: String,
    start: Instant,
    cancelled: Arc<AtomicBool>,
    reply: SyncSender<Vec<u8>>,
}
impl Request {
    pub fn active(&self) -> bool {
        !self.cancelled.load(Ordering::Acquire) && self.start.elapsed() < Duration::from_secs(110)
    }
    pub fn summary(&self, v: Option<&Vault>) -> Value {
        let Some(v) = v else {
            return json!({"rp":self.op.rp});
        };
        let list = &v.data.passkeys;
        let users: Vec<_> = list
            .iter()
            .filter(|c| self.op.make.is_none() && self.op.candidate(c))
            .map(Credential::summary)
            .collect();
        json!({"rp":self.op.rp,"name":self.op.make.as_ref().map(|(_,n)|n),"token":self.token,
            "accounts":users,"error":self.op.check(list).err()})
    }
    pub fn token(&self) -> &str {
        &self.token
    }
    pub fn approve(
        self,
        v: &mut Vault,
        path: &std::path::Path,
        hwnd: HWND,
        id: &str,
        deadline: crate::Deadline,
    ) -> Res<bool> {
        let live = || self.active() && deadline.check().is_ok();
        if !live() || !native::enabled() {
            return Err(ERROR);
        }
        let list = &v.data.passkeys;
        self.op.check(list)?;
        let (name, selected) = if let Some((_, name)) = &self.op.make {
            (name.as_str(), None)
        } else {
            let c = list
                .iter()
                .find(|c| self.op.candidate(c) && c.id() == id)
                .ok_or(EMPTY)?;
            (c.name.as_str(), Some(c))
        };
        native::verify_user(hwnd, &self.tx, name, &self.op.rp, &self.encoded)?;
        if !live() || !native::enabled() {
            return Err(ERROR);
        }
        v.verify(path)?;
        let answer = if let Some(c) = selected {
            let (mut data, mut sig) = c.signed(&self.op.hash)?;
            native::encode_assertion(c, &mut data, &mut sig)?
        } else {
            let (user, name) = self.op.make.as_ref().ok_or(ERROR)?;
            let (c, mut auth) = create(&self.op.rp, user, name)?;
            let bytes = native::encode_creation(&mut auth)?;
            let mut data = v.data.clone();
            data.passkeys.push(c);
            validate(&data.passkeys)?;
            if !live() {
                return Err(ERROR);
            }
            v.commit(path, data)?;
            bytes
        };
        if !live() {
            return Err(ERROR);
        }
        self.reply.try_send(answer).map_err(|_| ERROR)?;
        // A cache error after commit must not turn a completed request into a failed one.
        Ok(self.op.make.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::{VerifyingKey, signature::Verifier};
    #[test]
    fn signing_keys_reject_invalid_scalars_and_propagate_rng_errors() {
        let mut calls = 0;
        let key = signing_key(|| {
            calls += 1;
            match calls {
                1 => Ok(Key::default()),
                2 => Ok([0xff; 32].into()),
                _ => Err("random source unavailable"),
            }
        });
        assert!(matches!(key, Err("random source unavailable")));
        assert_eq!(calls, 3);
        assert!(signing_key(|| Ok(Key::default())).is_err());
    }

    #[test]
    fn each_registration_has_an_independent_id_and_verification_key() {
        let (first, a) = create("example.org", b"user", "sample").unwrap();
        let (second, b) = create("example.org", b"user", "sample").unwrap();
        assert_ne!(first.id, second.id);
        assert_ne!(a[87..], b[87..]);
    }

    #[test]
    fn exact_rp_allow_exclude_and_signature() {
        let (c, auth) = create("example.org", b"user", "sample").unwrap();
        assert_eq!(auth.len(), 164);
        let mut point = vec![4];
        point.extend(&auth[97..129]);
        point.extend(&auth[132..164]);
        let key = VerifyingKey::from_sec1_bytes(&point).unwrap();
        let hash = random::<32>().unwrap();
        let (mut data, sig) = c.signed(&hash).unwrap();
        assert_eq!(data[32] & 5, 5);
        let sig = Signature::from_der(&sig).unwrap();
        data.extend(hash);
        key.verify(&data, &sig).unwrap();
        data[38] ^= 1;
        assert!(key.verify(&data, &sig).is_err());
        let mut op = Operation {
            rp: "example.org".into(),
            hash,
            ids: vec![c.id.to_vec()],
            make: None,
        };
        let all = std::slice::from_ref(&c);
        assert!(op.check(all).is_ok());
        op.rp = "other.example.org".into();
        assert!(op.check(all).is_err());
        op.rp = c.rp.clone();
        op.ids = vec![vec![42]];
        assert!(op.check(all).is_err());
        op.ids = vec![c.id.to_vec()];
        op.make = Some((b"second".to_vec(), "Other".into()));
        assert!(op.check(all).is_err());
        assert!(!valid_rp(crate::usb::RP));
        assert!(create("a.example/evil", b"user", "fake").is_err());
        assert!(create("a.example", b"user", "fake\nname").is_err());
        assert!(validate(&[c.clone(), c]).is_err());
    }
    #[test]
    fn passkeys_are_encrypted_and_legacy_writers_cannot_drop_them() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault");
        let pass = "synthetic vault passphrase";
        let mut v = Vault::create(&path, pass).unwrap();
        let (c, _) = create("example.org", b"user", "sample user").unwrap();
        let id = c.id;
        let mut data = v.data.clone();
        data.passkeys.push(c);
        v.commit(&path, data).unwrap();
        let b = crate::vault::read(&path).unwrap();
        assert!(b.starts_with(crate::vault::protection::LOCAL));
        assert!(!String::from_utf8_lossy(&b).contains("example.org"));
        assert!(!v.summary().to_string().contains("secret"));
        let mut next = Vault::open(&b, pass).unwrap();
        assert_eq!(next.data.passkeys[0].id, id);
        next.change(&path, pass, "second synthetic passphrase")
            .unwrap();
        let b = crate::vault::read(&path).unwrap();
        assert_eq!(
            Vault::open(&b, "second synthetic passphrase")
                .unwrap()
                .data
                .passkeys[0]
                .id,
            id
        );
        assert!(Vault::open(&b, pass).is_err());
    }
    #[test]
    fn cancelled_or_expired_transactions_are_inactive() {
        let (reply, _rx) = std::sync::mpsc::sync_channel(1);
        let mut req = Request {
            op: Operation {
                rp: "example.org".into(),
                hash: [1; 32],
                ids: vec![],
                make: None,
            },
            encoded: vec![1],
            tx: GUID::zeroed(),
            token: "test".into(),
            start: Instant::now(),
            cancelled: Arc::new(AtomicBool::new(false)),
            reply,
        };
        assert!(req.active());
        req.cancelled.store(true, Ordering::Release);
        assert!(!req.active());
        req.cancelled.store(false, Ordering::Release);
        req.start -= Duration::from_secs(111);
        assert!(!req.active());
        let locked = req.summary(None);
        assert_eq!(locked, json!({"rp":"example.org"}));
    }
    #[test]
    fn windows_ctap_codec() {
        if unsafe {
            windows_sys::Win32::Networking::WindowsWebServices::WebAuthNGetApiVersionNumber()
        } < 9
        {
            return;
        }
        let mut get = b"\xa2\x01\x6bexample.org\x02\x58\x20".to_vec();
        get.extend([9; 32]);
        let request = native::decode(false, &get).unwrap();
        assert_eq!(request.hash, [9u8; 32]);
        assert_eq!(request.rp, "example.org");
        let mut make = b"\xa4\x01\x58\x20".to_vec();
        make.extend([8; 32]);
        make.extend(b"\x02\xa2\x62id\x6bexample.org\x64name\x67Example\x03\xa3\x62id\x41u\x64name\x64test\x6bdisplayName\x64Test\x04\x81\xa2\x63alg\x26\x64type\x6apublic-key");
        let request = native::decode(true, &make).unwrap();
        assert_eq!(request.rp, "example.org");
        assert_eq!(request.make.unwrap().1, "test");
        let (c, mut auth) = create("example.org", b"user", "sample").unwrap();
        let output = native::encode_creation(&mut auth).unwrap();
        assert!(output.windows(auth.len()).any(|w| w == auth));
        let (mut data, mut signature) = c.signed(&[9; 32]).unwrap();
        let output = native::encode_assertion(&c, &mut data, &mut signature).unwrap();
        for part in [&data[..], &signature[..], &c.id[..], &c.user[..]] {
            assert!(output.windows(part.len()).any(|w| w == part));
        }
    }
}
