//! The browser receives one-use handles scoped to an exact HTTPS origin,
//! a top-level document and a single vault revision. Approval stays in Nácar.
use crate::{App, bridge::Request, passkey, vault::*, win};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

#[derive(Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Op {
    List,
    Hello,
    Choose,
    Pick,
    Manage,
    Migrate,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wire {
    pub op: Op,
    pub site: String,
    #[serde(default)]
    pub document: String,
    #[serde(default)]
    pub code: String,
    // A missing scope must never silently become permission to release both fields.
    pub username_only: bool,
}
impl Wire {
    pub fn parse(b: &[u8]) -> Option<Self> {
        // 1.2.1 / beta.1 always ask the user to select in the desktop app.
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Legacy {
            origin: String,
        }
        if let Ok(old) = serde_json::from_slice::<Legacy>(b) {
            return (origin(&old.origin).as_deref() == Ok(&old.origin)).then_some(Self {
                op: Op::Choose,
                site: old.origin,
                document: String::new(),
                code: String::new(),
                username_only: false,
            });
        }
        let msg: Self = serde_json::from_slice(b).ok()?;
        if msg.op == Op::Migrate {
            return (msg.site.is_empty()
                && msg.document.is_empty()
                && msg.code.is_empty()
                && !msg.username_only)
                .then_some(msg);
        }
        if msg.site.len() > 512
            || origin(&msg.site).as_deref() != Ok(&msg.site)
            || !(16..=80).contains(&msg.document.len())
            || !msg
                .document
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return None;
        }
        if matches!(msg.op, Op::Pick | Op::Hello) {
            if msg.code.len() != 32 || !msg.code.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
        } else if !msg.code.is_empty() {
            return None;
        }
        Some(msg)
    }
}
pub struct Choices {
    at: Instant,
    site: String,
    document: String,
    revision: Option<[u8; 32]>,
    username_only: bool,
    handles: Vec<(String, String)>,
}
fn masked(user: &str) -> String {
    let mut chars = user
        .split('@')
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_alphanumeric());
    let prefix = chars.next().unwrap_or('•');
    let suffix = chars.next().and_then(|_| chars.next_back()).unwrap_or('•');
    format!("{prefix}•••{suffix}")
}
impl Choices {
    fn new(w: &Wire, v: Option<&Vault>, hello: bool) -> Res<(Self, Value)> {
        let mut menu = Self {
            at: Instant::now(),
            site: w.site.clone(),
            document: w.document.clone(),
            revision: v.map(Vault::digest),
            username_only: w.username_only,
            handles: vec![],
        };
        let mut result = json!({"origin":w.site,"locked":v.is_none()});
        if let Some(v) = v {
            let mut rows = vec![];
            for x in v.data.items.iter().filter(|x| x.matches(&w.site)).take(13) {
                if rows.len() == 12 {
                    result["more"] = json!(true);
                    break;
                }
                let code = uid()?;
                rows.push(json!({"code":code,"label":masked(&x.user)}));
                menu.handles.push((code, x.id.clone()));
            }
            result["accounts"] = json!(rows);
        } else if hello {
            let code = uid()?;
            result["hello"] = json!(code);
            menu.handles.push((code, String::new()));
        }
        Ok((menu, result))
    }
    pub fn expired(&self) -> bool {
        self.at.elapsed() >= Duration::from_secs(30)
    }
    fn resolve(self, w: &Wire, v: Option<&Vault>) -> Res<String> {
        if self.expired()
            || self.username_only != w.username_only
            || self.site != w.site
            || self.document != w.document
            || self.revision != v.map(Vault::digest)
            || (w.op == Op::Hello) != v.is_none()
        {
            return Err(MISSING);
        }
        self.handles
            .into_iter()
            .find(|(code, _)| code == &w.code)
            .map(|(_, id)| id)
            .ok_or(MISSING)
    }
}
impl App {
    fn suggestions(&mut self, req: Request) {
        let hello = self.hello.as_ref().is_some_and(|s| s.live())
            && !Vault::linked(&self.path)
            && Vault::usb_mode(&self.path) != "strict";
        self.choices = None;
        let Ok((menu, reply)) = Choices::new(&req.wire, self.vault.as_ref(), hello) else {
            return req.answer(json!({"error":"Cancelado"}));
        };
        self.choices = Some(menu);
        req.answer(reply)
    }
    pub fn browser_request(
        &mut self,
        mut req: Request,
        window: &tao::window::Window,
        web: &wry::WebView,
    ) {
        let error = |r: Request| r.answer(json!({"error":"Cancelado"}));
        if self.incoming.is_some()
            || !crate::bridge::enabled()
            || !self.path.exists()
            || self.ask.is_some()
            || !req.active()
        {
            req.answer(json!({"error":"Activa la integración de Nácar y cierra las solicitudes anteriores."}));
            return;
        }
        if req.wire.op == Op::List {
            self.suggestions(req);
            return;
        }
        if matches!(req.wire.op, Op::Hello | Op::Pick) {
            let Some(menu) = self.choices.take() else {
                return error(req);
            };
            let Ok(id) = menu.resolve(&req.wire, self.vault.as_ref()) else {
                return error(req);
            };
            if req.wire.op == Op::Pick {
                req.selected = Some(id);
            } else {
                if Vault::linked(&self.path) || self.login.is_some() || !id.is_empty() {
                    return error(req);
                }
                let minimized = window.is_minimized();
                window.set_minimized(false);
                window.set_focus();
                let Ok(mut status) = self.command(&json!({"op":"helloUnlock"})) else {
                    return error(req);
                };
                if !req.active() || self.deadline().check().is_err() || !crate::bridge::enabled() {
                    crate::wipe(&mut status);
                    self.lock();
                    crate::fire(web, json!({"event":"lock","state":self.status()}));
                    return error(req);
                }
                passkey::UNLOCKED.store(true, Ordering::Release);
                crate::fire(web, json!({"event":"browserUnlocked","state":status}));
                if minimized {
                    window.set_minimized(true);
                }
                self.suggestions(req);
                return;
            }
        }
        if win::LOCK.load(Ordering::SeqCst) {
            return error(req);
        }
        if req.wire.op == Op::Migrate {
            if self.vault.is_none() || self.migration.is_some() {
                req.answer(json!({"error":"unlockFirst"}));
                return;
            }
            window.set_minimized(false);
            window.set_focus();
            crate::fire(web, json!({"event":"migration"}));
            req.answer(json!({"opened":true}));
            return;
        }
        req.revision = self.vault.as_ref().map(Vault::digest);
        self.ask = Some(req);
        window.set_minimized(false);
        window.set_focus();
        let _ = web.focus();
        crate::fire(web, json!({"event":"request","request":self.request()}));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const DOC: &str = "b7a42781-98d5-4636-9004-26ba41850bc0";
    fn wire() -> Wire {
        Wire {
            op: Op::List,
            site: "https://example.org".into(),
            document: DOC.into(),
            code: String::new(),
            username_only: false,
        }
    }
    #[test]
    fn typed_requests_require_an_exact_site_and_document() {
        for site in [
            "http://example.org",
            "https://example.org/x",
            "https://a@example.org",
            "null",
        ] {
            assert!(
                Wire::parse(
                    json!({"op":"list","site":site,"document":DOC,"username_only":false})
                        .to_string()
                        .as_bytes()
                )
                .is_none()
            );
        }
        for bad in [
            json!({"op":"list","site":"https://example.org","username_only":false}),
            json!({"op":"choose","site":"https://example.org","document":DOC}),
            json!({"op":"choose","site":"https://example.org","document":DOC,"username_only":0}),
            json!({"origin":"https://example.org","op":"pick"}),
            json!({"op":"pick","site":"https://example.org","document":DOC,"code":"bad","username_only":false}),
            json!({"op":"list","site":"https://example.org","document":DOC,"password":"blocked","username_only":false}),
        ] {
            assert!(Wire::parse(bad.to_string().as_bytes()).is_none());
        }
        let msg =
            json!({"op":"choose","site":"https://example.org","document":DOC,"username_only":true});
        assert!(
            Wire::parse(msg.to_string().as_bytes())
                .unwrap()
                .username_only
        );
        assert!(Wire::parse(br#"{"op":"migrate","site":"","username_only":false}"#).is_some());
        assert_eq!(
            Wire::parse(br#"{"origin":"https://example.org"}"#)
                .unwrap()
                .op,
            Op::Choose
        );
    }
    #[test]
    fn masked_handles_expire_and_are_bound_to_origin_document_and_revision() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault");
        let mut v = Vault::create(&path, "fictional test password").unwrap();
        let mut data = v.data.clone();
        let mut id = String::new();
        for site in ["https://example.org", "https://example.org.evil.test"] {
            let saved=data.save(serde_json::from_value(json!({"title":"Private title","urls":site,"user":"testing@example.com","password":"private-secret","kind":"login"})).unwrap()).unwrap();
            if site == wire().site {
                id = saved
            }
        }
        v.commit(&path, data).unwrap();
        for i in 0..7 {
            let (mut menu, result) = Choices::new(&wire(), Some(&v), true).unwrap();
            assert_eq!(result["accounts"].as_array().unwrap().len(), 1);
            for s in [
                &id[..],
                "testing",
                "Private title",
                "private-secret",
                "example.com",
            ] {
                assert!(!result.to_string().contains(s))
            }
            let mut pick = wire();
            pick.op = Op::Pick;
            pick.code = result["accounts"][0]["code"].as_str().unwrap().into();
            match i {
                1 => pick.site.push_str(".evil.test"),
                2 => pick.document.push('1'),
                3 => menu.at -= Duration::from_secs(31),
                4 => pick.code = uid().unwrap(),
                5 => v.commit(&path, v.data.clone()).unwrap(),
                6 => pick.username_only = true,
                _ => {}
            }
            let found = menu.resolve(&pick, Some(&v));
            if i == 0 {
                assert_eq!(found.unwrap(), id)
            } else {
                assert!(found.is_err())
            }
        }
        let (menu, locked) = Choices::new(&wire(), None, true).unwrap();
        assert!(locked.get("accounts").is_none());
        let mut hello = wire();
        hello.op = Op::Hello;
        hello.code = locked["hello"].as_str().unwrap().into();
        assert!(menu.resolve(&hello, Some(&v)).is_err());
    }
}
