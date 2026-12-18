use crate::{Msg, vault::*};
use nacar::*;
use serde_json::{Value, json};
use std::{io, os::windows::io::AsRawHandle, time::Duration};
use tao::event_loop::EventLoopProxy;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::windows::named_pipe::{NamedPipeServer, ServerOptions},
    sync::oneshot,
    time::timeout,
};
use windows_sys::Win32::System::Pipes::GetNamedPipeClientProcessId;
use winreg::{RegKey, enums::HKEY_CURRENT_USER};
use zeroize::Zeroizing;

pub struct Request {
    pub origin: String,
    pub token: String,
    pub tx: oneshot::Sender<Zeroizing<Vec<u8>>>,
    pub start: std::time::Instant,
}
impl Request {
    pub fn active(&self) -> bool {
        !self.tx.is_closed() && self.start.elapsed().as_secs() < 50
    }
    pub fn answer(self, reply: Value) {
        if let Ok(b) = serde_json::to_vec(&reply) {
            let _ = self.tx.send(Zeroizing::new(b));
        }
    }
}
pub fn listen(proxy: EventLoopProxy<Msg>) {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let _ = rt.block_on(async {
            let mut svc = ServerOptions::new()
                .first_pipe_instance(true)
                .reject_remote_clients(true)
                .create(pipe())?;
            loop {
                svc.connect().await?;
                let next = ServerOptions::new()
                    .reject_remote_clients(true)
                    .create(pipe())?;
                let peer = std::mem::replace(&mut svc, next);
                let proxy = proxy.clone();
                tokio::spawn(async move {
                    let _ = timeout(Duration::from_secs(60), handle(peer, proxy)).await;
                });
            }
            #[allow(unreachable_code)]
            Ok::<(), io::Error>(())
        });
    });
}
async fn handle(mut s: NamedPipeServer, proxy: EventLoopProxy<Msg>) -> io::Result<()> {
    let mut pid = 0;
    if unsafe { GetNamedPipeClientProcessId(s.as_raw_handle(), &mut pid) } == 0
        || !peer(pid, "puente.exe")
    {
        return Ok(());
    }
    let n = s.read_u32_le().await?;
    if n > 4096 {
        return Ok(());
    }
    let mut bytes = vec![0; n as usize];
    s.read_exact(&mut bytes).await?;
    let v: Value = serde_json::from_slice(&bytes)?;
    let site = v["origin"].as_str().unwrap_or("");
    if origin(site).as_deref() != Ok(site) {
        return Ok(());
    }
    let (tx, rx) = oneshot::channel();
    let ask = Request {
        origin: site.into(),
        token: uid().map_err(io::Error::other)?,
        tx,
        start: std::time::Instant::now(),
    };
    if proxy.send_event(Msg::Ask(ask)).is_err() {
        return Ok(());
    }
    let mut signal = [0u8];
    let response = async {
        rx.await
            .unwrap_or_else(|_| Zeroizing::new(br#"{"error":"Cancelado"}"#.to_vec()))
    };
    let mut response = std::pin::pin!(response);
    let reply = std::future::poll_fn(|cx| {
        use std::task::Poll;
        if let Poll::Ready(b) = response.as_mut().poll(cx) {
            return Poll::Ready(Some(b));
        }
        let mut buf = tokio::io::ReadBuf::new(&mut signal);
        if tokio::io::AsyncRead::poll_read(std::pin::Pin::new(&mut s), cx, &mut buf).is_ready() {
            return Poll::Ready(None);
        }
        Poll::Pending
    })
    .await;
    if let Some(b) = reply {
        s.write_u32_le(b.len() as u32).await?;
        s.write_all(&b).await?;
        s.flush().await?;
    }
    Ok(())
}

fn keys() -> [String; 4] {
    [
        r"Google\Chrome",
        r"Microsoft\Edge",
        r"BraveSoftware\Brave-Browser",
        "Chromium",
    ]
    .map(|x| format!(r"Software\{x}\NativeMessagingHosts\{HOST}"))
}
fn packaged() -> bool {
    use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
    let mut size = 0;
    unsafe { GetCurrentPackageFullName(&mut size, std::ptr::null_mut()) == 122 && size > 0 }
}
fn host_file() -> std::path::PathBuf {
    if packaged() {
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
            .join("Nacar")
            .join("nacar.host.json")
    } else {
        app_dir().join("nacar.host.json")
    }
}
pub fn enabled() -> bool {
    let manifest = host_file();
    // Updates move packaged executables. Require an explicit reconnect when the
    // old host path is stale instead of reporting a broken connection as active.
    if !manifest.is_file() {
        return false;
    }
    if packaged() {
        use std::{fs::File, io::Read};
        let mut bytes = Vec::new();
        if File::open(&manifest)
            .and_then(|f| f.take(16385).read_to_end(&mut bytes))
            .is_err()
            || !current_host(&bytes, &app_dir())
        {
            return false;
        }
    }
    keys().iter().all(|k| {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(k)
            .and_then(|key| key.get_value::<String, _>(""))
            .is_ok_and(|p| std::path::Path::new(&p) == manifest)
    })
}
pub fn register(on: bool) -> Res<()> {
    let dir = app_dir();
    let manifest = host_file();
    let hk = RegKey::predef(HKEY_CURRENT_USER);
    let err = "No se pudo configurar la integración en Windows. Comprueba los permisos.";
    if !on {
        for k in keys() {
            if let Ok(key) = hk.open_subkey(&k)
                && key
                    .get_value::<String, _>("")
                    .is_ok_and(|p| std::path::Path::new(&p) == manifest)
            {
                hk.delete_subkey(&k).map_err(|_| err)?;
            }
        }
        return Ok(());
    }
    let host = dir.join("puente.exe");
    if !host.is_file() || !dir.join("extension/manifest.json").is_file() {
        return Err("Mantén la carpeta extension y puente.exe junto a Nacar.exe.");
    }
    let body = json!({"name":HOST,"description":"Nacar para Windows","path":host,"type":"stdio","allowed_origins":[ORIGIN]});
    std::fs::write(&manifest, body.to_string()).map_err(|_| err)?;
    for k in keys() {
        let (key, _) = hk.create_subkey(k).map_err(|_| err)?;
        key.set_value("", &manifest.to_string_lossy().to_string())
            .map_err(|_| err)?;
    }
    Ok(())
}

fn current_host(bytes: &[u8], dir: &std::path::Path) -> bool {
    bytes.len() <= 16384
        && serde_json::from_slice::<Value>(bytes).is_ok_and(|body| {
            body["path"].as_str().map(std::path::Path::new)
                == Some(dir.join("puente.exe").as_path())
                && body["name"] == HOST
                && body["type"] == "stdio"
                && body["allowed_origins"] == json!([ORIGIN])
        })
}

#[test]
fn packaged_connector_must_target_current_installation() {
    let dir = std::path::Path::new("new");
    let mut body = json!({"name": HOST, "path":dir.join("puente.exe"),"type":"stdio","allowed_origins":[ORIGIN]});
    let data = body.to_string();
    assert!(current_host(data.as_bytes(), dir));
    assert!(!current_host(data.as_bytes(), std::path::Path::new("old")));
    body["allowed_origins"] = json!(["*"]);
    assert!(!current_host(body.to_string().as_bytes(), dir));
    assert!(!current_host(&[b' '; 16385], dir));
}
