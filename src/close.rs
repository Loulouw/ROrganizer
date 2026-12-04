//! Closing a client, from its shortcut with the close modifier held or from
//! the overlay's menu. The first request asks the client to quit, as its
//! close button would. A second one for the same client within
//! `FORCE_WINDOW` kills it: a frozen client never answers the first.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::platform::{self, WindowId};

/// How long after a close request asking again forces it.
const FORCE_WINDOW: Duration = Duration::from_secs(5);

/// Last close asked for, and when. Written from the hook thread and the UI
/// thread.
static LAST: Mutex<Option<(WindowId, Instant)>> = Mutex::new(None);

/// Asks `window`'s client to close, or kills it if it was asked within
/// `FORCE_WINDOW`. Returns at once: called from the global input hooks.
pub fn request(window: WindowId) {
    let force = {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        escalate(&mut last, window, Instant::now())
    };
    platform::close_window(window, force);
}

/// Whether this request for `window` forces the close, and records it.
fn escalate(last: &mut Option<(WindowId, Instant)>, window: WindowId, now: Instant) -> bool {
    let force = last.is_some_and(|(w, at)| w == window && now.duration_since(at) < FORCE_WINDOW);
    *last = (!force).then_some((window, now));
    force
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_request_for_the_same_client_forces_it() {
        let (a, b) = (WindowId::test(1), WindowId::test(2));
        let t = Instant::now();
        let mut last = None;
        assert!(!escalate(&mut last, a, t));
        assert!(escalate(&mut last, a, t + Duration::from_secs(1)));
        // Forced: the next request starts over.
        assert!(!escalate(&mut last, a, t + Duration::from_secs(2)));

        // Another client in between, or too late: asked politely again.
        assert!(!escalate(&mut last, b, t + Duration::from_secs(3)));
        assert!(!escalate(&mut last, a, t + Duration::from_secs(4)));
        assert!(!escalate(&mut last, a, t + Duration::from_secs(4) + FORCE_WINDOW));
    }
}
