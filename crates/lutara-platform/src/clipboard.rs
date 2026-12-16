//! Optional lazy platform text clipboard bridge (Linux X11 & Windows Win32) backed by stock `arboard`.
//! Kept at the platform boundary so UI core and default profiles stay clipboard-free.

/// Lazily initialized platform text clipboard.
///
/// Allocates nothing and spawns no background worker until first [`get_text`] or [`set_text`].
/// Dropping the owner releases the underlying clipboard backend handle.
#[cfg_attr(
    not(any(feature = "desktop-gpu", feature = "desktop-cpu", test)),
    allow(dead_code)
)]
pub(crate) struct LazyClipboard {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    inner: Option<arboard::Clipboard>,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
const CLIPBOARD_BACKEND: &str = if cfg!(target_os = "windows") {
    "win32 clipboard"
} else {
    "x11 clipboard"
};

#[cfg_attr(
    not(any(feature = "desktop-gpu", feature = "desktop-cpu", test)),
    allow(dead_code)
)]
impl LazyClipboard {
    pub(crate) const fn new() -> Self {
        Self {
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            inner: None,
        }
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    fn ensure(&mut self) -> Result<&mut arboard::Clipboard, String> {
        if self.inner.is_none() {
            // Linux arboard without `wayland-data-control` requires X11 DISPLAY; Windows uses Win32.
            let clipboard =
                arboard::Clipboard::new().map_err(|e| format!("{CLIPBOARD_BACKEND}: {e}"))?;
            self.inner = Some(clipboard);
        }
        Ok(self.inner.as_mut().expect("initialized clipboard"))
    }

    pub(crate) fn set_text(&mut self, text: &str) -> Result<(), String> {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            self.ensure()?
                .set_text(text)
                .map_err(|e| format!("{CLIPBOARD_BACKEND} write: {e}"))
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = text;
            Err("native clipboard is currently supported on Linux X11 and Windows only".into())
        }
    }

    pub(crate) fn get_text(&mut self) -> Result<String, String> {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            self.ensure()?
                .get_text()
                .map_err(|e| format!("{CLIPBOARD_BACKEND} read: {e}"))
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            Err("native clipboard is currently supported on Linux X11 and Windows only".into())
        }
    }

    #[cfg(test)]
    pub(crate) fn is_initialized(&self) -> bool {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            self.inner.is_some()
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread_count() -> Option<usize> {
        #[cfg(target_os = "linux")]
        {
            let status = std::fs::read_to_string("/proc/self/status").ok()?;
            status.lines().find_map(|line| {
                line.strip_prefix("Threads:")
                    .and_then(|v| v.trim().parse().ok())
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            None
        }
    }

    #[test]
    fn lazy_clipboard_spawns_no_worker_before_first_use() {
        let before = thread_count();
        let cb = LazyClipboard::new();
        assert!(!cb.is_initialized());
        let after = thread_count();
        assert_eq!(before, after);
        drop(cb);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn unsupported_or_missing_display_fails_cleanly() {
        if std::env::var_os("DISPLAY").is_some() {
            // Only assert missing-DISPLAY error when DISPLAY is actually unset.
            return;
        }
        let mut cb = LazyClipboard::new();
        assert!(cb.get_text().is_err());
        assert!(cb.set_text("hello").is_err());
        assert!(!cb.is_initialized());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn win32_clipboard_backend_initializes_lazily_without_writing() {
        let mut cb = LazyClipboard::new();
        assert!(!cb.is_initialized());
        cb.ensure().expect("initialize win32 clipboard shim");
        assert!(cb.is_initialized());
        drop(cb);
    }

    #[test]
    #[ignore = "explicit live X11/Win32 clipboard qualification; mutates session clipboard"]
    fn platform_clipboard_round_trip_and_ui_integration() {
        use lutara_ui::{
            Column, Input, Key, KeyState, PasswordInput, Rect, TextArea, TextInput, Ui,
        };
        use std::time::Duration;

        let press = |ui: &mut Ui, key: Key| ui.dispatch(Input::Key(key, KeyState::Down));

        #[cfg(target_os = "linux")]
        let threads_before = thread_count().expect("linux thread count");
        #[cfg(not(target_os = "linux"))]
        let _ = thread_count();
        let mut cb1 = LazyClipboard::new();
        assert!(!cb1.is_initialized());

        // 1. Unicode, Arabic, CJK, emoji, combining marks, empty, and multiline round-trips.
        let samples = [
            "Hello Lutara",
            "مرحبا بالعالم — Hello 123 — 日本語テスト 中文 👨‍👩‍👦 e\u{301}",
            "Line 1\nLine 2\nLine 3",
            "",
        ];
        for sample in samples {
            cb1.set_text(sample).expect("set_text");
            assert!(cb1.is_initialized());
            let got = cb1.get_text().expect("get_text");
            assert_eq!(got, sample, "round-trip mismatch for {sample:?}");
        }
        #[cfg(target_os = "linux")]
        let threads_active = thread_count().expect("active thread count");

        // 2. Ownership and replacement across two independent clipboard clients.
        cb1.set_text("owned-by-client-1").expect("set client 1");
        let mut cb2 = LazyClipboard::new();
        assert_eq!(cb2.get_text().expect("client 2 read"), "owned-by-client-1");
        cb2.set_text("replaced-by-client-2").expect("set client 2");
        assert_eq!(
            cb1.get_text().expect("client 1 read"),
            "replaced-by-client-2"
        );
        drop(cb2);

        // 3. Shared UI Copy, Cut, Paste, disabled field, and PasswordInput redaction.
        let mut ui = Ui::default();
        let build = |note: &str, disabled_note: &str, secret: &str| {
            Column::new("clip", Rect::new(0, 0, 320, 260))
                .text_area(TextArea::new("note", "Note", note, 3))
                .text_input(TextInput::new("ro", "Disabled", disabled_note).disabled(true))
                .password_input(PasswordInput::new("pw", "Secret", secret))
        };
        let mut note = String::from("Alpha\nمرحبا");
        ui.set_view(build(&note, "Locked", "top-secret-pw"));

        press(&mut ui, Key::Tab);
        press(&mut ui, Key::SelectAll);
        press(&mut ui, Key::Copy);
        let copied = ui.take_copy().expect("copied TextArea content");
        cb1.set_text(&copied).expect("push copied text");
        assert_eq!(cb1.get_text().unwrap(), "Alpha\nمرحبا");

        let cut_id = press(&mut ui, Key::Cut).expect("cut change");
        let cut_clip = ui.take_copy().expect("cut clipboard payload");
        cb1.set_text(&cut_clip).expect("push cut text");
        note = ui.take_text_change(cut_id).unwrap().value;
        assert_eq!(note, "");
        ui.set_view(build(&note, "Locked", "top-secret-pw"));

        let from_clipboard = cb1.get_text().expect("read platform clipboard for paste");
        let paste_id = ui
            .dispatch(Input::Paste(&from_clipboard))
            .expect("paste change");
        note = ui.take_text_change(paste_id).unwrap().value;
        assert_eq!(note, "Alpha\nمرحبا");
        ui.set_view(build(&note, "Locked", "top-secret-pw"));

        // Disabled field skipped by Tab; PasswordInput must never emit clipboard payloads.
        press(&mut ui, Key::Tab);
        press(&mut ui, Key::SelectAll);
        press(&mut ui, Key::Copy);
        assert!(ui.take_copy().is_none());
        press(&mut ui, Key::Cut);
        assert!(ui.take_copy().is_none());
        assert_eq!(cb1.get_text().unwrap(), "Alpha\nمرحبا");

        // 4. Zero periodic polling / zero idle redraw while clipboard stays open.
        ui.take_redraw();
        std::thread::sleep(Duration::from_millis(150));
        assert!(!ui.needs_redraw());
        assert_eq!(ui.next_frame(), None);

        // 5. Clean worker thread exit on drop.
        drop(cb1);
        std::thread::sleep(Duration::from_millis(100));
        #[cfg(target_os = "linux")]
        {
            let threads_after = thread_count().expect("after-drop thread count");
            eprintln!(
                "clipboard platform pass threads_before={threads_before} threads_active={threads_active} threads_after={threads_after}"
            );
            assert!(threads_after <= threads_before);
        }
    }
}
