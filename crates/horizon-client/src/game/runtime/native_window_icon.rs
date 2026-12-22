//! Apply an icon supplied through the client setup hook.
use super::*;

impl Game<'_> {
    pub(in crate::game) fn set_window_icon(&mut self, png: &[u8]) -> bool {
        if self.options.headless {
            return false;
        }
        let Some(icon) = horizon_client::window::decode_icon(png) else {
            return false;
        };
        // Setup runs before the loading window is handed to Game, or before winit
        // creates a window at all on a synchronous start. Keep the decoded icon
        // for either path and for extra windows created by splitscreen.
        self.mod_window_icon = Some(icon);
        if let Some(window) = self.window.as_ref() {
            self.apply_mod_window_icon(window);
        }
        true
    }

    pub(in crate::game) fn apply_mod_window_icon(&self, window: &Window) {
        let Some(icon) = &self.mod_window_icon else {
            return;
        };
        #[cfg(target_os = "windows")]
        winit::platform::windows::WindowExtWindows::set_taskbar_icon(window, Some(icon.clone()));
        window.set_window_icon(Some(icon.clone()));
        #[cfg(target_os = "windows")]
        if let Some(hwnd) = hwnd(window) {
            horizon_threads::class_icon::copy_from_window(hwnd);
        }
    }

    /// Has the taskbar read the icon again, as it does when a window's small icon changes. Its
    /// first read misses the icon of a window created fullscreen, whose class gets it only after
    /// the window shows (`horizon_client::window::shows_after_icon`). By now the class has it, so
    /// this read is right even while the thread is too busy to answer.
    #[cfg(target_os = "windows")]
    pub(in crate::game) fn refresh_taskbar_icon(&self) {
        let icon = self.mod_window_icon.clone();
        if let Some(window) = self.window.as_ref()
            && let Some(icon) = icon.or_else(horizon_client::window::icon)
        {
            window.set_window_icon(None);
            window.set_window_icon(Some(icon));
        }
    }
}
