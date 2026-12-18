//! V3 (local) / V4 (Google). Metadata is public, bounded and authenticated.
//! A fresh DEK is used on every factor change. Strict mode has no master-only slot.
use super::*;
use hkdf::Hkdf;

pub const LOCAL: &[u8; 8] = b"NACAR\x03\r\n";
pub const GOOGLE: &[u8; 8] = b"NACAR\x04\r\n";
pub const USB_ERROR: &str =
    "No se pudo verificar la llave USB. Comprueba el PIN, la compatibilidad PRF y el dispositivo.";
const MAX_HEADER: usize = 16384;
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Protection {
    strict: bool,
    password: Option<Slot>,
    usb: Vec<Slot>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Slot {
    id: Vec<u8>,
    nonce: [u8; 24],
    wrapped: Vec<u8>,
}
pub trait Device {
    fn check(&self) -> Res<()> {
        crate::Deadline::default().check()
    }
    fn enroll(&self, exclude: Option<&[u8]>) -> Res<Vec<u8>>;
    fn secret(&self, allowed: &[&[u8]], salt: [u8; 32]) -> Res<(Vec<u8>, Key)>;
}
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    Password,
    Quick,
    Strict,
}

impl Slot {
    fn context(&self, salt: &[u8; 16], strict: bool) -> Vec<u8> {
        let mut ctx = Vec::from(b"Nacar/slot/v1");
        ctx.push(u8::from(strict));
        ctx.extend(salt);
        ctx.extend(&self.id);
        ctx
    }
    fn crypt(
        &self,
        salt: &[u8; 16],
        strict: bool,
        master: &Key,
        usb: Option<&Key>,
        data: &[u8],
        seal: bool,
    ) -> Res<Zeroizing<Vec<u8>>> {
        if usb.is_none() != self.id.is_empty() || (strict && usb.is_none()) {
            return Err(BAD);
        }
        let aad = self.context(salt, strict);
        let mut material = Zeroizing::new(Vec::with_capacity(64));
        if strict || usb.is_none() {
            material.extend(&master[..])
        }
        if let Some(key) = usb {
            material.extend(&key[..])
        }
        let mut wrapping = Key::default();
        Hkdf::<Sha256>::new(Some(salt), &material)
            .expand(&aad, &mut wrapping[..])
            .map_err(|_| BAD)?;
        let cipher = XChaCha20Poly1305::new((&*wrapping).into());
        let nonce = XNonce::from_slice(&self.nonce);
        let payload = Payload {
            msg: data,
            aad: &aad,
        };
        if seal {
            cipher.encrypt(nonce, payload)
        } else {
            cipher.decrypt(nonce, payload)
        }
        .map(Zeroizing::new)
        .map_err(|_| BAD)
    }
}
pub struct Layout {
    pub salt: [u8; 16],
    pub protection: Protection,
    pub offset: usize,
    pub linked: bool,
}
impl Layout {
    pub fn parse(b: &[u8]) -> Res<Self> {
        if b.len() < 64 || b.len() > LIMIT {
            return Err(BAD);
        }
        let salt = b[8..24].try_into().map_err(|_| BAD)?;
        let mut protection = Protection::default();
        let mut offset = 24;
        if b.starts_with(LOCAL) || b.starts_with(GOOGLE) {
            let n = u32::from_le_bytes(b[24..28].try_into().map_err(|_| BAD)?) as usize;
            if n > MAX_HEADER || n + 68 > b.len() {
                return Err(BAD);
            }
            offset = 28 + n;
            protection = serde_json::from_slice(&b[28..offset]).map_err(|_| BAD)?;
            protection.validate()?;
        } else if !b.starts_with(MAGIC) && !b.starts_with(LINKED) {
            return Err(BAD);
        }
        Ok(Self {
            salt,
            protection,
            offset,
            linked: b.starts_with(LINKED) || b.starts_with(GOOGLE),
        })
    }
}
impl Protection {
    pub fn active(&self) -> bool {
        !self.usb.is_empty()
    }
    pub fn strict(&self) -> bool {
        self.strict
    }
    fn validate(&self) -> Res<()> {
        if self.strict {
            if self.password.is_some() || self.usb.len() != 2 || self.usb[0].id == self.usb[1].id {
                return Err(BAD);
            }
        } else if self.usb.len() > 1 || self.active() != self.password.is_some() {
            return Err(BAD);
        }
        if self
            .password
            .as_ref()
            .is_some_and(|s| !s.id.is_empty() || s.wrapped.len() != 48)
            || self
                .usb
                .iter()
                .any(|s| s.id.is_empty() || s.id.len() > 1024 || s.wrapped.len() != 48)
        {
            return Err(BAD);
        }
        Ok(())
    }
    pub fn header(&self, salt: [u8; 16], owner: bool, passkeys: bool) -> Res<Vec<u8>> {
        let extended = self.active() || passkeys;
        let marker = match (extended, owner) {
            (false, false) => MAGIC,
            (false, true) => LINKED,
            (true, false) => LOCAL,
            (true, true) => GOOGLE,
        };
        let mut b = marker.to_vec();
        b.extend(salt);
        if extended {
            self.validate()?;
            let meta = serde_json::to_vec(self).map_err(|_| BAD)?;
            if meta.len() > MAX_HEADER {
                return Err(BAD);
            }
            b.extend((meta.len() as u32).to_le_bytes());
            b.extend(meta)
        }
        Ok(b)
    }
    fn challenge(salt: &[u8; 16]) -> [u8; 32] {
        Sha256::new()
            .chain_update(b"Nacar/USB/PRF/v1")
            .chain_update(salt)
            .finalize()
            .into()
    }
    pub fn unlock(&self, salt: &[u8; 16], pass: &str, device: Option<&dyn Device>) -> Res<Key> {
        let by_usb = device.is_some();
        if self.strict && (!by_usb || pass.is_empty()) {
            return Err(USB_ERROR);
        }
        if by_usb && !self.active() {
            return Err(USB_ERROR);
        }
        let master = if !by_usb || self.strict {
            derive(pass, salt)?
        } else {
            Key::default()
        };
        if !self.active() {
            return Ok(master);
        }
        let (slot, secret) = if let Some(d) = device {
            let ids: Vec<&[u8]> = self.usb.iter().map(|s| s.id.as_slice()).collect();
            let (id, secret) = d.secret(&ids, Self::challenge(salt))?;
            (
                self.usb.iter().find(|s| s.id == id).ok_or(USB_ERROR)?,
                Some(secret),
            )
        } else {
            (self.password.as_ref().ok_or(BAD)?, None)
        };
        let bytes = slot.crypt(
            salt,
            self.strict,
            &master,
            secret.as_ref(),
            &slot.wrapped,
            false,
        )?;
        let mut dek = Key::default();
        if bytes.len() != dek.len() {
            return Err(BAD);
        }
        dek.copy_from_slice(&bytes);
        Ok(dek)
    }
    pub fn configure(
        mode: Mode,
        pass: &str,
        salt: &[u8; 16],
        device: &dyn Device,
    ) -> Res<(Self, Key)> {
        let master = derive(pass, salt)?;
        if mode == Mode::Password {
            return Ok((Self::default(), master));
        }
        let strict = mode == Mode::Strict;
        let dek = Zeroizing::new(random::<32>());
        let seal = |id, secret: Option<&Key>| -> Res<Slot> {
            let mut slot = Slot {
                id,
                nonce: random(),
                wrapped: vec![],
            };
            slot.wrapped = slot
                .crypt(salt, strict, &master, secret, &dek[..], true)?
                .to_vec();
            Ok(slot)
        };
        let mut result = Self {
            strict,
            password: if strict {
                None
            } else {
                Some(seal(vec![], None)?)
            },
            usb: vec![],
        };
        for _ in 0..if strict { 2 } else { 1 } {
            let id = device.enroll(result.usb.first().map(|s| s.id.as_slice()))?;
            if id.is_empty() || id.len() > 1024 || result.usb.iter().any(|s| s.id == id) {
                return Err(USB_ERROR);
            }
            let (actual, secret) = device.secret(&[&id], Self::challenge(salt))?;
            if actual != id {
                return Err(USB_ERROR);
            }
            let slot = seal(id, Some(&secret))?;
            // Require a second successful assertion on this specific key before changing any file.
            let (again, retry) = device.secret(&[&slot.id], Self::challenge(salt))?;
            if again != slot.id
                || slot.crypt(salt, strict, &master, Some(&retry), &slot.wrapped, false)?[..]
                    != dek[..]
            {
                return Err(USB_ERROR);
            }
            result.usb.push(slot)
        }
        result.validate()?;
        Ok((result, dek))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    const PASS: &str = "synthetic vault passphrase";
    struct Fake(Cell<u8>);
    impl Device for Fake {
        fn enroll(&self, exclude: Option<&[u8]>) -> Res<Vec<u8>> {
            let n = if exclude.is_some() { 2 } else { 1 };
            self.0.set(n);
            Ok(vec![n])
        }
        fn secret(&self, allowed: &[&[u8]], salt: [u8; 32]) -> Res<(Vec<u8>, Key)> {
            let id = self.0.get();
            let selected = if id == 9 { 1 } else { id };
            if !allowed.contains(&[selected].as_slice()) {
                return Err(USB_ERROR);
            }
            Ok((
                vec![selected],
                Zeroizing::new(
                    Sha256::new()
                        .chain_update([id])
                        .chain_update(salt)
                        .finalize()
                        .into(),
                ),
            ))
        }
    }
    #[test]
    fn incomplete_enrollment_and_mismatched_restore_leave_original_intact() {
        struct Interrupted(Fake, bool);
        impl Device for Interrupted {
            fn check(&self) -> Res<()> {
                Err(USB_ERROR)
            }
            fn enroll(&self, exclude: Option<&[u8]>) -> Res<Vec<u8>> {
                if self.1 && exclude.is_some() {
                    return Err(USB_ERROR);
                }
                self.0.enroll(exclude)
            }
            fn secret(&self, allowed: &[&[u8]], salt: [u8; 32]) -> Res<(Vec<u8>, Key)> {
                self.0.secret(allowed, salt)
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault");
        let mut v = Vault::create(&path, PASS).unwrap();
        let bytes = read(&path).unwrap();
        for interrupt in [true, false] {
            let d = Interrupted(Fake(Cell::new(0)), interrupt);
            assert!(v.reconfigure(&path, PASS, PASS, Mode::Strict, &d).is_err());
            assert_eq!(v.verify(&path).unwrap(), bytes);
        }
        let mut broken = bytes.clone();
        *broken.last_mut().unwrap() ^= 1;
        assert!(Vault::restore_verified(&path, &broken, v, None, true).is_err());
        assert_eq!(read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
    #[test]
    fn legacy_to_strict_backup_and_revocation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault");
        let d = Fake(Cell::new(0));
        let mut v = Vault::create(&path, PASS).unwrap();
        let old = read(&path).unwrap();
        assert!(old.starts_with(MAGIC));
        let previous = v.key.clone();
        let mut item: Item = serde_json::from_value(
            json!({"title":"kept through migration","kind":"note","notes":"private"}),
        )
        .unwrap();
        item.id = uid();
        let mut data = v.data.clone();
        data.items.push(item);
        v.commit(&path, data).unwrap();
        v.reconfigure(&path, PASS, PASS, Mode::Strict, &d).unwrap();
        let bytes = read(&path).unwrap();
        assert_eq!(Vault::usb_mode(&path), "strict");
        assert!(bytes.starts_with(LOCAL));
        assert!(Vault::open(&bytes, PASS).is_err());
        assert!(Vault::access(&bytes, "wrong", Some(&d)).is_err());
        assert!(Vault::access(&bytes, "", Some(&d)).is_err());
        assert!(Vault::open_key(&bytes, v.key.clone()).is_err());
        for id in [1, 2] {
            d.0.set(id);
            let restored = Vault::authenticate(&bytes, PASS, &d).unwrap();
            assert_eq!(restored.data.items[0].notes, "private");
        }
        d.0.set(9);
        assert!(Vault::authenticate(&bytes, PASS, &d).is_err());
        assert!(
            v.reconfigure(&path, PASS, PASS, Mode::Password, &d)
                .is_err()
        );
        assert_eq!(read(&path).unwrap(), bytes);
        d.0.set(1);
        let mut tampered = bytes.clone();
        let end = Layout::parse(&bytes).unwrap().offset;
        tampered[end + 2] ^= 1;
        assert!(Vault::authenticate(&tampered, PASS, &d).is_err());
        v.reconfigure(&path, PASS, PASS, Mode::Quick, &d).unwrap();
        let quick = read(&path).unwrap();
        assert!(Vault::open_key(&quick, previous).is_err());
        assert!(Vault::open(&quick, PASS).is_ok());
        assert!(Vault::open(&quick, "wrong").is_err());
        assert!(Vault::access(&quick, "", Some(&d)).is_ok());
        assert!(Vault::open_key(&quick, v.key.clone()).is_ok());
        let stale = v.key.clone();
        v.reconfigure(&path, PASS, PASS, Mode::Password, &d)
            .unwrap();
        let plain = read(&path).unwrap();
        assert!(plain.starts_with(MAGIC));
        assert!(Vault::open_key(&plain, stale).is_err());
        assert!(Vault::access(&plain, "", Some(&d)).is_err());
        assert!(Vault::open(&old, PASS).is_ok());
        assert_eq!(Vault::open(&plain, PASS).unwrap().data.items.len(), 1);
    }
    #[test]
    fn linked_legacy_and_restore_keep_google_requirement() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault");
        let owner = crate::google::Identity {
            email: "test@example.org".into(),
            uid: "test".into(),
            project: Some("example".into()),
        };
        let d = Fake(Cell::new(0));
        let mut v = Vault::create_for(&path, PASS, Some(owner.clone())).unwrap();
        let old = read(&path).unwrap();
        assert!(old.starts_with(LINKED));
        assert!(
            crate::google::require(
                Vault::open_key(&old, v.key.clone())
                    .unwrap()
                    .data
                    .owner
                    .as_ref(),
                None
            )
            .is_err()
        );
        v.reconfigure(&path, PASS, PASS, Mode::Strict, &d).unwrap();
        let b = read(&path).unwrap();
        assert!(b.starts_with(GOOGLE) && Vault::linked(&path));
        let restored = Vault::authenticate(&b, PASS, &d).unwrap();
        assert!(Vault::restore_verified(&path, &b, restored, None, true).is_err());
        assert_eq!(read(&path).unwrap(), b);
        let restored = Vault::authenticate(&b, PASS, &d).unwrap();
        assert!(Vault::restore_verified(&path, &b, restored, Some(&owner), true).is_ok());
    }
    #[test]
    fn rejects_missing_or_duplicate_backup() {
        let bad = Slot {
            id: vec![1],
            nonce: [7; 24],
            wrapped: vec![0; 48],
        };
        for slots in [vec![bad.clone()], vec![bad.clone(), bad]] {
            assert!(
                Protection {
                    strict: true,
                    password: None,
                    usb: slots
                }
                .validate()
                .is_err()
            )
        }
        for n in 0..100 {
            let mut b = vec![0; n];
            if n > 8 {
                b[..8].copy_from_slice(LOCAL);
            }
            assert!(Layout::parse(&b).is_err());
        }
    }
}
