#![windows_subsystem = "windows"]
mod bridge;
mod browser;
mod desktop;
mod google;
mod hello;
mod migration;
mod passkey;
mod usb;
use protection::Mode as Policy;
mod preferences;
use preferences::{Mode, Preferences};
mod vault;
mod win;
use rfd::FileDialog;
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::WindowExtWindows,
    window::{Icon, WindowBuilder},
};
use vault::*;
use wry::{WebViewBuilder, WebViewBuilderExtWindows};
use zeroize::{Zeroize, Zeroizing};

enum Msg {
    Ui(Zeroizing<String>),
    Ask(bridge::Request),
    Google(u64, Res<google::Identity>),
    Tick,
    Passkey(Box<passkey::Request>),
}
struct App {
    prefs: Preferences,
    path: PathBuf,
    vault: Option<Vault>,
    hello: Option<hello::Session>,
    clip: win::Clip,
    last: Instant,
    utc: u64,
    login: Option<google::Login>,
    proof: Option<google::Proof>,
    ask: Option<bridge::Request>,
    choices: Option<browser::Choices>,
    migration: Option<migration::Plan>,
    incoming: Option<Box<passkey::Request>>,
    sync_pending: bool,
}
fn strv<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
// Preview and reuse indicators depend on existing passwords. Gate both
// decisions in Rust, before the webview can observe their result.
fn needs_confirmation(op: &str, m: &Value) -> bool {
    match op {
        "edit" | "backup" | "fill" | "previewImport" | "applyImport" | "manageBrowser" => true,
        "save" => strv(&m["item"], "kind") == "login",
        "copy" | "secret" => !matches!(strv(m, "field"), "user" | "code"),
        _ => false,
    }
}

fn wipe(v: &mut Value) {
    match v {
        Value::String(s) => s.zeroize(),
        Value::Array(a) => a.iter_mut().for_each(wipe),
        Value::Object(o) => o.values_mut().for_each(wipe),
        _ => {}
    }
}
// A native dialog may outlive the session without the event loop getting a tick.
#[derive(Clone, Copy, Default)]
struct Deadline {
    idle: Option<(Instant, u64)>,
    hello: Option<Instant>,
}
impl Deadline {
    fn check(&self) -> Res<()> {
        if win::LOCK.load(Ordering::SeqCst)
            || self
                .idle
                .is_some_and(|(mono, wall)| Instant::now() >= mono || now() >= wall)
            || self.hello.is_some_and(|t| Instant::now() >= t)
        {
            return Err(MISSING);
        }
        Ok(())
    }
}
impl App {
    fn deadline(&self) -> Deadline {
        Deadline {
            idle: self.vault.as_ref().map(|v| {
                let seconds = v.data.minutes * 60;
                (
                    self.last + Duration::from_secs(seconds),
                    self.utc.saturating_add(seconds),
                )
            }),
            hello: self.hello.as_ref().map(hello::Session::deadline),
        }
    }
    fn touch(&mut self) {
        self.last = Instant::now();
        self.utc = now();
    }
    fn clear_requests(&mut self) {
        self.choices = None;
        self.migration = None;
        self.incoming = None;
        self.ask = None;
    }
    fn lock(&mut self) {
        self.clear_requests();
        passkey::UNLOCKED.store(false, Ordering::Release);
        if let (Some(s), Some(v)) = (&mut self.hello, &self.vault) {
            s.locked_digest = Some(v.digest());
        }
        self.vault = None;
        self.proof = None;
        self.login = None;
        self.clip.clear(true)
    }
    fn expired(&mut self) -> bool {
        let locked = win::LOCK.swap(false, Ordering::SeqCst);
        if self.hello.as_ref().is_some_and(|s| !s.live()) {
            self.hello = None;
            return true;
        }
        locked || self.deadline().check().is_err()
    }
    fn request(&self) -> Value {
        if let Some(a) = &self.ask {
            let ids: Vec<_> = self
                .vault
                .iter()
                .flat_map(|v| v.data.items.iter())
                .filter(|x| {
                    x.matches(&a.wire.site) && a.selected.as_ref().is_none_or(|id| id == &x.id)
                })
                .map(|x| &x.id)
                .collect();
            json!({"site":a.wire.site,"token":a.token,"ids":ids,"manage":a.wire.op==browser::Op::Manage, "usernameOnly":a.wire.username_only})
        } else {
            Value::Null
        }
    }
    fn status(&self) -> Value {
        json!({
            "googleEnabled": cfg!(feature = "google"),
            "passkeyRequest":self.incoming.as_ref().map(|r|r.summary(self.vault.as_ref())),
            "provider":passkey::state(),
            "syncPending":self.sync_pending,
            "passkeys":self.vault.as_ref().map(|v|v.data.passkeys.iter().map(passkey::Credential::summary).collect::<Vec<_>>()),
            "usb": Vault::usb_mode(&self.path),
            "usbReady":usb::available(),
            "hello": self.hello.as_ref().is_some_and(hello::Session::live),
            "confirmHello": self.hello.as_ref().is_some_and(|s|s.confirm),
            "exists": self.path.exists(),
            "linked": Vault::linked(&self.path),
            "data": self.vault.as_ref().map(Vault::summary),
            "request": self.request(),
            "connected": bridge::enabled()
        })
    }
    fn command(&mut self, m: &Value) -> Res<Value> {
        let op = strv(m, "op");
        let id = strv(m, "id");
        let p = &self.path;
        let deadline = self.deadline();
        deadline.check()?;
        let device = usb::Usb(self.clip.hwnd, deadline);
        let verified = self.proof.as_ref().and_then(google::Proof::user);
        match op {
            "google" | "accountChange" if !cfg!(feature = "google") => {
                return Err(google::DISABLED);
            }
            "cancelGoogle" => {
                self.login = None;
                self.proof = None;
                return Ok(Value::Null);
            }
            "status" => return Ok(self.status()),
            "lock" => {
                self.lock();
                return Ok(self.status());
            }
            "touch" => {
                self.touch();
                return Ok(Value::Null);
            }
            "declinePasskey" => {
                if self
                    .incoming
                    .as_ref()
                    .is_some_and(|r| r.token() == strv(m, "token"))
                {
                    self.incoming = None
                }
                return Ok(Value::Null);
            }
            "cancel" => {
                if self
                    .ask
                    .as_ref()
                    .is_some_and(|r| r.token == strv(m, "token"))
                {
                    self.ask = None;
                }
                return Ok(Value::Null);
            }
            "helloUnlock" => {
                if self.vault.is_some() {
                    return Err(MISSING);
                }
                let session = self.hello.as_ref().ok_or(MISSING)?;
                let key = session.unlock(self.clip.hwnd)?;
                let unlocked = Vault::open_key(&read(p)?, key)?;
                if session.locked_digest != Some(unlocked.digest()) {
                    return Err(MISSING);
                }
                deadline.check()?;
                google::require(
                    unlocked.data.owner.as_ref(),
                    self.proof.as_ref().and_then(google::Proof::user),
                )?;
                self.vault = Some(unlocked);
                self.proof = None;
                self.login = None;
                self.choices = None;
                self.touch();
                return Ok(self.status());
            }
            "create" | "unlock" | "usbUnlock" | "restore" => {
                if self.vault.is_some() {
                    return Err("La bóveda ya está abierta.");
                }
                let pass = strv(m, "pass");
                self.vault = Some(match op {
                    "create" => {
                        let owner = if m["google"] == true {
                            Some(
                                verified
                                    .ok_or("Vuelve a iniciar sesión con Google.")?
                                    .clone(),
                            )
                        } else {
                            None
                        };
                        Vault::create_for(p, pass, owner)?
                    }
                    "restore" => {
                        let source = FileDialog::new()
                            .add_filter(self.prefs.language.tr("Copia cifrada"), &["nacar"])
                            .pick_file()
                            .ok_or("Operación cancelada.")?;
                        let b = read(&source)?;
                        let v = Vault::authenticate(&b, pass, &device)?;
                        deadline.check()?;
                        Vault::restore_verified(
                            p,
                            &b,
                            v,
                            self.proof.as_ref().and_then(google::Proof::user),
                            p.exists() && m["archive"] == true,
                        )?
                    }
                    _ => {
                        let bytes = read(p)?;
                        let unlocked = if op == "usbUnlock" {
                            Vault::access(&bytes, pass, Some(&device))?
                        } else {
                            Vault::authenticate(&bytes, pass, &device)?
                        };
                        unlocked.verify(p)?;
                        deadline.check()?;
                        google::require(
                            unlocked.data.owner.as_ref(),
                            self.proof.as_ref().and_then(google::Proof::user),
                        )?;
                        unlocked
                    }
                });
                if matches!(op, "restore" | "create") {
                    self.sync_pending = matches!(passkey::state(), "on" | "disabled");
                    self.clear_requests();
                    self.hello = None;
                } else if let Some(s) = &self.hello
                    && s.locked_digest != self.vault.as_ref().map(Vault::digest)
                {
                    self.hello = None;
                }
                self.proof = None;
                self.login = None;
                self.choices = None;
                self.touch();
                return Ok(self.status());
            }
            _ => {}
        }
        let v = self.vault.as_mut().ok_or("Desbloquea tu bóveda.")?;
        if needs_confirmation(op, m)
            && let Some(s) = self.hello.as_ref().filter(|s| s.confirm)
        {
            s.verify(self.clip.hwnd, &v.key)?;
            deadline.check()?;
            v.verify(p)?;
        }
        match op {
            "enableHello" | "disableHello" => {
                if v.protection.strict() {
                    return Err(protection::USB_ERROR);
                }
                let _auth = Vault::open(&v.verify(p)?, strv(m, "pass"))?;
                let next = if op == "enableHello" {
                    Some(hello::Session::enable(
                        self.clip.hwnd,
                        &v.key,
                        m["confirm"] == true,
                    )?)
                } else {
                    None
                };
                deadline.check()?;
                v.verify(p)?;
                self.hello = next;
            }
            "approvePasskey" => {
                if !self
                    .incoming
                    .as_ref()
                    .is_some_and(|r| r.token() == strv(m, "token"))
                {
                    return Err(MISSING);
                }
                let request = self.incoming.take().ok_or(MISSING)?;
                let created = request.approve(v, p, self.clip.hwnd, id, deadline)?;
                if created {
                    self.sync_pending = passkey::sync(&v.data.passkeys).is_err();
                }
            }
            "providerSettings" => {
                win::launch("ms-settings:passkeys")?;
                return Ok(Value::Null);
            }
            "providerSync" | "providerOn" | "providerOff" | "deletePasskey" => {
                let _auth = Vault::authenticate(&v.verify(p)?, strv(m, "pass"), &device)?;
                deadline.check()?;
                v.verify(p)?;
                self.incoming = None;
                if op == "deletePasskey" {
                    let mut data = v.data.clone();
                    let n = data.passkeys.len();
                    data.passkeys.retain(|c| c.id() != id);
                    if n == data.passkeys.len() {
                        return Err(MISSING);
                    }
                    v.commit(p, data)?;
                    if matches!(passkey::state(), "on" | "disabled") {
                        self.sync_pending = passkey::sync(&v.data.passkeys).is_err();
                    }
                } else if op == "providerSync" {
                    passkey::sync(&v.data.passkeys)?;
                    self.sync_pending = false;
                } else {
                    passkey::register(op == "providerOn")?;
                    self.sync_pending =
                        op == "providerOn" && passkey::sync(&v.data.passkeys).is_err();
                }
            }
            "setUsb" => {
                let mode = match strv(m, "policy") {
                    "quick" => Policy::Quick,
                    "strict" => Policy::Strict,
                    "off" => Policy::Password,
                    _ => return Err(MISSING),
                };
                let pass = strv(m, "pass");
                v.reconfigure(p, pass, pass, mode, &device)?;
                self.clear_requests();
                self.hello = None;
            }
            "accountChange" => {
                let original = Vault::authenticate(&v.verify(p)?, strv(m, "pass"), &device)?;
                let verified = self.proof.as_ref().and_then(google::Proof::user);
                let mut data = original.data.clone();
                data.owner = if m["unlink"] == true {
                    None
                } else {
                    if data.owner.is_some() {
                        return Err("Desvincula primero tu cuenta actual.");
                    }
                    Some(
                        verified
                            .ok_or("Vuelve a iniciar sesión con Google.")?
                            .clone(),
                    )
                };
                deadline.check()?;
                v.commit(p, data)?;
                self.clear_requests();
                self.hello = None;
                self.proof = None;
                self.login = None;
                return Ok(self.status());
            }
            "cancelImport" => {
                if self
                    .migration
                    .as_ref()
                    .is_some_and(|p| p.matches(strv(m, "token")))
                {
                    self.migration = None
                }
                return Ok(Value::Null);
            }
            "previewImport" => {
                self.migration = None;
                let csv = FileDialog::new()
                    .add_filter(self.prefs.language.tr("Contraseñas CSV"), &["csv"])
                    .pick_file()
                    .ok_or("Operación cancelada.")?;
                deadline.check()?;
                let b = Zeroizing::new(read(&csv)?);
                let plan = migration::Plan::preview(v, &b, self.prefs.language)?;
                deadline.check()?;
                let summary = plan.summary();
                self.migration = Some(plan);
                return Ok(summary);
            }
            "applyImport" => {
                let plan = self.migration.take().ok_or(MISSING)?;
                let (data, report) = plan.apply(v, strv(m, "token"), &m["decisions"])?;
                deadline.check()?;
                if report["added"] != 0 || report["updated"] != 0 {
                    v.commit(p, data)?
                }
                let mut status = self.status();
                status["report"] = report;
                return Ok(status);
            }
            "generate" => {
                return Ok(json!(generate(
                    m["len"].as_u64().unwrap_or(0) as usize,
                    m["digits"] == true,
                    m["symbols"] == true,
                    m["upper"] == true
                )?));
            }
            "edit" => return Ok(v.item(id)?.edit_fields()),
            "secret" | "copy" => {
                let x = v.item(id)?;
                let s = Zeroizing::new(match strv(m, "field") {
                    "user" => x.user.clone(),
                    "password" => x.password.clone(),
                    "notes" => x.notes.clone(),
                    "code" => code(&x.otp, now())?,
                    "history" => x
                        .history
                        .get(m["index"].as_u64().unwrap_or(100) as usize)
                        .ok_or(MISSING)?
                        .clone(),
                    _ => return Err(MISSING),
                });
                if op == "copy" {
                    self.clip.copy(&s)?;
                    return Ok(Value::Null);
                }
                return Ok(json!(&*s));
            }
            "copyGenerated" => {
                self.clip.copy(strv(m, "text"))?;
                return Ok(Value::Null);
            }
            "open" => {
                let u = v
                    .item(id)?
                    .urls
                    .lines()
                    .nth(m["index"].as_u64().unwrap_or(0) as usize)
                    .ok_or(MISSING)?;
                origin(u)?;
                win::launch(url::Url::parse(u).map_err(|_| MISSING)?.as_str())?;
                return Ok(Value::Null);
            }
            "folder" => {
                let dir = if m["extension"] == true {
                    nacar::app_dir().join("extension")
                } else {
                    p.parent().unwrap().to_owned()
                };
                win::launch(&dir.to_string_lossy())?;
                return Ok(Value::Null);
            }
            "register" => {
                bridge::register(m["on"] == true)?;
                self.choices = None;
                self.ask = None;
            }
            "manageBrowser" => {
                let a = self
                    .ask
                    .as_ref()
                    .filter(|a| {
                        a.active()
                            && a.token == strv(m, "token")
                            && a.wire.op == browser::Op::Manage
                    })
                    .ok_or("Solicitud caducada.")?;
                if !bridge::enabled() || a.revision.is_some_and(|r| r != v.digest()) {
                    return Err(MISSING);
                }
                let site = &a.wire.site;
                let draft = if id.is_empty() {
                    json!({"urls":site,"title":site.trim_start_matches("https://")})
                } else {
                    let x = v.item(id)?;
                    if !x.matches(site) {
                        return Err("El sitio no coincide.");
                    }
                    let mut fields = x.edit_fields();
                    wipe(&mut fields["password"]);
                    fields["password"] = json!("");
                    fields
                };
                v.verify(p)?;
                deadline.check()?;
                let answer = json!({"origin":site,"opened":true});
                self.ask.take().ok_or(MISSING)?.answer(answer);
                return Ok(draft);
            }
            "fill" => {
                let a = self
                    .ask
                    .as_ref()
                    .filter(|a| a.active() && a.token == strv(m, "token"))
                    .ok_or("Solicitud caducada.")?;
                let x = v.item(id)?;
                if !bridge::enabled()
                    || a.revision.is_some_and(|r| r != v.digest())
                    || !x.matches(&a.wire.site)
                    || !matches!(a.wire.op, browser::Op::Choose | browser::Op::Pick)
                    || a.selected.as_deref().is_some_and(|expected| expected != id)
                {
                    return Err("El sitio no coincide.");
                }
                v.verify(p)?;
                deadline.check()?;
                if !a.active() {
                    return Err(MISSING);
                }
                let mut response = json!({"origin":a.wire.site,"user":x.user});
                if !a.wire.username_only {
                    response["password"] = json!(x.password)
                }
                self.ask.take().ok_or(MISSING)?.answer(response);
                return Ok(Value::Null);
            }
            "backup" => {
                let file = FileDialog::new()
                    .set_file_name(format!("Nacar-{}.nacar", now()))
                    .add_filter(self.prefs.language.tr("Copia cifrada"), &["nacar"])
                    .save_file()
                    .ok_or("Operación cancelada.")?;
                deadline.check()?;
                v.backup(p, &file)?;
                return Ok(Value::Null);
            }
            "rotate" => {
                if v.protection.active() {
                    let mode = if v.protection.strict() {
                        Policy::Strict
                    } else {
                        Policy::Quick
                    };
                    v.reconfigure(p, strv(m, "old"), strv(m, "pass"), mode, &device)?;
                } else {
                    v.change(p, strv(m, "old"), strv(m, "pass"))?;
                }
                self.clear_requests();
                self.hello = None;
            }
            _ => {
                let mut data = v.data.clone();
                let mut folder = None;
                let mut selected = String::new();

                match op {
                    "folderEdit" => {
                        folder = Some(data.folder(
                            strv(m, "old"),
                            strv(m, "name"),
                            m["remove"] == true,
                        )?);
                    }
                    "save" => {
                        selected = data.save(
                            serde_json::from_value(m["item"].clone()).map_err(|_| MISSING)?,
                        )?;
                    }
                    "minutes" => {
                        data.minutes = m["minutes"]
                            .as_u64()
                            .filter(|n| [1, 2, 5, 10, 15, 30].contains(n))
                            .ok_or(MISSING)?;
                    }

                    "trash" | "recover" | "favorite" | "erase" | "forget" => {
                        let x = data.items.iter_mut().find(|x| x.id == id).ok_or(MISSING)?;
                        match op {
                            "trash" => x.deleted = true,
                            "recover" => x.deleted = false,
                            "favorite" => x.favorite = !x.favorite,
                            "forget" => {
                                x.history.zeroize();
                            }
                            "erase" if x.deleted => data.items.retain(|x| x.id != id),
                            _ => return Err(MISSING),
                        }
                    }
                    _ => return Err("Acción desconocida."),
                }
                deadline.check()?;
                v.commit(p, data)?;
                let mut status = self.status();
                status["selected"] = json!(selected);
                status["folder"] = json!(folder);
                return Ok(status);
            }
        }
        Ok(self.status())
    }
}
fn fire(web: &wry::WebView, mut v: Value) {
    let body = Zeroizing::new(format!("window.receive?.({v})"));
    let _ = web.evaluate_script(&body);
    wipe(&mut v);
}
fn main() {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let root = PathBuf::from(local).join("Nacar");
    if std::fs::create_dir_all(&root).is_err() {
        win::alert("No se pudo abrir la carpeta local de Nácar.");
        return;
    }
    let prefs = Preferences::load(&root);
    let Ok(guard) = std::fs::File::create(root.join("sesion.lock")) else {
        win::alert(prefs.language.tr("No se pudo iniciar Nácar."));
        return;
    };
    if guard.try_lock().is_err() {
        win::alert(
            prefs
                .language
                .tr("Nácar ya está abierto. Usa Alt + Tab para volver a la ventana."),
        );
        return;
    }
    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let icon = Icon::from_rgba(include_bytes!("../ui/icon.rgba").to_vec(), 256, 256).ok();
    let window = WindowBuilder::new()
        .with_theme(prefs.theme.native())
        .with_title("Nácar")
        .with_window_icon(icon)
        .with_inner_size(LogicalSize::new(1090., 690.))
        .with_min_inner_size(LogicalSize::new(840., 535.))
        .build(&events)
        .unwrap();
    let hwnd = window.hwnd() as _;
    if !win::monitor(hwnd) {
        win::alert(prefs.language.tr("No se pudo iniciar Nácar."));
        return;
    }
    let mut desktop = desktop::Desktop::default();
    desktop.shortcut = win::hotkey(hwnd);
    let mut app = App {
        prefs,
        path: root.join("boveda.nacar"),
        vault: None,
        hello: None,
        clip: win::Clip { hwnd, last: None },
        last: Instant::now(),
        utc: now(),
        ask: None,
        choices: None,
        migration: None,
        incoming: None,
        sync_pending: false,
        login: None,
        proof: None,
    };
    let server = passkey::listen(events.create_proxy());
    let proxy = events.create_proxy();
    use sha2::Digest;
    let script = format!(
        "\"use strict\";\nconst english = {};\n{}",
        preferences::ENGLISH,
        include_str!("../ui/app.js")
    )
    .replace("\r\n", "\n");
    let hash = data_encoding::BASE64.encode(&sha2::Sha256::digest(script.as_bytes()));
    let html = prefs
        .render(include_str!("../ui/index.html"))
        .replace("@CSS@", include_str!("../ui/style.css"))
        .replace("@HASH@", &hash)
        .replace("@JS@", &script)
        .replace("@LOGO@", include_str!("../ui/logo.svg"));
    let mut context = wry::WebContext::new(Some(root.join("Vista")));
    let first = std::cell::Cell::new(true);
    let web = WebViewBuilder::new_with_web_context(&mut context)
        .with_html(html)
        .with_incognito(true)
        .with_devtools(false)
        .with_browser_accelerator_keys(false)
        .with_background_color(if prefs.theme.effective() == "light" {
            (246, 247, 249, 255)
        } else {
            (26, 26, 29, 255)
        })
        .with_navigation_handler(move |url| {
            first.replace(false) && (url.starts_with("data:text/html") || url == "about:blank")
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(Msg::Ui(Zeroizing::new(req.into_body())));
        })
        .build(&window);
    let Ok(web) = web else {
        win::alert(prefs.language.tr(
            "No se pudo abrir WebView2. Comprueba que Microsoft Edge WebView2 Runtime esté instalado."),
        );
        return;
    };
    bridge::listen(events.create_proxy());
    let auth_proxy = events.create_proxy();
    let timer = events.create_proxy();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(160));
            if timer.send_event(Msg::Tick).is_err() {
                break;
            }
        }
    });
    events.run(move |event, _, flow| {
        let _keep_alive = (&context, &guard, &server);
        *flow = ControlFlow::Wait;
        if app.expired() {
            app.lock();
            fire(&web, json!({"event": "lock", "state": app.status()}));
        }
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.lock();
                *flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::ThemeChanged(theme),
                ..
            } if app.prefs.theme == Mode::System => {
                let name = if theme == tao::window::Theme::Dark {
                    "dark"
                } else {
                    "light"
                };
                fire(&web, json!({"event":"theme","theme": name}));
            }
            Event::UserEvent(Msg::Passkey(r)) => {
                if !app.path.exists() || !r.active() || app.incoming.is_some() || app.ask.is_some()
                {
                    return;
                }
                window.set_minimized(false);
                window.set_focus();
                let _ = web.focus();
                let view = r.summary(app.vault.as_ref());
                app.incoming = Some(r);
                fire(&web, json!({"event":"passkey","request":view}));
            }
            Event::UserEvent(Msg::Tick) => {
                if app.choices.as_ref().is_some_and(browser::Choices::expired) {
                    app.choices = None;
                }
                if app.incoming.as_ref().is_some_and(|r| !r.active()) {
                    app.incoming = None;
                    fire(&web, json!({"event":"passkeyExpired"}));
                }
                if app.proof.as_ref().is_some_and(|p| p.user().is_none()) {
                    app.proof = None;
                    fire(&web, json!({"event":"proofExpired"}));
                }
                app.clip.clear(app.vault.is_none());
                if win::QUICK.swap(false, Ordering::SeqCst) {
                    let quick = !desktop.compact() || window.is_minimized();
                    desktop.mode(&window, &web, quick);
                }
                if app.ask.as_ref().is_some_and(|x| !x.active()) {
                    app.ask = None;
                    fire(&web, json!({"event":"expired"}));
                }
            }
            Event::UserEvent(Msg::Google(rid, result)) => {
                if app.login.as_ref().is_some_and(|l| l.rid == rid) {
                    app.login = None;
                    let response = match result {
                        Ok(user) => {
                            let reply = json!({"ok":true,"rid":rid,"result":{"email":user.email}});
                            app.proof = Some(google::Proof {
                                user,
                                created: Instant::now(),
                            });
                            window.set_minimized(false);
                            window.set_focus();
                            let _ = web.focus();
                            reply
                        }
                        Err(e) => json!({"error":e,"rid":rid}),
                    };
                    fire(&web, response);
                }
            }
            Event::UserEvent(Msg::Ui(raw)) => {
                let Ok(mut m) = serde_json::from_str::<Value>(&raw) else {
                    return;
                };
                if strv(&m, "op") == "google" && cfg!(feature = "google") {
                    let rid = m["rid"].as_u64().unwrap_or_default();
                    let handle = google::Cancel::default();
                    app.proof = None;
                    app.login = Some(google::Login {
                        handle: handle.clone(),
                        rid,
                    });
                    let proxy = auth_proxy.clone();
                    let appearance = app.prefs;
                    std::thread::spawn(move || {
                        let result = google::run(handle, appearance);
                        let _ = proxy.send_event(Msg::Google(rid, result));
                    });
                    wipe(&mut m);
                    return;
                }
                if strv(&m, "op") == "cancelGoogle"
                    && let Some(l) = app.login.take()
                {
                    fire(&web, json!({"error":"Acceso cancelado.","rid":l.rid}));
                }
                let result = match strv(&m, "op") {
                    "preferences" => Preferences::save(&root, &m["preferences"]).map(|next| {
                        app.prefs = next;
                        window.set_theme(next.theme.native());
                        json!({"effective":next.theme.effective()})
                    }),
                    "layout" => {
                        desktop.mode(&window, &web, !desktop.compact());
                        Ok(Value::Null)
                    }
                    "drag" => {
                        let _ = window.drag_window();
                        Ok(Value::Null)
                    }
                    "min" => {
                        window.set_minimized(true);
                        Ok(Value::Null)
                    }
                    "popup" if app.vault.is_some() => Ok(json!(win::popup(
                        hwnd,
                        strv(&m, "group"),
                        app.prefs.language
                    ))),
                    "status" => {
                        let mut status = app.status();
                        status["shortcut"] = json!(desktop.shortcut);
                        Ok(status)
                    }
                    _ => app.command(&m),
                };
                let mut response = match result {
                    Ok(r) => json!({"ok":true,"result":r}),
                    Err(err) => json!({"error":err}),
                };
                response["rid"] = m["rid"].clone();
                wipe(&mut m);
                // A file picker can block the event loop past the idle deadline.
                if app.expired() {
                    app.lock();
                    wipe(&mut response);
                    fire(&web, json!({"event":"lock","state":app.status()}));
                } else {
                    passkey::UNLOCKED.store(app.vault.is_some(), Ordering::Release);
                    fire(&web, response);
                }
            }
            Event::UserEvent(Msg::Ask(req)) => app.browser_request(req, &window, &web),
            _ => {}
        }
    });
}

#[cfg(test)]
mod confirmation_tests {
    use super::*;
    #[test]
    fn supplemental_hello_covers_password_comparisons_and_access() {
        for op in [
            "previewImport",
            "applyImport",
            "fill",
            "edit",
            "manageBrowser",
            "backup",
        ] {
            assert!(needs_confirmation(op, &Value::Null));
        }
        assert!(needs_confirmation(
            "save",
            &json!({"item":{"kind":"login"}})
        ));
        for op in ["copy", "secret"] {
            for field in ["password", "history", "notes", "unknown"] {
                assert!(needs_confirmation(op, &json!({"field":field})));
            }
            for field in ["user", "code"] {
                assert!(!needs_confirmation(op, &json!({"field":field})));
            }
        }
        assert!(!needs_confirmation("cancelImport", &Value::Null));
    }
}
