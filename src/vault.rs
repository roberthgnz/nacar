pub mod protection;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use protection::{Device, Layout, Protection};
use rand::{TryRng, rngs::SysRng};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

pub type Res<T> = Result<T, &'static str>;
const MAGIC: &[u8; 8] = b"NACAR\x01\r\n";
const LINKED: &[u8; 8] = b"NACAR\x02\r\n";
const LIMIT: usize = 32 * 1024 * 1024;
const IO: &str =
    "No se pudo leer o escribir la bóveda. Revisa los permisos y el espacio disponible.";
const BAD: &str = "Clave incorrecta o archivo dañado. No se modificó ningún dato.";
const CHANGED: &str = "La bóveda cambió en disco. Bloquéala y vuelve a abrirla.";
const NO_RANDOM: &str = "Windows no pudo generar datos aleatorios seguros. Inténtalo de nuevo.";
pub const MISSING: &str = "No se encontró el elemento.";
pub(crate) type Key = Zeroizing<[u8; 32]>;

#[derive(Clone, Default, Deserialize, Serialize, Zeroize, ZeroizeOnDrop)]
pub struct Item {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub urls: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub otp: String,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub modified: u64,
    #[serde(default)]
    pub history: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Data {
    #[serde(default)]
    pub owner: Option<crate::google::Identity>,
    #[serde(default)]
    pub folders: Vec<String>,
    pub items: Vec<Item>,
    pub minutes: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passkeys: Vec<crate::passkey::Credential>,
}
pub struct Vault {
    pub(crate) key: Key,
    salt: [u8; 16],
    pub data: Data,
    pub protection: Protection,
    digest: [u8; 32],
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn secure_fill(bytes: &mut [u8]) -> Res<()> {
    SysRng.try_fill_bytes(bytes).map_err(|_| NO_RANDOM)
}
pub(crate) fn random_key() -> Res<Key> {
    let mut key = Key::default();
    secure_fill(&mut key[..])?;
    Ok(key)
}
pub(crate) fn random<const N: usize>() -> Res<[u8; N]> {
    let mut b = [0; N];
    secure_fill(&mut b)?;
    Ok(b)
}
pub fn uid() -> Res<String> {
    Ok(data_encoding::HEXLOWER.encode(&random::<16>()?))
}
fn derive(pass: &str, salt: &[u8]) -> Res<Key> {
    let mut key = Zeroizing::new([0; 32]);
    // Version 1 fixes the resource cost. No untrusted parameters are read from disk.
    let p = Params::new(65536, 3, 4, Some(32)).map_err(|_| BAD)?;
    Argon2::new(Algorithm::Argon2id, Version::V0x13, p)
        .hash_password_into(pass.as_bytes(), salt, &mut key[..])
        .map_err(|_| BAD)?;
    Ok(key)
}
pub fn read(path: &Path) -> Res<Vec<u8>> {
    let mut b = Vec::new();
    fs::File::open(path)
        .map_err(|_| IO)?
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut b)
        .map_err(|_| IO)?;
    if b.len() > LIMIT {
        return Err("El archivo supera el límite de 32 MiB.");
    }
    Ok(b)
}
fn atomic(path: &Path, bytes: &[u8], replace: bool) -> Res<()> {
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().ok_or(IO)?).map_err(|_| IO)?;
    temp.write_all(bytes).map_err(|_| IO)?;
    temp.as_file().sync_all().map_err(|_| IO)?;
    if replace {
        temp.persist(path)
    } else {
        temp.persist_noclobber(path)
    }
    .map_err(|_| "No se pudo guardar. Comprueba los permisos o elige otro nombre.")?;
    Ok(())
}
pub fn valid_master(pass: &str) -> Res<()> {
    if pass.trim().chars().count() < 14
        || pass.len() > 1024
        || pass.chars().all(|c| pass.starts_with(c))
    {
        return Err("Usa una frase de al menos 14 caracteres, única y difícil de adivinar.");
    }
    Ok(())
}
impl Vault {
    #[cfg(test)]
    pub fn create(path: &Path, pass: &str) -> Res<Self> {
        Self::create_for(path, pass, None)
    }
    pub fn create_for(
        path: &Path,
        pass: &str,
        owner: Option<crate::google::Identity>,
    ) -> Res<Self> {
        valid_master(pass)?;
        let salt = random()?;
        let mut v = Self {
            key: derive(pass, &salt)?,
            salt,
            data: Data {
                passkeys: vec![],
                items: vec![],
                folders: vec![],
                owner,
                minutes: 5,
            },
            protection: Protection::default(),
            digest: [0; 32],
        };
        let bytes = v.seal(&v.data)?;
        atomic(path, &bytes, false)?;
        v.digest = Sha256::digest(&bytes).into();
        Ok(v)
    }
    fn seal(&self, data: &Data) -> Res<Vec<u8>> {
        let mut b =
            self.protection
                .header(self.salt, data.owner.is_some(), !data.passkeys.is_empty())?;
        let nonce = random::<24>()?;
        b.extend(nonce);
        let plain = Zeroizing::new(serde_json::to_vec(data).map_err(|_| IO)?);
        if plain.len() + b.len() + 16 > LIMIT {
            return Err("No queda espacio en esta bóveda (32 MiB).");
        }
        let cipher = XChaCha20Poly1305::new((&*self.key).into());
        let body = cipher
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: &plain,
                    aad: &b,
                },
            )
            .map_err(|_| IO)?;
        b.extend(body);
        Ok(b)
    }
    pub fn open(b: &[u8], pass: &str) -> Res<Self> {
        Self::access(b, pass, None)
    }
    pub fn access(b: &[u8], pass: &str, device: Option<&dyn Device>) -> Res<Self> {
        let layout = Layout::parse(b)?;
        let key = layout.protection.unlock(&layout.salt, pass, device)?;
        Self::decode(b, key, layout)
    }
    pub fn authenticate(b: &[u8], pass: &str, device: &dyn Device) -> Res<Self> {
        if Layout::parse(b)?.protection.strict() {
            Self::access(b, pass, Some(device))
        } else {
            Self::open(b, pass)
        }
    }
    pub fn open_key(b: &[u8], key: Key) -> Res<Self> {
        let layout = Layout::parse(b)?;
        if layout.protection.strict() {
            return Err(BAD);
        }
        Self::decode(b, key, layout)
    }
    fn decode(b: &[u8], key: Key, layout: Layout) -> Res<Self> {
        let salt = layout.salt;
        let start = layout.offset;
        let end = start + 24;
        let plain = Zeroizing::new(
            XChaCha20Poly1305::new((&*key).into())
                .decrypt(
                    XNonce::from_slice(&b[start..end]),
                    Payload {
                        msg: &b[end..],
                        aad: &b[..end],
                    },
                )
                .map_err(|_| BAD)?,
        );
        let mut data: Data = serde_json::from_slice(&plain).map_err(|_| BAD)?;
        data.validate_loaded()?;
        if data.owner.is_some() != layout.linked
            || (start == 24 && !data.passkeys.is_empty())
            || ![1, 2, 5, 10, 15, 30].contains(&data.minutes)
        {
            return Err(BAD);
        }
        Ok(Self {
            key,
            salt,
            data,
            protection: layout.protection,
            digest: Sha256::digest(b).into(),
        })
    }
    pub fn linked(path: &Path) -> bool {
        let mut head = [0; 8];
        fs::File::open(path)
            .and_then(|mut f| f.read_exact(&mut head))
            .is_ok()
            && (head == *LINKED || head == *protection::GOOGLE)
    }
    pub fn usb_mode(path: &Path) -> &'static str {
        let mut b = Vec::new();
        if fs::File::open(path)
            .and_then(|f| f.take(16500).read_to_end(&mut b))
            .is_ok()
            && let Ok(v) = Layout::parse(&b)
            && v.protection.active()
        {
            return if v.protection.strict() {
                "strict"
            } else {
                "quick"
            };
        }
        "off"
    }
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn verify(&self, path: &Path) -> Res<Vec<u8>> {
        let b = read(path)?;
        if Sha256::digest(&b)[..] != self.digest {
            return Err(CHANGED);
        }
        Ok(b)
    }
    pub fn backup(&self, path: &Path, dest: &Path) -> Res<()> {
        atomic(dest, &self.verify(path)?, false)
    }
    #[cfg(test)]
    pub fn restore(path: &Path, b: &[u8], pass: &str) -> Res<Self> {
        Self::restore_checked(path, b, pass, None, false)
    }
    #[cfg(test)]
    pub fn recover(path: &Path, b: &[u8], pass: &str) -> Res<Self> {
        Self::restore_checked(path, b, pass, None, true)
    }
    #[cfg(test)]
    pub fn restore_checked(
        path: &Path,
        b: &[u8],
        pass: &str,
        user: Option<&crate::google::Identity>,
        archive: bool,
    ) -> Res<Self> {
        let v = Self::open(b, pass)?;
        Self::restore_verified(path, b, v, user, archive)
    }
    pub fn restore_verified(
        path: &Path,
        b: &[u8],
        v: Self,
        user: Option<&crate::google::Identity>,
        archive: bool,
    ) -> Res<Self> {
        if Sha256::digest(b)[..] != v.digest {
            return Err(CHANGED);
        }
        crate::google::require(v.data.owner.as_ref(), user)?;
        if !archive {
            atomic(path, b, false)?;
            return Ok(v);
        }
        let original = read(path)?;
        let archive = path.with_file_name(format!("anterior-{}-{}.nacar", now(), uid()?));
        atomic(&archive, &original, false)?;
        if read(path)? != original {
            return Err(CHANGED);
        }
        atomic(path, b, true)?;
        Ok(v)
    }
    pub fn reconfigure(
        &mut self,
        path: &Path,
        old: &str,
        new: &str,
        mode: protection::Mode,
        device: &dyn Device,
    ) -> Res<()> {
        valid_master(new)?;
        let mut v = Self::authenticate(&self.verify(path)?, old, device)?;
        v.salt = random()?;
        (v.protection, v.key) = Protection::configure(mode, new, &v.salt, device)?;
        let next = v.seal(&v.data)?;
        let verified = Self::decode(&next, v.key.clone(), Layout::parse(&next)?)?;
        self.verify(path)?;
        device.check()?;
        atomic(path, &next, true)?;
        *self = verified;
        Ok(())
    }
    pub fn change(&mut self, path: &Path, old: &str, new: &str) -> Res<()> {
        if self.protection.active() {
            return Err("Vuelve a registrar las llaves al cambiar la clave.");
        }
        valid_master(new)?;
        let mut v = Self::open(&self.verify(path)?, old)?;
        v.salt = random()?;
        v.key = derive(new, &v.salt)?;
        v.commit(path, self.data.clone())?;
        *self = v;
        Ok(())
    }
    pub fn commit(&mut self, path: &Path, data: Data) -> Res<()> {
        let b = self.seal(&data)?;
        self.verify(path)?;
        atomic(path, &b, true)?;
        self.digest = Sha256::digest(&b).into();
        self.data = data;
        Ok(())
    }
    pub fn item(&self, id: &str) -> Res<&Item> {
        self.data.items.iter().find(|x| x.id == id).ok_or(MISSING)
    }
    pub fn summary(&self) -> Value {
        let mut counts = std::collections::HashMap::new();
        for i in self
            .data
            .items
            .iter()
            .filter(|x| !x.deleted && x.kind == "login")
        {
            *counts.entry(&i.password).or_insert(0) += 1;
        }
        let items:Vec<_>=self.data.items.iter().map(|x|{
 let login=x.kind=="login";
 json!({"title":x.title,"id":x.id,"kind":x.kind,"user":x.user,"urls":x.urls,"tag":x.tag,
 "otp":!x.otp.is_empty(),"favorite":x.favorite,"deleted":x.deleted,"modified":x.modified,
 "reuse":login&&counts.get(&x.password).is_some_and(|&n|n>1),
 "weak":login&&weak(&x.password),"history":x.history.len(),"notes":!x.notes.is_empty()})
 }).collect();
        json!({"items":items,"minutes":self.data.minutes,"folders":self.data.folders,"googleEmail":self.data.owner.as_ref().map(|u|&u.email)})
    }
}

pub fn weak(s: &str) -> bool {
    let s = Zeroizing::new(s.to_lowercase());
    s.chars().count() < 14
        || ["password", "contraseña", "qwerty", "123456", "abcdef"]
            .iter()
            .any(|x| s.contains(x))
        || s.chars().collect::<std::collections::HashSet<_>>().len() < 6
}
pub fn origin(s: &str) -> Res<String> {
    let bad = "Usa una dirección HTTPS válida, sin usuario ni contraseña.";
    if s.chars().any(|c| c.is_control() || c == '\\') {
        return Err(bad);
    }
    let u = url::Url::parse(s).map_err(|_| bad)?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.host().is_none()
    {
        return Err(bad);
    }
    Ok(u.origin().ascii_serialization())
}
impl Item {
    /// The editor never needs previous passwords or internal state flags.
    pub fn edit_fields(&self) -> Value {
        json!({
            "id":self.id, "kind":self.kind, "title":self.title,
            "user":self.user, "password":self.password, "urls":self.urls,
            "notes":self.notes, "tag":self.tag, "otp":self.otp,
            "favorite":self.favorite
        })
    }

    pub fn matches(&self, site: &str) -> bool {
        self.kind == "login"
            && !self.deleted
            && self
                .urls
                .lines()
                .any(|line| origin(line).is_ok_and(|s| s == site))
    }
    pub fn validate(&mut self) -> Res<()> {
        self.title = self.title.trim().to_owned();
        self.tag = folder_path(&self.tag)?;
        if self.title.is_empty()
            || self.title.len() > 300
            || self.tag.len() > 120
            || self.user.len() > 1024
            || self.password.len() > 8192
            || self.notes.len() > 131072
            || self.urls.len() > 8192
            || self.otp.len() > 256
        {
            return Err("Revisa el título y la longitud de los campos.");
        }
        if !matches!(self.kind.as_str(), "login" | "note" | "card") {
            return Err("Tipo desconocido.");
        }
        if self.kind == "login" {
            if self.password.is_empty() {
                return Err("Escribe una contraseña o genera una.");
            }
            let mut urls = vec![];
            for s in self.urls.lines().map(str::trim).filter(|x| !x.is_empty()) {
                let url = if s.contains("://") {
                    s.to_owned()
                } else {
                    format!("https://{s}")
                };
                origin(&url)?;
                urls.push(url)
            }
            self.urls = urls.join("\n");
            if self.urls.len() > 8192 {
                return Err("Revisa el título y la longitud de los campos.");
            }
            if !self.otp.is_empty() {
                code(&self.otp, now())?;
            }
        } else if self.kind == "note" && self.notes.trim().is_empty() {
            return Err("Escribe el contenido de la nota.");
        } else if self.kind == "card" && self.password.is_empty() {
            return Err("Falta el número de la tarjeta.");
        }
        Ok(())
    }
}
impl Data {
    /// An authenticated file may come from another implementation. Check the
    /// invariants relied on by the editor and IPC before returning any entry.
    fn validate_loaded(&mut self) -> Res<()> {
        crate::passkey::validate(&self.passkeys)?;
        let mut ids = std::collections::HashSet::with_capacity(self.items.len());
        for item in &mut self.items {
            if item.id.len() != 32
                || !item
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                || item.history.len() > 5
                || item.history.iter().any(|old| old.len() > 8192)
                || (item.kind != "login" && !item.history.is_empty())
                || item.urls.len() > 8192
            {
                return Err(BAD);
            }
            item.validate().map_err(|_| BAD)?;
            if item.urls.len() > 8192 || !ids.insert(item.id.as_str()) {
                return Err(BAD);
            }
        }
        for name in &self.folders {
            if name.is_empty() || folder_path(name).as_ref().ok() != Some(name) {
                return Err(BAD);
            }
        }
        Ok(())
    }

    pub fn save(&mut self, mut x: Item) -> Res<String> {
        x.validate()?;
        self.add_folder(&x.tag)?;
        x.modified = now();
        x.deleted = false;
        x.history.clear();
        if x.id.is_empty() {
            x.id = uid()?;
            let id = x.id.clone();
            self.items.push(x);
            Ok(id)
        } else {
            let prev = self
                .items
                .iter_mut()
                .find(|a| a.id == x.id && !a.deleted && a.kind == x.kind)
                .ok_or(MISSING)?;
            x.history = prev.history.clone();
            if x.kind == "login" && prev.password != x.password {
                x.history.insert(0, prev.password.clone());
                x.history.truncate(5);
            }
            *prev = x;
            Ok(prev.id.clone())
        }
    }
    pub fn parse_csv(
        bytes: &[u8],
        language: crate::preferences::Language,
    ) -> Res<(Vec<Item>, usize)> {
        let err =
            "CSV no válido. Usa UTF-8 y columnas name, url, username, password y note (opcional).";
        if bytes.contains(&0) {
            return Err(err);
        }
        // A shifted field can expose the password as a title or a username.
        // Require the header width on every row and one unambiguous mapping.
        let mut csv = csv::ReaderBuilder::new().flexible(false).from_reader(bytes);
        let h = csv.headers().map_err(|_| err)?;
        let pos = |names: &[&str]| {
            let mut columns = h.iter().enumerate().filter_map(|(i, k)| {
                names
                    .contains(&k.trim().to_lowercase().as_str())
                    .then_some(i)
            });
            let column = columns.next();
            if columns.next().is_some() {
                return Err(err);
            }
            Ok(column)
        };
        let name = pos(&["name", "title", "nombre", "título"])?;
        let url = pos(&["url", "website", "sitio web"])?.ok_or(err)?;
        let usr = pos(&["username", "user name", "usuario", "nombre de usuario"])?.ok_or(err)?;
        let pass = pos(&["password", "contraseña"])?.ok_or(err)?;
        let note = pos(&["note", "notes", "notas", "nota"])?;
        let mut rows = Vec::new();
        let mut skipped = 0;
        for (i, row) in csv.records().enumerate() {
            if i >= 10000 {
                return Err("El CSV supera las 10 000 filas. Divídelo en archivos más pequeños.");
            }
            let r = row.map_err(|_| err)?;
            let get = |idx| r.get(idx).unwrap_or("").trim_matches('\0');
            let mut x = Item {
                title: name.map(get).unwrap_or("").to_owned(),
                kind: "login".into(),
                user: get(usr).into(),
                password: get(pass).into(),
                urls: get(url).trim().to_owned(),
                notes: note.map(get).unwrap_or("").into(),
                tag: language.tr("Importadas").into(),
                deleted: false,
                modified: 0,
                id: String::new(),
                favorite: false,
                history: vec![],
                otp: String::new(),
            };
            // CSV addresses must already be absolute. Never re-interpret a
            // malformed scheme as a bare host in the manual editor.
            let site = x
                .urls
                .get(..8)
                .filter(|s| s.eq_ignore_ascii_case("https://"))
                .filter(|_| !x.urls[8..].starts_with('/'))
                .and_then(|_| origin(&x.urls).ok());
            if x.title.trim().is_empty() {
                x.title = site
                    .clone()
                    .unwrap_or_else(|| language.tr("Importadas").into());
            }
            if !x.urls.is_empty() && site.is_none() {
                x.notes.push_str(&format!(
                    "\n{}: {}",
                    language.tr("URL sin autocompletar"),
                    x.urls
                ));
                x.urls.clear();
            }
            if x.validate().is_err() {
                skipped += 1
            } else {
                rows.push(x)
            }
        }
        Ok((rows, skipped))
    }
}
pub fn code(secret: &str, time: u64) -> Res<String> {
    use hmac::{Hmac, KeyInit, Mac};
    let err = "La clave TOTP debe ser Base32 de al menos 16 símbolos.";
    let mut s = Zeroizing::new(
        secret
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect::<String>(),
    );
    s.make_ascii_uppercase();
    let key = Zeroizing::new(
        data_encoding::BASE32_NOPAD
            .decode(s.trim_end_matches('=').as_bytes())
            .map_err(|_| err)?,
    );
    if key.len() < 10 {
        return Err(err);
    }
    let mut mac = Hmac::<sha1::Sha1>::new_from_slice(&key).map_err(|_| err)?;
    mac.update(&(time / 30).to_be_bytes());
    let b: Zeroizing<[u8; 20]> = Zeroizing::new(mac.finalize().into_bytes().into());
    let j = (b[19] & 15) as usize;
    let n = u32::from_be_bytes(b[j..j + 4].try_into().unwrap()) & 0x7fff_ffff;
    Ok(format!("{:06}", n % 1_000_000))
}
pub fn generate(len: usize, digits: bool, symbols: bool, upper: bool) -> Res<String> {
    generate_with(len, digits, symbols, upper, secure_fill)
}

fn generate_with(
    len: usize,
    digits: bool,
    symbols: bool,
    upper: bool,
    mut fill: impl FnMut(&mut [u8]) -> Res<()>,
) -> Res<String> {
    const MAX_LEN: usize = 96;
    if !(12..=MAX_LEN).contains(&len) {
        return Err("Longitud incorrecta.");
    }
    let mut sets = vec![&b"abcdefghijkmnpqrstuvwxyz"[..]];
    if upper {
        sets.push(b"ABCDEFGHJKLMNPQRSTUVWXYZ")
    }
    if digits {
        sets.push(b"23456789")
    }
    if symbols {
        sets.push(b"!#$%&()*+,-./:;<=>?@[]^_{}~")
    }
    let pool = sets.concat();
    // Only use complete multiples of the alphabet size, so every character
    // has exactly the same number of possible input bytes.
    let limit = 256 - 256 % pool.len();
    let mut bytes = Zeroizing::new([0u8; 128]);
    let mut candidate = Zeroizing::new([0u8; MAX_LEN]);
    let mut used = 0;
    // Bound retries even if the source keeps returning unusable bytes.
    for _ in 0..128 {
        fill(&mut bytes[..])?;
        for &byte in bytes.iter() {
            let index = usize::from(byte);
            if index >= limit {
                continue;
            }
            candidate[used] = pool[index % pool.len()];
            used += 1;
            if used == len {
                let out = &candidate[..len];
                // Retry the whole password to preserve uniformity among valid strings.
                if sets.iter().all(|set| out.iter().any(|c| set.contains(c))) {
                    return String::from_utf8(out.to_vec()).map_err(|_| IO);
                }
                used = 0;
            }
        }
    }
    Err(NO_RANDOM)
}

#[cfg(test)]
mod tests {
    use super::*;
    const PASS: &str = "sólo para prueba 3849";
    fn sample() -> Item {
        serde_json::from_value(json!({"title":"Prueba bancaria","kind":"login","password":"contraseña de ejemplo","user":"nadie@example.com","urls":"https://login.example.com/path"})).unwrap()
    }
    #[test]
    fn editor_omits_password_history() {
        let mut item = sample();
        item.history.push("previous sample".into());
        let reply = item.edit_fields();
        assert!(reply.get("history").is_none());
        assert_eq!(reply["title"], item.title);
        assert_eq!(reply["password"], item.password);
    }
    #[test]
    fn validate_restore_before_replacing_vault() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("vault");
        let v = Vault::create(&path, PASS).unwrap();
        let original = read(&path).unwrap();
        let mut data = v.data.clone();
        data.save(sample()).unwrap();
        data.items[0].id = "invalid".into();
        let incompatible = v.seal(&data).unwrap();
        assert!(Vault::restore_checked(&path, &incompatible, PASS, None, true).is_err());
        assert_eq!(read(&path).unwrap(), original);
        data.items[0].id = uid().unwrap();
        assert!(data.validate_loaded().is_ok());
        data.items.push(data.items[0].clone());
        assert!(data.validate_loaded().is_err());
        data.items.pop();
        data.items[0].kind = "unknown".into();
        assert!(data.validate_loaded().is_err());
        data.items[0].kind = "login".into();
        data.items[0].history = vec![String::new(); 6];
        assert!(data.validate_loaded().is_err());
    }
    #[test]
    fn encrypted_roundtrip_and_tamper() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v.nacar");
        let mut v = Vault::create(&path, PASS).unwrap();
        let mut d = v.data.clone();
        d.save(sample()).unwrap();
        v.commit(&path, d).unwrap();
        let b = read(&path).unwrap();
        assert!(!String::from_utf8_lossy(&b).contains("Prueba bancaria"));
        assert!(!String::from_utf8_lossy(&b).contains("contraseña"));
        assert!(Vault::open(&b, "prueba").is_err());
        assert_eq!(Vault::open(&b, PASS).unwrap().data.items.len(), 1);
        for i in [0, 12, 24, 51, b.len() - 1] {
            let mut bad = b.clone();
            bad[i] ^= 1;
            assert!(Vault::open(&bad, PASS).is_err());
        }
        assert!(Vault::open(&b[..b.len() - 1], PASS).is_err());
        assert!(Vault::create(&path, PASS).is_err());
        v.commit(&path, v.data.clone()).unwrap();
        assert_ne!(b, read(&path).unwrap());
        fs::write(&path, &b).unwrap();
        assert!(v.commit(&path, v.data.clone()).is_err());
    }
    #[test]
    fn backups_and_rotation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v.nacar");
        let copy = dir.path().join("backup");
        let restore = dir.path().join("restored");
        let mut v = Vault::create(&path, PASS).unwrap();
        v.backup(&path, &copy).unwrap();
        let bytes = read(&copy).unwrap();
        assert!(Vault::restore(&restore, &bytes, "no").is_err());
        assert!(!restore.exists());
        Vault::restore(&restore, &bytes, PASS).unwrap();
        assert!(Vault::restore(&restore, &bytes, PASS).is_err());
        let next = "otra prueba con 🔒";
        v.change(&path, PASS, next).unwrap();
        assert!(Vault::open(&read(&path).unwrap(), PASS).is_err());
        assert!(Vault::open(&read(&path).unwrap(), next).is_ok());
        assert!(Vault::open(&read(&copy).unwrap(), PASS).is_ok());
        assert!(Vault::recover(&path, &bytes, "no").is_err());
        assert!(Vault::open(&read(&path).unwrap(), next).is_ok());
        Vault::recover(&path, &bytes, PASS).unwrap();
        assert_eq!(read(&path).unwrap(), bytes);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 4);
    }
    #[test]
    fn url_policy() {
        let mut i = sample();
        assert!(i.matches("https://login.example.com"));
        for s in [
            "https://login.example.com:8443",
            "https://login.example.com.fake.org",
            "http://login.example.com",
            "https://example.com",
            "https://sub.login.example.com",
        ] {
            assert!(!i.matches(s))
        }
        for bad in [
            "https://login.example.com@evil.org",
            "file:///c:/",
            "http://example.org",
            "javascript:alert(1)",
            "https://a\\@b",
        ] {
            assert!(origin(bad).is_err())
        }
        i.deleted = true;
        assert!(!i.matches("https://login.example.com"));
    }
    #[test]
    fn totp_sha1_vectors_and_time_steps() {
        // RFC 4226 Appendix D and RFC 6238 Appendix B, reduced to six digits.
        let rfc_example = data_encoding::BASE32_NOPAD.encode(b"12345678901234567890");
        for (time, expected) in [
            (0, "755224"),
            (29, "755224"),
            (30, "287082"),
            (59, "287082"),
            (60, "359152"),
            (1_111_111_109, "081804"),
            (1_111_111_111, "050471"),
            (1_234_567_890, "005924"),
            (2_000_000_000, "279037"),
            (20_000_000_000, "353130"),
        ] {
            assert_eq!(code(&rfc_example, time).unwrap(), expected, "time {time}");
        }
    }
    #[test]
    fn totp_accepts_formatted_base32_and_rejects_bad_keys() {
        assert_eq!(
            code("gezdgnbv-gy3tqojq gezdgnbv-gy3tqojq", 59).unwrap(),
            "287082"
        );
        let padded = data_encoding::BASE32.encode(b"12345678901");
        assert_eq!(
            code(&padded, 30).unwrap(),
            code(padded.trim_end_matches('='), 30).unwrap()
        );
        for invalid in ["", "AAAA", "GEZDGNBVGY3TQOJ!", "GEZDGNBV=GY3TQOJQ"] {
            assert!(code(invalid, 0).is_err());
        }
    }
    #[test]
    fn generator_classes() {
        for mask in 0..8 {
            let (digits, symbols, upper) = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0);
            for len in [12, 24, 96] {
                let s = generate(len, digits, symbols, upper).unwrap();
                assert_eq!(s.len(), len);
                assert!(s.contains(|c: char| c.is_ascii_lowercase()));
                assert_eq!(s.contains(|c: char| c.is_ascii_digit()), digits);
                assert_eq!(s.contains(|c: char| c.is_ascii_punctuation()), symbols);
                assert_eq!(s.contains(|c: char| c.is_ascii_uppercase()), upper);
            }
        }
        for len in [0, 11, 97, usize::MAX] {
            assert!(generate(len, true, false, true).is_err());
        }
    }
    #[test]
    fn generator_discards_partial_ranges_and_incomplete_candidates() {
        // For 24 letters the last 16 byte values would bias the first 16 letters.
        let s = generate_with(24, false, false, false, |bytes| {
            for (i, b) in bytes.iter_mut().enumerate() {
                *b = (i as u8).wrapping_add(240);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(s, "abcdefghijkmnpqrstuvwxyz");
        let s = generate_with(12, true, false, false, |bytes| {
            bytes.fill(0);
            bytes[12..23].fill(1);
            bytes[23] = 24;
            Ok(())
        })
        .unwrap();
        assert_eq!(s, "bbbbbbbbbbb2");
    }
    #[test]
    fn generator_fails_closed_on_unavailable_or_unusable_randomness() {
        let mut calls = 0;
        let result = generate_with(12, false, false, false, |bytes| {
            calls += 1;
            if calls == 1 {
                bytes.fill(255);
                bytes[..11].fill(1);
                Ok(())
            } else {
                bytes.fill(0);
                Err(NO_RANDOM)
            }
        });
        assert_eq!(result, Err(NO_RANDOM));
        assert_eq!(calls, 2);
        assert_eq!(
            generate_with(12, true, true, true, |bytes| {
                bytes.fill(0);
                Ok(())
            }),
            Err(NO_RANDOM)
        );
    }
    #[test]
    fn csv_rejects_shifted_fields_and_duplicate_aliases() {
        for csv in [
            "name,url,username,password\nn,https://example.org,secret\n",
            "name,url,username,password\nn,https://example.org,a,b,c\n",
            "username,password,url,usuario\na,b,https://example.org,c\n",
            "url,username,PASSWORD, contraseña \nhttps://example.org,a,b,c\n",
            "name,url,username,password,note,notes\nn,https://example.org,a,b,c,d\n",
        ] {
            assert!(Data::parse_csv(csv.as_bytes(), crate::preferences::Language::En).is_err());
        }
    }

    #[test]
    fn csv_never_reinterprets_an_ambiguous_scheme() {
        let csv = b"url,username,password,note\nhttps:/example.org,alex,test,\nhttps:///example.org,b,test,\nHTTPS://example.org,c,\"a,b\",ok\n";
        let (rows, skipped) = Data::parse_csv(csv, crate::preferences::Language::En).unwrap();
        assert_eq!((rows.len(), skipped), (3, 0));
        for row in &rows[..2] {
            assert!(row.urls.is_empty() && row.notes.contains("example.org"));
        }
        assert!(rows[2].matches("https://example.org"));
        assert_eq!(rows[2].password, "a,b");
    }

    #[test]
    fn ids_preserve_the_128_bit_hex_format() {
        let id = uid().unwrap();
        assert_eq!(
            data_encoding::HEXLOWER.decode(id.as_bytes()).unwrap().len(),
            16
        );
        assert_ne!(id, uid().unwrap());
    }
    #[test]
    fn csv_history() {
        let mut d = Data {
            minutes: 5,
            passkeys: vec![],
            items: vec![],
            folders: vec![],
            owner: None,
        };
        let csv=b"name,url,username,password,note\nCuenta,https://example.org,A,abcd,hello\nCuenta,https://example.org,A,abcd,hello\nOtro,http://legacy.test,B,test,ok";
        let (rows, skipped) = Data::parse_csv(csv, crate::preferences::Language::En).unwrap();
        assert_eq!(skipped, 0);
        assert_eq!(rows.len(), 3);
        for x in rows.into_iter().step_by(2) {
            d.save(x).unwrap();
        }
        assert_eq!(d.items[0].tag, "Imported");
        assert!(d.items[1].urls.is_empty());
        for i in 0..9 {
            let mut x = d.items[0].clone();
            x.password = format!("new{i}");
            d.save(x).unwrap();
        }
        assert_eq!(d.items[0].history.len(), 5);
        assert_eq!(d.items[0].history[0], "new7");
    }
}

fn folder_path(raw: &str) -> Res<String> {
    if raw.trim().is_empty() {
        return Ok(String::new());
    }
    let parts: Vec<_> = raw.split('/').map(str::trim).collect();
    if parts.len() > 12
        || raw.len() > 120
        || parts.iter().any(|s| {
            s.is_empty()
                || *s == "."
                || *s == ".."
                || s.contains('\\')
                || s.chars().any(|c| c.is_control())
        })
    {
        return Err("Usa nombres de carpeta separados por / y un máximo de 12 niveles.");
    }
    Ok(parts.join("/"))
}
impl Data {
    fn add_folder(&mut self, path: &str) -> Res<()> {
        if path.is_empty() {
            return Ok(());
        }
        let mut name = String::new();
        for part in path.split('/') {
            if !name.is_empty() {
                name.push('/')
            }
            name.push_str(part);
            if !self.folders.contains(&name) {
                self.folders.push(name.clone())
            }
        }
        Ok(())
    }
    pub fn folder(&mut self, old: &str, new: &str, remove: bool) -> Res<String> {
        let old = folder_path(old)?;
        let new = folder_path(new)?;
        let occupied =
            |s: &str| s == old || s.strip_prefix(&old).is_some_and(|s| s.starts_with('/'));
        if remove {
            if old.is_empty()
                || self.items.iter().any(|x| occupied(&x.tag))
                || self.folders.iter().any(|x| x != &old && occupied(x))
            {
                return Err(
                    "Vacía primero la carpeta, incluidas las entradas de la papelera y las subcarpetas.",
                );
            }
            self.folders.retain(|p| p != &old);
            return Ok(String::new());
        }
        if new.is_empty() || self.folders.contains(&new) || (!old.is_empty() && occupied(&new)) {
            return Err("Escribe una ruta nueva y válida.");
        }
        if !old.is_empty() {
            let replace = |s: &str| folder_path(&format!("{new}{}", &s[old.len()..]));
            for x in &mut self.items {
                if occupied(&x.tag) {
                    x.tag = replace(&x.tag)?
                }
            }
            for s in &mut self.folders {
                if occupied(s) {
                    *s = replace(s)?
                }
            }
        }
        self.add_folder(&new)?;
        Ok(new)
    }
}
#[test]
fn nested_folders() {
    let mut d = Data {
        minutes: 5,
        passkeys: vec![],
        items: vec![],
        folders: vec![],
        owner: None,
    };
    d.folder("", "Personal / Redes", false).unwrap();
    assert_eq!(d.folders.len(), 2);
    let item = serde_json::from_value(
        json!({"title":"Red social","kind":"login","password":"clave","tag":"Personal/Redes"}),
    )
    .unwrap();
    d.save(item).unwrap();
    d.folder("Personal", "Mi carpeta", false).unwrap();
    assert_eq!(d.items[0].tag, "Mi carpeta/Redes");
    assert!(d.folder("Mi carpeta/Redes", "", true).is_err());
    assert!(d.folder("Mi carpeta", "Mi carpeta/Prueba", false).is_err());
    d.items.clear();
    d.folder("Mi carpeta/Redes", "", true).unwrap();
}

#[test]
fn google_version_and_restore() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("linked");
    let dest = tmp.path().join("restored");
    let pass = "prueba linked local 9315";
    let owner = crate::google::Identity {
        uid: "owner".into(),
        project: Some("example-project".into()),
        email: "prueba@example.test".into(),
    };
    let other = crate::google::Identity {
        uid: "other".into(),
        project: owner.project.clone(),
        email: owner.email.clone(),
    };
    let mut v = Vault::create_for(&src, pass, Some(owner.clone())).unwrap();
    assert!(Vault::linked(&src));
    let b = read(&src).unwrap();
    assert!(!String::from_utf8_lossy(&b).contains("prueba@example.test"));
    assert!(Vault::restore_checked(&dest, &b, pass, Some(&other), false).is_err());
    assert!(!dest.exists());
    assert!(Vault::restore_checked(&dest, &b, pass, None, false).is_err());
    assert!(!dest.exists());
    Vault::restore_checked(&dest, &b, pass, Some(&owner), false).unwrap();
    let mut d = v.data.clone();
    d.owner = None;
    v.commit(&src, d).unwrap();
    assert!(!Vault::linked(&src));
    let mut downgrade = b;
    downgrade[5] = 1;
    assert!(Vault::open(&downgrade, pass).is_err())
}
