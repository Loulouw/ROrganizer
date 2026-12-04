use objc2::rc::autoreleasepool;
use objc2_app_kit::NSRunningApplication;

use super::watcher::is_dofus_window;
use crate::platform::WindowId;

/// Quits the client as Cmd-Q would, or kills it when forced: one client,
/// one process. On a thread of its own: the event tap calls this, and
/// `terminate` sends an Apple event to the client.
pub fn close_window(id: WindowId, force: bool) {
    if !is_dofus_window(id) {
        return;
    }
    let pid = id.0;
    let _ = std::thread::Builder::new().name("rorg-close".into()).spawn(move || {
        autoreleasepool(|_| {
            let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)
            else {
                return;
            };
            if force {
                app.forceTerminate();
            } else {
                app.terminate();
            }
        });
    });
}
