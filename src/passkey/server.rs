//! Packaged out-of-process COM server. Only a signed Windows transaction can
//! reach the application. A COM thread waits for one explicit, time-bound reply.
#![allow(non_snake_case)]
use super::*;
use crate::Msg;
use std::{
    ffi::c_void,
    ptr::null_mut,
    sync::{Mutex, mpsc::sync_channel},
};
use tao::event_loop::EventLoopProxy;
use windows::Win32::System::Com::*;
use windows_core::{BOOL, HRESULT, IUnknown, IUnknown_Vtbl, Interface, implement, interface};
use windows_sys::Win32::System::Com::CoTaskMemAlloc;

pub static READY: AtomicBool = AtomicBool::new(false);
pub static UNLOCKED: AtomicBool = AtomicBool::new(false);
static ACTIVE: Mutex<Option<(GUID, Arc<AtomicBool>)>> = Mutex::new(None);
const DENIED: HRESULT = HRESULT(0x80090036u32 as i32);
#[repr(C)]
struct Input {
    hwnd: usize,
    tx: GUID,
    sig_len: u32,
    sig: *const u8,
    kind: u32,
    len: u32,
    bytes: *const u8,
}
#[repr(C)]
struct Output {
    len: u32,
    bytes: *mut u8,
}
#[repr(C)]
struct Cancel {
    tx: GUID,
    sig_len: u32,
    sig: *const u8,
}
#[interface("d26bcf6f-b54c-43ff-9f06-d5bf148625f7")]
unsafe trait IPluginAuthenticator: IUnknown {
    fn MakeCredential(&self, request: *const Input, answer: *mut Output) -> HRESULT;
    fn GetAssertion(&self, request: *const Input, answer: *mut Output) -> HRESULT;
    fn CancelOperation(&self, request: *const Cancel) -> HRESULT;
    fn GetLockStatus(&self, state: *mut i32) -> HRESULT;
}
#[implement(IPluginAuthenticator)]
struct Plugin(EventLoopProxy<Msg>);
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        if let Ok(mut active) = ACTIVE.lock()
            && let Some((_, flag)) = active.take()
        {
            flag.store(true, Ordering::Release)
        }
    }
}
impl Plugin_Impl {
    fn handle(&self, make: bool, input: *const Input, out: *mut Output) -> Res<()> {
        // COM marshalling supplies the arrays and their lengths for the duration of this call.
        let out = unsafe { out.as_mut() }.ok_or(ERROR)?;
        *out = Output {
            len: 0,
            bytes: null_mut(),
        };
        let r = unsafe { input.as_ref() }.ok_or(ERROR)?;
        if r.kind != 1
            || r.tx == GUID::zeroed()
            || r.bytes.is_null()
            || r.sig.is_null()
            || !(1..=65536).contains(&r.len)
            || !(1..=4096).contains(&r.sig_len)
        {
            return Err(ERROR);
        }
        let encoded = unsafe { std::slice::from_raw_parts(r.bytes, r.len as usize) }.to_vec();
        let sig = unsafe { std::slice::from_raw_parts(r.sig, r.sig_len as usize) };
        native::verify_request(&encoded, sig)?;
        let op = native::decode(make, &encoded)?;
        let cancelled = Arc::new(AtomicBool::new(false));
        {
            let mut active = ACTIVE.lock().map_err(|_| ERROR)?;
            if active.is_some() {
                return Err(ERROR);
            }
            *active = Some((r.tx, cancelled.clone()));
        }
        let _guard = Guard;
        let (reply, rx) = sync_channel(1);
        let req = Request {
            op,
            encoded,
            tx: r.tx,
            token: crate::vault::uid()?,
            start: Instant::now(),
            cancelled: cancelled.clone(),
            reply,
        };
        self.0
            .send_event(Msg::Passkey(Box::new(req)))
            .map_err(|_| ERROR)?;
        let data = rx
            .recv_timeout(Duration::from_secs(110))
            .map_err(|_| ERROR)?;
        if cancelled.load(Ordering::Acquire) || data.is_empty() || data.len() > 65536 {
            return Err(ERROR);
        }
        // COM owns this copy after we return success.
        unsafe {
            let p = CoTaskMemAlloc(data.len()).cast::<u8>();
            if p.is_null() {
                return Err(ERROR);
            }
            p.copy_from_nonoverlapping(data.as_ptr(), data.len());
            *out = Output {
                len: data.len() as _,
                bytes: p,
            };
        }
        Ok(())
    }
}
impl IPluginAuthenticator_Impl for Plugin_Impl {
    unsafe fn MakeCredential(&self, r: *const Input, o: *mut Output) -> HRESULT {
        self.handle(true, r, o).map_or(DENIED, |_| HRESULT(0))
    }
    unsafe fn GetAssertion(&self, r: *const Input, o: *mut Output) -> HRESULT {
        self.handle(false, r, o).map_or(DENIED, |_| HRESULT(0))
    }
    unsafe fn CancelOperation(&self, request: *const Cancel) -> HRESULT {
        if let Some(req) = unsafe { request.as_ref() }
            && let Ok(active) = ACTIVE.lock()
            && let Some((id, flag)) = active.as_ref()
            && req.tx == *id
        {
            flag.store(true, Ordering::Release);
            return HRESULT(0);
        }
        DENIED
    }
    unsafe fn GetLockStatus(&self, state: *mut i32) -> HRESULT {
        if state.is_null() {
            return DENIED;
        }
        unsafe { *state = i32::from(UNLOCKED.load(Ordering::Acquire)) };
        HRESULT(0)
    }
}
#[implement(IClassFactory)]
struct Factory(EventLoopProxy<Msg>);
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: windows_core::Ref<IUnknown>,
        iid: *const GUID,
        out: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        if !outer.is_null() || iid.is_null() || out.is_null() {
            return Err(DENIED.into());
        }
        let object: IPluginAuthenticator = Plugin(self.0.clone()).into();
        unsafe { object.query(iid, out).ok() }
    }
    fn LockServer(&self, _lock: BOOL) -> windows_core::Result<()> {
        Ok(())
    }
}
pub struct Server(Option<std::sync::mpsc::Sender<()>>);
impl Drop for Server {
    fn drop(&mut self) {
        self.0.take();
    }
}
pub fn listen(proxy: EventLoopProxy<Msg>) -> Server {
    if !native::packaged() {
        return Server(None);
    }
    let (end, done) = std::sync::mpsc::channel();
    let (signal, ready) = sync_channel(1);
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        let factory: IClassFactory = Factory(proxy).into();
        if let Ok(cookie) =
            CoRegisterClassObject(&CLSID, &factory, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE)
        {
            READY.store(true, Ordering::Release);
            let _ = signal.send(());
            let _ = done.recv();
            READY.store(false, Ordering::Release);
            let _ = CoRevokeClassObject(cookie);
        }
        drop(factory);
        CoUninitialize();
    });
    let _ = ready.recv_timeout(Duration::from_secs(3));
    Server(Some(end))
}
