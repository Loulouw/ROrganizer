use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, IsIconic,
    SetForegroundWindow, ShowWindow, SW_RESTORE,
};

use crate::platform::WindowId;

#[link(name = "user32", kind = "raw-dylib")]
unsafe extern "system" {
    /// Undocumented, exported by user32 since Vista: the window a ghost
    /// stands in for, null for any other window.
    fn HungWindowFromGhostWindow(hwnd: HWND) -> HWND;
}

/// The window currently in front, if any. A window that stopped answering
/// is replaced on screen by a ghost window of DWM's, which takes the
/// foreground: the client behind it is reported instead, so that a frozen
/// Dofus still counts as Dofus in front.
pub fn foreground_window() -> Option<WindowId> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return None;
    }
    let hung = unsafe { HungWindowFromGhostWindow(hwnd) };
    Some(WindowId::from_hwnd(if hung.0.is_null() { hwnd } else { hung }))
}

/// Whether `id` belongs to ROrganizer itself.
pub fn is_own_window(id: WindowId) -> bool {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(id.hwnd(), Some(&mut pid)) };
    pid != 0 && pid == unsafe { GetCurrentProcessId() }
}

/// Bring the Win32 window `id` to the foreground.
///
/// Uses the AttachThreadInput dance because a non-foreground process is otherwise
/// blocked from calling `SetForegroundWindow`. Best-effort: silently does nothing
/// if the HWND is no longer valid. Must be called on a thread whose process is
/// either foreground or recently received user input — invocations from a global
/// LL hook context may silently no-op due to the Windows foreground lock-out.
pub fn focus_window(id: WindowId) {
    if id.0 == 0 {
        return;
    }
    let hwnd = id.hwnd();
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }

        let target_tid = GetWindowThreadProcessId(hwnd, None);
        if target_tid == 0 {
            return;
        }
        let self_tid = GetCurrentThreadId();

        // Attach the calling thread to BOTH the current foreground window's
        // thread AND the target thread. Sharing the input state with the
        // current foreground bypasses the SetForegroundWindow lock-out
        // (which otherwise blocks any process that didn't recently receive
        // user input), and attaching to the target lets SetFocus / cursor
        // ride along.
        let fg = GetForegroundWindow();
        let fg_tid = if fg.0.is_null() {
            0
        } else {
            GetWindowThreadProcessId(fg, None)
        };
        let attach_fg = fg_tid != 0 && fg_tid != self_tid && fg_tid != target_tid;
        if attach_fg {
            let _ = AttachThreadInput(self_tid, fg_tid, true);
        }
        let attach_target = target_tid != self_tid;
        if attach_target {
            let _ = AttachThreadInput(self_tid, target_tid, true);
        }

        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));

        if attach_target {
            let _ = AttachThreadInput(self_tid, target_tid, false);
        }
        if attach_fg {
            let _ = AttachThreadInput(self_tid, fg_tid, false);
        }
    }
}
