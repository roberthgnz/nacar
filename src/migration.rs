//! Two-phase CSV import. The only copy of the proposed passwords lives in Rust.
use crate::{preferences::Language, vault::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

struct Conflict {
    item: Item,
    update_id: Option<String>,
}
pub struct Plan {
    token: String,
    digest: [u8; 32],
    additions: Vec<Item>,
    conflicts: Vec<Conflict>,
    skipped: usize,
    duplicates: usize,
}
fn key(x: &Item) -> (String, String) {
    (
        origin(&x.urls).unwrap_or_else(|_| format!("disabled/{}", x.title)),
        x.user.clone(),
    )
}
fn canonical_url(s: &str) -> String {
    url::Url::parse(s)
        .map(|u| u.to_string())
        .unwrap_or_default()
}
fn fingerprint(x: &Item) -> [u8; 32] {
    // Do not store plaintext passwords in duplicate indexes.
    let mut hash = Sha256::new();
    for field in [&canonical_url(&x.urls), &x.user, &x.password, &x.notes] {
        hash.update(field.len().to_le_bytes());
        hash.update(field.as_bytes());
    }
    if x.urls.is_empty() {
        hash.update(x.title.as_bytes())
    }
    hash.finalize().into()
}
impl Plan {
    pub fn preview(v: &Vault, b: &[u8], lang: Language) -> Res<Self> {
        let (rows, skipped) = Data::parse_csv(b, lang)?;
        let mut plan = Self {
            token: uid()?,
            digest: v.digest(),
            additions: vec![],
            conflicts: vec![],
            skipped,
            duplicates: 0,
        };
        let mut existing = HashMap::<(String, String), Vec<&Item>>::new();
        for x in v
            .data
            .items
            .iter()
            .filter(|x| !x.deleted && x.kind == "login")
        {
            if x.urls.is_empty() {
                existing.entry(key(x)).or_default().push(x)
            }
            for site in x.urls.lines().filter_map(|s| origin(s).ok()) {
                existing.entry((site, x.user.clone())).or_default().push(x)
            }
        }
        let mut seen = HashSet::new();
        let mut grouped = HashMap::new();
        let mut distinct = Vec::new();
        for x in rows {
            if !seen.insert(fingerprint(&x)) {
                plan.duplicates += 1;
                continue;
            }
            let k = key(&x);
            let matches = existing.get(&k).map(Vec::as_slice).unwrap_or(&[]);
            if matches.iter().any(|e| {
                e.password == x.password
                    && e.urls.lines().count() <= 1
                    && canonical_url(&e.urls) == canonical_url(&x.urls)
                    && (x.notes.is_empty() || x.notes == e.notes)
            }) {
                plan.duplicates += 1;
                continue;
            }
            *grouped.entry(k).or_insert(0usize) += 1;
            distinct.push(x)
        }
        for item in distinct {
            let k = key(&item);
            let matches = existing.get(&k).map(Vec::as_slice).unwrap_or(&[]);
            if matches.is_empty() && grouped[&k] == 1 {
                plan.additions.push(item);
                continue;
            }
            // No automatic replacement of ambiguous accounts or multi-site entries.
            let update_id = match matches {
                [x] if grouped[&k] == 1
                    && !item.urls.is_empty()
                    && !item.user.trim().is_empty()
                    && x.urls.lines().count() == 1
                    && x.password != item.password =>
                {
                    Some(x.id.clone())
                }
                _ => None,
            };
            plan.conflicts.push(Conflict { item, update_id });
        }
        Ok(plan)
    }
    pub fn summary(&self) -> Value {
        let conflicts:Vec<_>=self.conflicts.iter().map(|c|json!({
            "site":origin(&c.item.urls).ok(),"user":c.item.user,"update":c.update_id.is_some()
        })).collect();
        json!({"token":self.token,"added":self.additions.len(),"skipped":self.skipped,
        "duplicates":self.duplicates,"disabled":self.additions.iter().filter(|x|x.urls.is_empty()).count(),
        "conflicts":conflicts})
    }
    pub fn matches(&self, token: &str) -> bool {
        self.token == token
    }
    pub fn apply(self, v: &Vault, token: &str, decisions: &Value) -> Res<(Data, Value)> {
        let choices = decisions.as_array().ok_or(MISSING)?;
        if !self.matches(token)
            || self.digest != v.digest()
            || choices.len() != self.conflicts.len()
        {
            return Err(MISSING);
        }
        let mut data = v.data.clone();
        let mut skipped = self.skipped + self.duplicates;
        let (mut added, mut updated, mut disabled) = (0, 0, 0);
        let mut additions = self.additions;
        for (c, choice) in self.conflicts.into_iter().zip(choices) {
            match choice.as_str() {
                Some("keep") => skipped += 1,
                Some("add") => additions.push(c.item),
                Some("update") => {
                    let id = c.update_id.ok_or(MISSING)?;
                    let mut x = v.item(&id)?.clone();
                    if !x.matches(&origin(&c.item.urls)?) || x.user != c.item.user {
                        return Err(MISSING);
                    }
                    x.password.clone_from(&c.item.password);
                    data.save(x)?;
                    updated += 1;
                }
                _ => return Err(MISSING),
            }
        }
        for x in additions {
            if x.urls.is_empty() {
                disabled += 1
            }
            data.save(x)?;
            added += 1;
        }
        Ok((
            data,
            json!({"added":added,"updated":updated,"disabled":disabled,"skipped":skipped}),
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const CSV:&[u8]=b"name,url,username,password,note\nSocial,https://example.org/a,alex,new_secret,external\nSocial,https://example.org/a,alex,new_secret,external\nOther,https://sub.example.org,alex,another,hidden\nInvalid,http://other.test,b,xyz,\n";
    #[test]
    fn preview_then_resolve_without_disclosing_passwords_or_overwriting_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault");
        let mut v = Vault::create(&path, "a synthetic test phrase").unwrap();
        let mut d = v.data.clone();
        let id=d.save(serde_json::from_value(json!({"title":"local","urls":"https://example.org","user":"alex","kind":"login","password":"old_secret","notes":"retained","favorite":true})).unwrap()).unwrap();
        v.commit(&path, d).unwrap();
        let old = read(&path).unwrap();
        for choice in ["keep", "add", "update", "invalid"] {
            let p = Plan::preview(&v, CSV, Language::En).unwrap();
            let preview = p.summary();
            for private in ["old_secret", "new_secret", "external", "hidden"] {
                assert!(!preview.to_string().contains(private))
            }
            assert_eq!(preview["duplicates"], 1);
            assert_eq!(preview["added"], 2);
            assert_eq!(preview["disabled"], 1);
            assert_eq!(preview["conflicts"].as_array().unwrap().len(), 1);
            let res = p.apply(&v, preview["token"].as_str().unwrap(), &json!([choice]));
            if choice == "invalid" {
                assert!(res.is_err());
                continue;
            }
            let (after, _) = res.unwrap();
            assert_eq!(after.items.len(), if choice == "add" { 4 } else { 3 });
            let x = after.items.iter().find(|x| x.id == id).unwrap();
            assert!(x.favorite && x.notes == "retained" && x.title == "local");
            if choice == "update" {
                assert_eq!(x.password, "new_secret");
                assert_eq!(x.history[0], "old_secret")
            } else {
                assert_eq!(x.password, "old_secret")
            }
        }
        assert_eq!(read(&path).unwrap(), old);
        let p = Plan::preview(&v, CSV, Language::Es).unwrap();
        let token = p.token.clone();
        v.commit(&path, v.data.clone()).unwrap();
        assert!(p.apply(&v, &token, &json!(["update"])).is_err());
    }
    #[test]
    fn root_slashes_and_default_ports_do_not_duplicate_accounts() {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::create(&dir.path().join("v"), "a synthetic passphrase").unwrap();
        let p=Plan::preview(&v,b"url,username,password\nhttps://example.org,a,one\nhttps://example.org:443/,a,one\nhttps://example.org:3456,a,one",Language::En).unwrap();
        assert_eq!(p.additions.len(), 2);
        assert!(p.conflicts.is_empty());
        assert_eq!(p.duplicates, 1);
    }
    #[test]
    fn conflicting_csv_rows_cannot_overwrite_and_multiline_urls_are_inert() {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::create(&dir.path().join("v"), "a synthetic passphrase").unwrap();
        let p=Plan::preview(&v,b"url,username,password\nhttps://example.org,a,one\nhttps://example.org,a,two\n\"https://example.org\nhttps://other.example\",b,three",Language::En).unwrap();
        assert_eq!(p.conflicts.len(), 2);
        assert!(p.additions[0].urls.is_empty());
        let token = p.token.clone();
        assert!(p.apply(&v, &token, &json!(["update", "keep"])).is_err());
    }
}
