use crate::fire;
use serde_json::json;
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    window::Window,
};
use wry::WebView;
#[derive(Default)]
pub struct Desktop {
    saved: Option<(PhysicalSize<u32>, PhysicalPosition<i32>, bool)>,
    pub shortcut: bool,
}
impl Desktop {
    pub fn compact(&self) -> bool {
        self.saved.is_some()
    }
    pub fn mode(&mut self, w: &Window, web: &WebView, quick: bool) {
        w.set_minimized(false);
        if quick && !self.compact() {
            let max = w.is_maximized();
            if max {
                w.set_maximized(false);
            }
            self.saved = Some((w.inner_size(), w.outer_position().unwrap_or_default(), max));
            let scale = w.scale_factor();
            w.set_min_inner_size(Some(LogicalSize::new(560., 360.)));
            w.set_resizable(false);
            w.set_decorations(false);
            w.set_inner_size(LogicalSize::new(680., 440.));
            if let Some(m) = w.current_monitor() {
                let pos = m.position();
                let s = m.size();
                w.set_outer_position(PhysicalPosition::new(
                    pos.x + (s.width as i32 - (680. * scale) as i32) / 2,
                    pos.y + (s.height as i32 - (440. * scale) as i32) / 3,
                ));
            }
            w.set_always_on_top(true);
        } else if !quick && let Some((size, pos, max)) = self.saved.take() {
            w.set_always_on_top(false);
            w.set_decorations(true);
            w.set_resizable(true);
            w.set_min_inner_size(Some(LogicalSize::new(840., 535.)));
            w.set_inner_size(size);
            w.set_outer_position(pos);
            w.set_maximized(max);
        }
        w.set_focus();
        let _ = web.focus();
        fire(
            web,
            json!({"event":"layout","compact":quick,"shortcut":self.shortcut}),
        );
    }
}
