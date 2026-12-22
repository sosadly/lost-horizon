//! The icon the taskbar falls back to. When a window shows, the Windows shell reads its class's icon
//! and asks the window for its own (`WM_GETICON`), waiting about half a second. The game's thread
//! goes straight from showing the window to building the renderer, so the question goes unanswered
//! and the shell never repeats it: the button keeps the class's icon. winit registers the class
//! with none, which left the system's generic picture there.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CopyIcon, DestroyIcon, GCLP_HICON, HICON, ICON_BIG, SendMessageW, SetClassLongPtrW, WM_GETICON,
};

/// Gives the class of the window at `hwnd` a copy of the window's own large icon; nothing for a
/// window without one. Call it on the thread that owns the window, before the window shows (the
/// shell reads the class's icon at that moment) and after each change of the window's icon.
pub fn copy_from_window(hwnd: isize) {
    let hwnd = hwnd as HWND;
    // SAFETY: `hwnd` is a live window of the calling thread, so the message is answered directly.
    // The class gets its own copy, since winit destroys an icon with the last window using it.
    // Only this function sets the icon of winit's class, so a previous one is an earlier copy.
    unsafe {
        let icon = SendMessageW(hwnd, WM_GETICON, ICON_BIG as usize, 0) as HICON;
        if icon.is_null() {
            return;
        }
        let copy = CopyIcon(icon);
        if copy.is_null() {
            return;
        }
        let previous = SetClassLongPtrW(hwnd, GCLP_HICON, copy as isize) as HICON;
        if !previous.is_null() {
            DestroyIcon(previous);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateIcon, CreateWindowExW, DefWindowProcW, DestroyWindow, GetClassLongPtrW,
        RegisterClassW, WM_SETICON, WNDCLASSW,
    };

    /// A window of a class registered as winit's is: with no icon.
    fn window() -> HWND {
        let name: Vec<u16> = "horizon class icon test\0".encode_utf16().collect();
        // SAFETY: the name outlives both calls and the procedure is the system's own.
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                lpszClassName: name.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassW(&class);
            let null = std::ptr::null_mut();
            CreateWindowExW(
                0,
                name.as_ptr(),
                name.as_ptr(),
                0,
                0,
                0,
                1,
                1,
                null,
                null,
                null,
                null.cast(),
            )
        }
    }

    #[test]
    fn the_class_takes_the_windows_icon_and_outlives_it() {
        let hwnd = window();
        assert!(!hwnd.is_null());
        // SAFETY: the window and the icons are this test's own, on this thread.
        unsafe {
            copy_from_window(hwnd as isize);
            assert_eq!(GetClassLongPtrW(hwnd, GCLP_HICON), 0, "no icon to copy");

            let (and, xor) = ([0u8; 4], [0u8; 4]);
            let mut given = Vec::new();
            for _ in 0..2 {
                let icon = CreateIcon(std::ptr::null_mut(), 2, 2, 1, 1, and.as_ptr(), xor.as_ptr());
                assert!(!icon.is_null());
                SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, icon as isize);
                copy_from_window(hwnd as isize);
                given.push((icon, GetClassLongPtrW(hwnd, GCLP_HICON) as HICON));
            }
            let [(first, first_copy), (second, second_copy)] = given[..] else {
                unreachable!()
            };
            assert!(!first_copy.is_null() && !second_copy.is_null());
            assert_ne!(second_copy, second, "the class owns its icon");
            assert_ne!(
                first_copy, second_copy,
                "the class follows the window's new icon"
            );

            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, 0);
            DestroyIcon(first);
            DestroyIcon(second);
            let kept = CopyIcon(second_copy);
            assert!(!kept.is_null(), "the class's icon outlives the window's");
            DestroyIcon(kept);
            DestroyWindow(hwnd);
        }
    }
}
