//! Opt-in check for a newer release, once per launch: one HTTPS GET to the
//! GitHub API on a worker thread, nothing downloaded or installed. The
//! user is asked once (`ui::update`) and it stays off without their yes.
//! Any failure (no network, proxy, rate limit, unexpected answer) reads as
//! "nothing new": the check never surfaces an error.

use std::fmt;
use std::sync::mpsc::{self, Receiver};

use eframe::egui;
use serde::Deserialize;

use crate::platform;

const API_HOST: &str = "api.github.com";
/// GitHub leaves drafts and prereleases out of `latest`: a release still
/// waiting for its Defender submission is never offered.
const API_PATH: &str = "/repos/Loulouw/ROrganizer/releases/latest";
/// The answer carries the release notes and the asset list: a few tens of
/// KiB. Anything far larger is not GitHub's answer.
const MAX_BODY: usize = 1 << 20;
const RELEASE_PAGE: &str = "https://github.com/Loulouw/ROrganizer/releases/tag/v";

/// `major.minor.patch`, as in the `v1.6.1` tags. Ordered field by field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    /// `1.6.1` or `v1.6.1`; anything else (prerelease suffix, missing or
    /// extra field) is None.
    fn parse(s: &str) -> Option<Self> {
        let mut parts = s.strip_prefix('v').unwrap_or(s).split('.');
        let mut field = || -> Option<u32> { parts.next()?.parse().ok() };
        let version = Self(field()?, field()?, field()?);
        parts.next().is_none().then_some(version)
    }

    /// Release page, built from the parsed version rather than from a URL
    /// in the answer: the browser only ever opens this repository.
    pub fn release_page(self) -> String {
        format!("{RELEASE_PAGE}{self}")
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Deserialize)]
struct LatestRelease {
    tag_name: String,
}

/// The latest release named in the API's answer, if it is newer than
/// `current`.
fn newer_release(body: &[u8], current: &str) -> Option<Version> {
    let latest = Version::parse(&serde_json::from_slice::<LatestRelease>(body).ok()?.tag_name)?;
    (latest > Version::parse(current)?).then_some(latest)
}

/// Starts the check. The receiver gets one answer, `Some` only for a
/// release newer than this build, and the app is woken for it. A worker
/// that can't start drops its sender: the receiver reads disconnected,
/// which means nothing new as well.
pub fn spawn_check(ctx: egui::Context) -> Receiver<Option<Version>> {
    let (tx, rx) = mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("update-check".into())
        .spawn(move || {
            let newer = platform::https_get(API_HOST, API_PATH, MAX_BODY)
                .and_then(|body| newer_release(&body, env!("CARGO_PKG_VERSION")));
            if tx.send(newer).is_ok() {
                ctx.request_repaint();
            }
        });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tags_and_crate_versions() {
        assert_eq!(Version::parse("v1.6.1"), Some(Version(1, 6, 1)));
        assert_eq!(Version::parse("1.10.0"), Some(Version(1, 10, 0)));
    }

    #[test]
    fn rejects_anything_but_three_numbers() {
        for s in [
            "", "v", "1.6", "1.6.1.2", "1.6.1.", "1.6.1.x", "1.7.0-rc1", "v1.x.0", "1..1",
            "vv1.6.1",
        ] {
            assert_eq!(Version::parse(s), None, "{s:?}");
        }
    }

    #[test]
    fn this_build_has_a_comparable_version() {
        // Otherwise every check would silently report nothing new.
        assert!(Version::parse(env!("CARGO_PKG_VERSION")).is_some());
    }

    #[test]
    fn compares_numerically_not_as_text() {
        assert!(Version(1, 10, 0) > Version(1, 9, 9));
        assert!(Version(2, 0, 0) > Version(1, 99, 99));
    }

    #[test]
    fn offers_only_a_newer_release() {
        let answer = br#"{"tag_name": "v1.7.0", "draft": false, "body": "notes"}"#;
        assert_eq!(newer_release(answer, "1.6.1"), Some(Version(1, 7, 0)));
        assert_eq!(newer_release(answer, "1.7.0"), None);
        assert_eq!(newer_release(answer, "1.8.0"), None, "a dev build ahead of the release");
    }

    #[test]
    fn unexpected_answers_mean_nothing_new() {
        for answer in [
            &b""[..],
            b"<html>rate limited</html>",
            br#"{"message": "Not Found"}"#,
            br#"{"tag_name": 17}"#,
            br#"{"tag_name": "nightly"}"#,
        ] {
            assert_eq!(newer_release(answer, "1.6.1"), None);
        }
    }

    #[test]
    fn release_page_points_at_the_tag() {
        assert_eq!(
            Version(1, 7, 0).release_page(),
            "https://github.com/Loulouw/ROrganizer/releases/tag/v1.7.0"
        );
    }
}
