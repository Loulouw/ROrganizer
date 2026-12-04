use std::sync::atomic::{AtomicU32, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_RMENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
    KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP,
    WM_MBUTTONDOWN, WM_MOUSEWHEEL, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN,
};

use crate::hooks;
use crate::triggers::{Modifiers, MouseBtn, Trigger, WheelDir};

/// Time of each key's last down event (`KBDLLHOOKSTRUCT::time`), 0 once
/// released. The LL hook flags no autorepeat: a held shortcut would
/// otherwise ask the same client to close again, which forces it.
static LAST_DOWN: [AtomicU32; 256] = [const { AtomicU32::new(0) }; 256];

/// A down event this soon after the previous one, with no release seen in
/// between, is an autorepeat. Windows waits at most 1 s before repeating.
/// A release the hook never saw (ROrganizer in front, secure desktop) thus
/// costs at most this long, not the next press.
const REPEAT_WINDOW_MS: u32 = 1500;

pub fn spawn_hooks() {
    std::thread::Builder::new()
        .name("rorg-hooks".into())
        .spawn(run)
        .expect("hooks thread");
}

fn run() {
    unsafe {
        let _kb = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(kb_proc),
            None,
            0,
        )
        .expect("install kb hook");
        let _mse = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_proc),
            None,
            0,
        )
        .expect("install mouse hook");

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn kb_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT { unsafe {
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let msg = wparam.0 as u32;
    let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
    let vk = info.vkCode;
    let Some(last_down) = LAST_DOWN.get(vk as usize) else {
        return CallNextHookEx(None, code, wparam, lparam);
    };
    if msg == WM_KEYUP || msg == WM_SYSKEYUP {
        last_down.store(0, Ordering::Relaxed);
        return CallNextHookEx(None, code, wparam, lparam);
    }
    if msg != WM_KEYDOWN && msg != WM_SYSKEYDOWN {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    // Recorded while inactive too: a key held across the switch must not
    // read as a new press.
    let now = info.time.max(1);
    let previous = last_down.swap(now, Ordering::Relaxed);
    let repeat = previous != 0 && now.wrapping_sub(previous) < REPEAT_WINDOW_MS;

    // Hot-path early-out: lock-free atomic check before touching the mutex.
    if !hooks::is_enabled() {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    if hooks::handle(Trigger::Key(vk), held_modifiers(), repeat) {
        return LRESULT(1);
    }

    CallNextHookEx(None, code, wparam, lparam)
}}

/// Modifiers down right now. Inside the hook, the asynchronous state is
/// that of the keys before the current event, which is what a modifier
/// held with a shortcut is. AltGr reaches the hook as left Ctrl + right
/// Alt: with the right Alt down, Ctrl doesn't count, or typing an AltGr
/// character on a bound key would close a client.
fn held_modifiers() -> Modifiers {
    let held = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(i32::from(vk.0)) } < 0;
    Modifiers {
        ctrl: held(VK_CONTROL) && !held(VK_RMENU),
        shift: held(VK_SHIFT),
        alt: held(VK_MENU),
        cmd: false,
    }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT { unsafe {
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    if !hooks::is_enabled() {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let msg = wparam.0 as u32;
    let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);

    let trigger: Option<Trigger> = match msg {
        WM_MBUTTONDOWN => Some(Trigger::Mouse(MouseBtn::Middle)),
        WM_XBUTTONDOWN => {
            let xb = (info.mouseData >> 16) as u16;
            match xb {
                1 => Some(Trigger::Mouse(MouseBtn::X1)),
                2 => Some(Trigger::Mouse(MouseBtn::X2)),
                _ => None,
            }
        }
        WM_MOUSEWHEEL => {
            let delta = (info.mouseData >> 16) as i16;
            if delta > 0 {
                Some(Trigger::Wheel(WheelDir::Up))
            } else if delta < 0 {
                Some(Trigger::Wheel(WheelDir::Down))
            } else {
                None
            }
        }
        _ => None,
    };

    let Some(t) = trigger else {
        return CallNextHookEx(None, code, wparam, lparam);
    };

    if hooks::handle(t, held_modifiers(), false) {
        return LRESULT(1);
    }

    CallNextHookEx(None, code, wparam, lparam)
}}
