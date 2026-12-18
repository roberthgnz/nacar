//! Optional Google sign-in in the system browser.
use super::{Cancel, Identity};
use crate::preferences::Preferences;
use crate::vault::{Res, now, uid};
use data_encoding::BASE64URL_NOPAD;
use serde_json::Value;
use std::{
    io::Read,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};
use tiny_http::{Header, Method, Request, Response, Server};
use zeroize::Zeroizing;
const CONFIG: &str = include_str!(concat!(env!("OUT_DIR"), "/firebase.json"));
const PROJECT: &str = env!("NACAR_FIREBASE_PROJECT");
const INVALID: &str = "No se pudo verificar la identidad de Google. Vuelve a intentarlo.";
const OFFLINE: &str = "No se pudo contactar con Firebase. Comprueba tu conexión.";
const TIMEOUT: &str = "El acceso de Google ha caducado. Inícialo de nuevo.";

// The Firebase Auth backend validates the original signed token. Only then
// inspect the claims, cross-check them against the returned account and
// require a recent Google sign-in to this specific project.
fn identity(token: &str, account: &Value, at: u64) -> Res<Identity> {
    let mut parts = token.split('.');
    let decode = |s: Option<&str>| -> Res<Value> {
        let bytes = BASE64URL_NOPAD
            .decode(s.ok_or(INVALID)?.as_bytes())
            .map_err(|_| INVALID)?;
        serde_json::from_slice(&bytes).map_err(|_| INVALID)
    };
    let head = decode(parts.next())?;
    let claims = decode(parts.next())?;
    let id = account["localId"].as_str().ok_or(INVALID)?;
    let email = account["email"].as_str().ok_or(INVALID)?;
    let issued = claims["iat"].as_u64().ok_or(INVALID)?;
    let authenticated = claims["auth_time"].as_u64().ok_or(INVALID)?;
    let expiration = claims["exp"].as_u64().ok_or(INVALID)?;
    let google = account["providerUserInfo"]
        .as_array()
        .is_some_and(|ids| ids.iter().any(|a| a["providerId"] == "google.com"));
    if parts.next().is_none_or(str::is_empty)
        || parts.next().is_some()
        || head["alg"] != "RS256"
        || head["kid"].as_str().is_none_or(str::is_empty)
        || claims["aud"] != PROJECT
        || claims["iss"] != format!("https://securetoken.google.com/{PROJECT}")
        || claims["firebase"]["sign_in_provider"] != "google.com"
        || !google
        || claims["email_verified"] != true
        || account["emailVerified"] != true
        || account["disabled"] == true
        || id.is_empty()
        || id.len() > 128
        || email.is_empty()
        || claims["sub"] != id
        || claims["email"] != email
        || issued > at + 30
        || authenticated > at + 30
        || expiration <= at
        || at.saturating_sub(authenticated) > 300
        || account["validSince"]
            .as_str()
            .and_then(|v| v.parse::<u64>().ok())
            .is_some_and(|t| authenticated < t)
    {
        return Err(INVALID);
    }
    Ok(Identity {
        uid: id.to_owned(),
        project: Some(PROJECT.into()),
        email: email.to_owned(),
    })
}
fn verify(body: &str) -> Res<Identity> {
    let config: Value = serde_json::from_str(CONFIG).map_err(|_| INVALID)?;
    let key = config["apiKey"].as_str().ok_or(INVALID)?;
    let mut payload: Value = serde_json::from_str(body).map_err(|_| INVALID)?;
    let token = Zeroizing::new(payload["idToken"].as_str().ok_or(INVALID)?.to_string());
    crate::wipe(&mut payload);
    if token.len() > 8192 || token.split('.').count() != 3 {
        return Err(INVALID);
    }
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(17))
        .build()
        .map_err(|_| OFFLINE)?;
    let res = client
        .post("https://identitytoolkit.googleapis.com/v1/accounts:lookup")
        .query(&[("key", key)])
        .json(&serde_json::json!({"idToken":&*token}))
        .send()
        .map_err(|_| OFFLINE)?;
    if !res.status().is_success() {
        return Err(INVALID);
    }
    let user: Value = res.json().map_err(|_| INVALID)?;
    identity(&token, &user["users"][0], now())
}
fn send(req: Request, status: u16, mime: &str, data: &[u8]) {
    let csp = format!(
        "default-src 'none'; script-src 'self' https://apis.google.com https://*.gstatic.com; connect-src 'self' https://*.googleapis.com; style-src 'unsafe-inline'; frame-src https://{PROJECT}.firebaseapp.com; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"
    );
    let mut r = Response::from_data(data).with_status_code(status);
    for (name, value) in [
        ("Content-Type", mime),
        ("Cache-Control", "no-store"),
        ("Referrer-Policy", "no-referrer"),
        ("X-Frame-Options", "DENY"),
        ("X-Content-Type-Options", "nosniff"),
        ("Content-Security-Policy", csp.as_str()),
    ] {
        r.add_header(Header::from_bytes(name, value).unwrap());
    }
    let _ = req.respond(r);
}
fn header<'a>(req: &'a Request, name: &'static str) -> Option<&'a str> {
    let mut values = req.headers().iter().filter(|h| h.field.equiv(name));
    let first = values.next()?.value.as_str();
    values.next().is_none().then_some(first)
}
fn allowed(req: &Request, host: &str, state: &str) -> bool {
    header(req, "Host") == Some(host)
        && header(req, "Origin") == Some(format!("http://{host}").as_str())
        && header(req, "X-Nacar-State") == Some(state)
        && header(req, "Content-Type") == Some("application/json")
        && req.body_length().is_some_and(|n| (1..=10000).contains(&n))
}
pub fn run(cancel: Cancel, prefs: Preferences) -> Res<Identity> {
    serve(cancel, prefs, crate::win::launch)
}
fn serve(
    cancel: Cancel,
    prefs: Preferences,
    launch: impl FnOnce(&str) -> Res<()>,
) -> Res<Identity> {
    let server = Server::http("127.0.0.1:0")
        .map_err(|_| "No se pudo abrir la conexión local para Google.")?;
    let host = server.server_addr().to_string();
    let state = uid()? + &uid()?;
    let html =
        prefs.render(include_str!("../../google-ui/index.html")).replace("@LOGO@", include_str!("../../ui/logo.svg"))
        .replace("@TITLE@",prefs.language.tr("Acceso con Google"))
        .replace("@SIGNIN@",prefs.language.tr("Accede a Nácar"))
        .replace("@INTRO@",prefs.language.tr("Identifícate con la cuenta de Google que quieres usar en la aplicación de Windows."))
        .replace("@CONTINUE@",prefs.language.tr("Continuar con Google"))
        .replace("@WARNING@",prefs.language.tr("Nunca introduzcas aquí tu clave maestra. Úsala solo en la aplicación de escritorio."));
    launch(&format!("http://{host}/#{state}"))?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(180) && !cancel.load(Ordering::SeqCst) {
        let Some(mut req) = server
            .recv_timeout(Duration::from_millis(250))
            .map_err(|_| TIMEOUT)?
        else {
            continue;
        };
        if header(&req, "Host") != Some(host.as_str()) {
            send(req, 403, "text/plain", b"");
            continue;
        }
        match (req.method(), req.url()) {
            (&Method::Get, "/") => send(req, 200, "text/html; charset=utf-8", html.as_bytes()),
            (&Method::Get, "/config") => send(req, 200, "application/json", CONFIG.as_bytes()),
            (&Method::Get, "/auth.js") => send(
                req,
                200,
                "application/javascript",
                include_bytes!("../../google-ui/bundle.js"),
            ),
            (&Method::Post, "/complete") if allowed(&req, &host, &state) => {
                let mut body = Zeroizing::new(String::new());
                req.as_reader()
                    .take(10001)
                    .read_to_string(&mut body)
                    .map_err(|_| INVALID)?;
                let result = verify(&body);
                let valid =
                    !cancel.load(Ordering::SeqCst) && start.elapsed() < Duration::from_secs(180);
                send(
                    req,
                    if result.is_ok() && valid { 200 } else { 403 },
                    "text/plain",
                    b"",
                );
                return if valid { result } else { Err(TIMEOUT) };
            }
            _ => send(req, 403, "text/plain", b""),
        }
    }
    Err(TIMEOUT)
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn verified_claim_policy() {
        let a = json!({"localId":"abc","email":"a@example.com","emailVerified":true,"providerUserInfo":[{"providerId":"google.com"}]});
        let c = json!({"email":"a@example.com","sub":"abc","firebase":{"sign_in_provider":"google.com"},"iat":1000,"auth_time":999,"exp":4600,"aud":PROJECT,"iss":format!("https://securetoken.google.com/{PROJECT}"),"email_verified":true});
        let check = |p: &Value, t| {
            identity(
                &format!(
                    "{}.{}.sig",
                    BASE64URL_NOPAD.encode(br#"{"alg":"RS256","kid":"test"}"#),
                    BASE64URL_NOPAD.encode(p.to_string().as_bytes())
                ),
                &a,
                t,
            )
        };
        assert!(check(&c, 1001).is_ok());
        assert!(check(&c, 1350).is_err());
        for (k, v) in [
            ("sub", json!("other")),
            ("email_verified", json!(false)),
            ("exp", json!(150)),
            ("aud", json!("other")),
            ("firebase", json!({"sign_in_provider":"password"})),
        ] {
            let mut bad = c.clone();
            bad[k] = v;
            assert!(check(&bad, 1002).is_err());
        }
    }
}

#[test]
fn callback_rejects_foreign_origin_and_state() {
    let cancel = Cancel::default();
    let stop = cancel.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let t = std::thread::spawn(move || {
        serve(
            stop,
            Preferences {
                language: crate::preferences::Language::En,
                theme: crate::preferences::Mode::Light,
            },
            |url| {
                tx.send(url.to_owned()).unwrap();
                Ok(())
            },
        )
    });
    let url = rx.recv_timeout(Duration::from_secs(3)).unwrap();
    let (base, state) = url.split_once('#').unwrap();
    let c = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap();
    let html = c.get(base).send().unwrap().text().unwrap();
    assert!(html.contains("lang=\"en\"") && html.contains("data-theme=\"light\""));
    assert!(html.contains("Continue with Google") && !html.contains("@WARNING@"));
    for (origin, key) in [
        ("https://example.com", state),
        (base.trim_end_matches('/'), "bad"),
    ] {
        let r = c
            .post(format!("{base}complete"))
            .header("Origin", origin)
            .header("X-Nacar-State", key)
            .json(&serde_json::json!({"idToken":"rejected"}))
            .send()
            .unwrap();
        assert_eq!(r.status(), 403);
    }
    cancel.store(true, Ordering::SeqCst);
    assert!(t.join().unwrap().is_err());
}
#[test]
#[ignore = "Live provider test in a clean browser. Pass the test runner path via NACAR_TEST_RUNNER."]
fn browser_oauth() {
    let done = Cancel::default();
    let stop = done.clone();
    let mut runner = None;
    let _ = serve(done, Preferences::default(), |url| {
        let test = std::env::var("NACAR_TEST_RUNNER").unwrap();
        let ok = std::process::Command::new("node")
            .arg(test)
            .env("NACAR_LOCAL_PAGE", url)
            .spawn()
            .unwrap();
        runner = Some(std::thread::spawn(move || {
            let mut p = ok;
            let result = p.wait().unwrap();
            stop.store(true, Ordering::SeqCst);
            result.success()
        }));
        Ok(())
    });
    assert!(runner.unwrap().join().unwrap());
}
