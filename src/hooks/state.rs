use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock};

use crate::platform::WindowId;
use crate::triggers::{Modifier, Trigger};

/// What the hook should do when a Trigger matches.
#[derive(Debug, Clone, Copy)]
pub enum BindingAction {
    Focus(WindowId),
    CycleNext,
    CyclePrev,
}

/// What a platform hook does once a trigger matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookAction {
    Focus(WindowId),
    /// The account's shortcut came with the close modifier.
    Close(WindowId),
}

pub struct HookState {
    /// Trigger → action table, sorted so Account focus actions appear before
    /// Cycle ones (priority on conflict).
    pub bindings: Vec<(Trigger, BindingAction)>,
    /// Live HWNDs of the cycle in user-defined order, with dead slots filtered out.
    pub cycle_hwnds: Vec<WindowId>,
    /// Current position of the cycler cursor inside `cycle_hwnds`.
    pub cycle_index: usize,
    /// Last HWND the cycler / a focus binding actually focused. Tracked here
    /// so we can re-locate it inside `cycle_hwnds` after a reorder, keeping
    /// the user "on the same account" across drags.
    pub cycle_current_hwnd: Option<WindowId>,
    /// Bindings only fire while a Dofus window is in front; elsewhere the
    /// key or button goes through untouched.
    pub dofus_only: bool,
    /// Held with an account's shortcut, closes its client instead. None:
    /// the option is off.
    pub close_modifier: Option<Modifier>,
}

pub static HOOK_STATE: OnceLock<Mutex<HookState>> = OnceLock::new();

/// Master switch on the hook callbacks. Read on every keystroke / mouse
/// event, so we keep it as an atomic to short-circuit *before* taking
/// the `HOOK_STATE` mutex when the user has the app inactive.
pub static HOOK_ENABLED: AtomicBool = AtomicBool::new(false);

