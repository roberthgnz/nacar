use crate::vault::Res;
use std::{
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{DataExchange::*, Memory::*, RemoteDesktop::*},
    UI::{Shell::*, WindowsAndMessaging::*},
};
use zeroize::Zeroizing;
pub static QUICK: AtomicBool = AtomicBool::new(false);
pub static LOCK: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn hook(
    w: HWND,
    msg: u32,
    param: usize,
    l: isize,
    _id: usize,
    _data: usize,
) -> isize {
    if msg == WM_HOTKEY && param == 9173 {
        QUICK.store(true, Ordering::SeqCst);
        return 0;
    }
    if (msg == WM_WTSSESSION_CHANGE && matches!(param, 2 | 4 | 7))
        || (msg == WM_POWERBROADCAST && param == 4)
        || msg == WM_QUERYENDSESSION
    {
        LOCK.store(true, Ordering::SeqCst);
    }
    unsafe { DefSubclassProc(w, msg, param, l) }
}
pub fn monitor(w: HWND) -> bool {
    unsafe {
        SetWindowSubclass(w, Some(hook), 1, 0) != 0 && WTSRegisterSessionNotification(w, 0) != 0
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn launch(s: &str) -> Res<()> {
    if unsafe { ShellExecuteW(null_mut(), null(), wide(s).as_ptr(), null(), null(), 1) } as usize
        <= 32
    {
        Err("No se pudo abrir.")
    } else {
        Ok(())
    }
}
pub fn alert(s: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(s).as_ptr(),
            wide("Nácar").as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
fn put(fmt: u32, b: &[u16]) -> bool {
    unsafe {
        let h = GlobalAlloc(GMEM_MOVEABLE, std::mem::size_of_val(b));
        if h.is_null() {
            return false;
        }
        let dest = GlobalLock(h) as *mut u16;
        if !dest.is_null() {
            dest.copy_from_nonoverlapping(b.as_ptr(), b.len());
            GlobalUnlock(h);
            if !SetClipboardData(fmt, h).is_null() {
                return true;
            }
        }
        GlobalFree(h);
        false
    }
}
pub struct Clip {
    pub hwnd: HWND,
    pub last: Option<(u32, Instant)>,
}
impl Clip {
    pub fn copy(&mut self, s: &str) -> Res<()> {
        let err = "Portapapeles ocupado. Vuelve a intentarlo.";
        let data = Zeroizing::new(wide(s));
        unsafe {
            let private = RegisterClipboardFormatW(
                wide("ExcludeClipboardContentFromMonitorProcessing").as_ptr(),
            );
            if private == 0 || OpenClipboard(self.hwnd) == 0 {
                return Err(err);
            }
            let ok = EmptyClipboard() != 0 && put(private, &[0, 0]) && put(13, &data);
            if ok {
                self.last = Some((GetClipboardSequenceNumber(), Instant::now()));
            }
            CloseClipboard();
            ok.then_some(()).ok_or(err)
        }
    }
    pub fn clear(&mut self, force: bool) {
        if let Some((seq, start)) = self.last
            && (force || start.elapsed().as_secs() >= 25)
        {
            unsafe {
                if OpenClipboard(self.hwnd) != 0 {
                    if seq != GetClipboardSequenceNumber() || EmptyClipboard() != 0 {
                        self.last = None;
                    }
                    CloseClipboard();
                }
            }
        }
    }
}

pub fn hotkey(w: HWND) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    unsafe { RegisterHotKey(w, 9173, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x4B) != 0 }
}
/// Native menu anchored to the cursor. Only symbolic commands cross the UI boundary.
pub fn popup(w: HWND, group: &str, language: crate::preferences::Language) -> &'static str {
    let actions: &[(&str, &str)] = match group {
        "folders" => &[
            ("Nueva subcarpeta…", "subfolder"),
            ("Renombrar o mover…", "renameFolder"),
            ("Eliminar carpeta vacía", "removeFolder"),
        ],
        "file" => &[
            ("Nueva carpeta…", "newFolder"),
            ("Nuevo elemento\tCtrl+N", "new"),
            ("Importar CSV…", "import"),
            ("Guardar copia cifrada…", "backup"),
            ("", ""),
            ("Ajustes\tCtrl+,", "settings"),
            ("Bloquear\tCtrl+L", "lock"),
        ],
        "view" => &[
            ("Buscar\tCtrl+F", "search"),
            ("Acciones\tCtrl+K", "palette"),
            ("Acceso rápido\tCtrl+Alt+K", "mini"),
            ("", ""),
            ("Mostrar u ocultar categorías\tCtrl+B", "rail"),
            ("Mostrar u ocultar detalles\tCtrl+D", "toggleDetail"),
        ],
        "tools" => &[
            ("Generador\tCtrl+G", "generator"),
            ("Autocompletar en navegador…", "browser"),
            ("Seguridad", "health"),
            ("Carpeta de datos", "folder"),
        ],
        "item" => &[
            ("Copiar clave o contenido\tIntro", "quick"),
            ("Copiar usuario\tCtrl+Intro", "username"),
            ("Editar\tCtrl+E", "edit"),
            ("Cambiar favorito", "favorite"),
            ("", ""),
            ("Mover a la papelera", "trash"),
        ],
        "deleted" => &[("Restaurar", "recover"), ("Eliminar…", "erase")],
        _ => return "",
    };
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return "";
        }
        for (i, (label, _)) in actions.iter().enumerate() {
            AppendMenuW(
                menu,
                if label.is_empty() {
                    MF_SEPARATOR
                } else {
                    MF_STRING
                },
                i + 1,
                wide(language.tr(label)).as_ptr(),
            );
        }
        let mut pt: POINT = std::mem::zeroed();
        GetCursorPos(&mut pt);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            w,
            null(),
        );
        DestroyMenu(menu);
        actions
            .get((id as usize).wrapping_sub(1))
            .map(|x| x.1)
            .unwrap_or("")
    }
}

/// Dedicated visible owner for opt-in interactive hardware tests. The production
/// code always uses the real desktop window, never a foreign or null handle.
#[cfg(test)]
pub struct TestWindow(pub HWND);
#[cfg(test)]
impl TestWindow {
    pub fn new() -> Self {
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                windows_sys::core::w!("STATIC"),
                windows_sys::core::w!(
                    "Nácar · PRUEBA LOCAL · No escribas contraseñas en esta ventana"
                ),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                620,
                130,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            );
            assert!(!hwnd.is_null());
            SetForegroundWindow(hwnd);
            Self(hwnd)
        }
    }
}
#[cfg(test)]
impl Drop for TestWindow {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
