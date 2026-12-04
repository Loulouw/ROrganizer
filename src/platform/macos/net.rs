//! HTTPS through NSURLSession, on an ephemeral session: no cache, cookie or
//! credential reaches the disk (the shared session keeps a cache under
//! `~/Library/Caches`).

use std::sync::mpsc;
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::autoreleasepool;
use objc2_foundation::{
    NSData, NSError, NSHTTPURLResponse, NSMutableURLRequest, NSString, NSURL, NSURLResponse,
    NSURLSession, NSURLSessionConfiguration,
};

/// Longest wait for data once connected, as WinHTTP's per-phase timeout.
const STALL_TIMEOUT: Duration = Duration::from_secs(10);
/// The whole request, connection included.
const DEADLINE: Duration = Duration::from_secs(30);

pub fn https_get(host: &str, path: &str, limit: usize) -> Option<Vec<u8>> {
    // A worker thread has no pool of its own, as in `close_window`.
    autoreleasepool(|_| fetch(host, path, limit))
}

fn fetch(host: &str, path: &str, limit: usize) -> Option<Vec<u8>> {
    let url = NSURL::URLWithString(&NSString::from_str(&format!("https://{host}{path}")))?;
    let request = NSMutableURLRequest::requestWithURL(&url);
    request.setTimeoutInterval(STALL_TIMEOUT.as_secs_f64());
    // GitHub refuses requests without a User-Agent. The bare name, no
    // version: nothing the request doesn't need.
    request.setValue_forHTTPHeaderField(
        Some(&NSString::from_str("ROrganizer")),
        &NSString::from_str("User-Agent"),
    );
    let config = NSURLSessionConfiguration::ephemeralSessionConfiguration();
    config.setTimeoutIntervalForResource(DEADLINE.as_secs_f64());
    let session = NSURLSession::sessionWithConfiguration(&config);

    let (tx, rx) = mpsc::sync_channel(1);
    let handler = RcBlock::new(
        move |data: *mut NSData, response: *mut NSURLResponse, _error: *mut NSError| {
            // SAFETY: NSURLSession passes nil or objects alive for the call.
            let (data, response) = unsafe { (data.as_ref(), response.as_ref()) };
            let ok = response
                .and_then(|r| r.downcast_ref::<NSHTTPURLResponse>())
                .is_some_and(|r| r.statusCode() == 200);
            let body = data
                .filter(|d| ok && d.length() <= limit)
                .map(|d| d.to_vec());
            let _ = tx.try_send(body);
        },
    );
    // SAFETY: the handler only touches the channel's sender, which is Send.
    let task = unsafe { session.dataTaskWithRequest_completionHandler(&request, &handler) };
    task.resume();
    // The session's own deadline answers first; this one only guards
    // against a handler that never runs.
    let body = rx.recv_timeout(DEADLINE + STALL_TIMEOUT).ok().flatten();
    // A session built from a configuration lives until invalidated.
    session.invalidateAndCancel();
    body
}
