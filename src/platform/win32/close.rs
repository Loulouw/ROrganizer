use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowThreadProcessId, IsHungAppWindow, PostMessageW, WM_CLOSE,
};

use super::is_dofus_window;
use crate::platform::WindowId;

/// `WM_CLOSE`, as the window's close button sends it, or the end of its
/// process when forced. A window that hasn't read its messages for 5 s
/// (`IsHungAppWindow`) is killed at once: whether it would ever read that
/// one is anyone's guess, and the user is waiting.
pub fn close_window(id: WindowId, force: bool) {
    if !is_dofus_window(id) {
        return;
    }
    let hwnd = id.hwnd();
    if force || unsafe { IsHungAppWindow(hwnd) }.as_bool() {
        kill(hwnd);
    } else {
        // Posted: `SendMessage` would wait on the client from the input hook.
        let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
}

fn kill(hwnd: HWND) {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 {
        return;
    }
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, pid) {
            let _ = TerminateProcess(process, 1);
            let _ = CloseHandle(process);
        }
    }
}
