//! Updates: the latest ViceForge release from GitHub (`luizIK/ViceForge`) via the release page's
//! redirect (GitHub's API only as fallback: 60 requests/hour per IP), verified by SHA-256 and
//! installed over this folder while preserving saves, settings, shader cache, logs, and DLLs.

use std::path::{Path, PathBuf};

use crate::paths::{LAUNCHER_EXE, RELEASE_API, RELEASE_DOWNLOAD, RELEASE_LATEST, RELEASES_API, REPO_URL, Root};
use crate::services::robocopy;

/// A release's version as numbers (`v4.0.7` or `4.0.7`).
pub fn version_of(text: &str) -> Option<(u32, u32, u32)> {
    let t = text.trim().trim_start_matches('v');
    let mut p = t.split('.');
    let a = p.next()?.parse().ok()?;
    let b = p.next()?.parse().ok()?;
    let c = p.next()?.parse().ok()?;
    p.next().is_none().then_some((a, b, c))
}

/// A version's place in order: its numbers, then a release (`u32::MAX`) after its test builds
/// (`-test.N`: N). `v4.0.7` and `4.0.7-test.2`; anything else is `None`.
pub fn order_of(text: &str) -> Option<(u32, u32, u32, u32)> {
    let t = text.trim().trim_start_matches('v');
    let (base, suffix) = match t.split_once('-') {
        Some((b, s)) => (b, Some(s)),
        None => (t, None),
    };
    let (a, b, c) = version_of(base)?;
    if a >= 100 {
        return None;
    }
    let n = match suffix {
        None => u32::MAX,
        Some(s) => s.strip_prefix("test.")?.parse().ok()?,
    };
    Some((a, b, c, n))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: (u32, u32, u32),
    pub tag: String,
    /// [`order_of`] the tag.
    pub order: (u32, u32, u32, u32),
}

impl Release {
    /// The version as its tag names it, with a test build's suffix (`4.0.8-test.1`).
    pub fn version_text(&self) -> String {
        self.tag.trim_start_matches('v').to_owned()
    }
    /// A test build (from the test channel).
    pub fn is_test(&self) -> bool {
        self.order.3 != u32::MAX
    }
    pub fn name(&self) -> String {
        format!("ViceForge-{}.zip", self.version_text())
    }
    /// The release's page on GitHub, with its notes.
    pub fn notes_url(&self) -> String {
        format!("{REPO_URL}/releases/tag/{}", self.tag)
    }
    pub fn zip_url(&self) -> String {
        format!("{RELEASE_DOWNLOAD}/{}/{}", self.tag, self.name())
    }
}

pub fn release_of_tag(tag: &str) -> Option<Release> {
    let order = order_of(tag)?;
    Some(Release { version: (order.0, order.1, order.2), tag: tag.trim().to_owned(), order })
}

/// The newest release or test build (`-test.N`, published as pre-releases) of the last 30, by
/// [`order_of`]: the test channel's (`update_tests = on`).
pub fn latest_with_tests() -> anyhow::Result<Option<Release>> {
    let json = clancy_net::text(RELEASES_API)?;
    Ok(tags_in_json(&json).iter().filter_map(|t| release_of_tag(t)).max_by_key(|r| r.order))
}

/// Every `tag_name` of a JSON list of releases.
fn tags_in_json(json: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = json;
    while let Some(at) = rest.find("\"tag_name\"") {
        rest = &rest[at..];
        if let Some(t) = tag_in_json(rest) {
            out.push(t);
        }
        rest = &rest["\"tag_name\"".len()..];
    }
    out
}

/// The latest release (`Ok(None)`: none published or readable yet).
pub fn latest() -> anyhow::Result<Option<Release>> {
    match clancy_net::location(RELEASE_LATEST) {
        Ok(to) => {
            let trimmed = to.trim_end_matches('/');
            let tag = trimmed.rsplit('/').next().unwrap_or_default().to_owned();
            if let Some(r) = release_of_tag(&tag) {
                return Ok(Some(r));
            }
            // No published releases yet: GitHub redirects `/releases/latest` to `/releases`.
            if trimmed.ends_with("/releases") {
                return Ok(None);
            }
        }
        Err(e) => {
            return match clancy_net::text(RELEASE_API) {
                Ok(json) => Ok(tag_in_json(&json).and_then(|t| release_of_tag(&t))),
                Err(api) if api.to_string().contains("answered 404") => Ok(None),
                Err(_) => Err(e),
            };
        }
    }
    match clancy_net::text(RELEASE_API) {
        Ok(json) => Ok(tag_in_json(&json).and_then(|t| release_of_tag(&t))),
        Err(api) if api.to_string().contains("answered 404") => Ok(None),
        Err(e) => Err(e),
    }
}

/// The `tag_name` of a release's JSON.
fn tag_in_json(json: &str) -> Option<String> {
    let at = json.find("\"tag_name\"")? + "\"tag_name\"".len();
    let rest = json[at..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_owned())
}

/// What an active background task is doing, for the window.
pub type Progress = std::sync::Arc<std::sync::Mutex<String>>;

/// Downloads, checks and installs `release` over the launcher's folder; `Ok(())` when done. The
/// running launcher is renamed (`ViceForge Launcher.exe.old`, deleted at the next start) so that
/// the release's can take its place.
pub fn install(root: &Root, release: &Release, progress: &Progress) -> anyhow::Result<()> {
    use anyhow::{Context, bail};
    if crate::paths::game_running() {
        bail!("close the game first");
    }
    let say = |s: String| {
        if let Ok(mut p) = progress.lock() {
            *p = s;
        }
    };
    let work = std::env::temp_dir().join(format!("viceforge-update-{}", release.version_text()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work)?;
    let result = (|| -> anyhow::Result<()> {
        let zip = work.join(release.name());
        clancy_net::download(&release.zip_url(), &zip, |done, total| {
            say(match total {
                Some(t) if t > 0 => format!("{} / {} MB", done >> 20, t >> 20),
                _ => format!("{} MB", done >> 20),
            });
        })?;
        let sum = clancy_net::text(&format!("{}.sha256", release.zip_url()))?;
        let want = sum.split_whitespace().next().unwrap_or_default().to_ascii_uppercase();
        let got = clancy_net::sha256_file(&zip)?;
        if want.len() != 64 || !want.bytes().all(|b| b.is_ascii_hexdigit()) || got != want {
            bail!("SHA-256 {got}, expected {want}");
        }
        say("unzip".into());
        let x = work.join("x");
        clancy_net::unzip(&zip, &x, &[])?;
        let version = std::fs::read_to_string(x.join("VERSION")).ok().and_then(|t| t.lines().next().map(|l| l.trim().to_owned()));
        if !x.join("bin").join("clancy.exe").is_file() || version.is_none() {
            bail!("the zip is not a ViceForge release folder");
        }
        if version.as_deref() != Some(release.version_text().as_str()) {
            bail!("the zip's VERSION is not the release's");
        }
        say("copy".into());
        let shaders = x.join("bin").join("shader-replace");
        let has_shaders = shaders.is_dir();
        if has_shaders {
            let code = robocopy(&shaders, &root.dir.join("bin").join("shader-replace"), &["/MIR"]);
            if code >= 8 {
                bail!("robocopy {code} (shader-replace)");
            }
        }
        // Move the running launcher out of the way (a running executable can be renamed, not overwritten).
        let me = std::env::current_exe().context("the launcher's own path")?;
        let target = root.dir.join(LAUNCHER_EXE);
        if x.join(LAUNCHER_EXE).is_file() && same_file(&me, &target) {
            let old = old_path(&target);
            let _ = std::fs::remove_file(&old);
            std::fs::rename(&target, &old).context("renaming the running launcher")?;
        }
        // Copy everything else (adding and replacing only: data, cache, logs, backups, launcher.ini
        // and downloaded third-party DLLs stay untouched).
        let code = if has_shaders {
            robocopy(&x, &root.dir, &["/E", "/XD", &shaders.display().to_string()])
        } else {
            robocopy(&x, &root.dir, &["/E"])
        };
        if code >= 8 {
            bail!("robocopy {code}");
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

pub fn old_path(exe: &Path) -> PathBuf {
    let mut s = exe.as_os_str().to_owned();
    s.push(".old");
    PathBuf::from(s)
}

/// At startup: remove the previous launcher renamed during an update.
pub fn tidy(root: &Root) {
    let me = root.dir.join(LAUNCHER_EXE);
    let _ = std::fs::remove_file(old_path(&me));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_tags() {
        assert_eq!(order_of("v4.0.7"), Some((4, 0, 7, u32::MAX)));
        assert_eq!(order_of("v4.0.8-test.2"), Some((4, 0, 8, 2)));
        assert!(order_of("v4.0.8-test.2") < order_of("4.0.8"));
        assert!(order_of("v4.0.8-test.1") > order_of("4.0.7"));
        assert_eq!(order_of("v4.0.8-linux.1"), None);
        assert_eq!(order_of("v2026.12.06"), None);
        let r = release_of_tag("v4.0.8-test.1").unwrap();
        assert_eq!((r.version_text().as_str(), r.name().as_str(), r.is_test()), ("4.0.8-test.1", "ViceForge-4.0.8-test.1.zip", true));
        let json = r#"[{"tag_name": "v4.0.8-test.1","prerelease":true},{"tag_name":"v4.0.7"},{"tag_name":"v4.0.8-linux.1"}]"#;
        assert_eq!(tags_in_json(json), ["v4.0.8-test.1", "v4.0.7", "v4.0.8-linux.1"]);
        assert_eq!(version_of("v4.0.7"), Some((4, 0, 7)));
        assert_eq!(version_of("4.10.0"), Some((4, 10, 0)));
        assert_eq!(version_of("v2026.12.06.1"), None);
        assert!(version_of("v4.0.7").unwrap() > version_of("4.0.6").unwrap());
        let r = release_of_tag("v4.0.7").unwrap();
        assert_eq!(r.zip_url(), "https://github.com/luizIK/ViceForge/releases/download/v4.0.7/ViceForge-4.0.7.zip");
        assert_eq!(r.notes_url(), "https://github.com/luizIK/ViceForge/releases/tag/v4.0.7");
        assert_eq!(tag_in_json(r#"{"url":"x","tag_name": "v4.0.7","name":"y"}"#).as_deref(), Some("v4.0.7"));
    }
}
