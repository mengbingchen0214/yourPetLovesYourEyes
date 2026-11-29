//! Phase 3: automatic updates via GitHub Releases.
//!
//! READS: network (GitHub API), filesystem (current .app path).
//! WRITES: filesystem (cache dir, .app replace).
//!
//! # The flow
//!
//! 1. Call [`check_for_update`] on a **background thread** -- network IO
//!    must not block the main thread. Returns `Ok(Some(info))` if there is
//!    a newer release, `Ok(None)` if we are up to date, or `Err` on any
//!    failure.
//! 2. Show a dialog to the user with the release info.
//! 3. If they confirm, call [`perform_update`] (also on a background
//!    thread). It downloads the zip to `~/Library/Caches/EyePet/`,
//!    unzips it, moves the new `.app` into place, and calls [`relaunch`]
//!    to swap it in.
//!
//! # Why replace + relaunch instead of overwriting the running binary
//!
//! On macOS the kernel will not let you delete or overwrite an executable
//! that is currently running. The macOS convention for in-place updates
//! is therefore: (a) download to a temporary location, (b) move the old
//! `.app` to a backup, (c) move the new `.app` into place, (d) `open` the
//! new one and `exit()` the old one.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The GitHub API endpoint that returns the latest non-draft, non-prerelease
/// release for the repo.
const GITHUB_LATEST_URL: &str =
    "https://api.github.com/repos/mengbingchen0214/yourPetLovesYourEyes/releases/latest";

/// The HTTP User-Agent GitHub requires on API requests.
const USER_AGENT: &str = "EyePet-UpdateCheck/3.1";

/// The subdirectory inside `~/Library/Caches/` where we stash the download.
const CACHE_DIR_NAME: &str = "EyePet";

/// What came back from GitHub for the latest release, if any.
#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    /// The tag as GitHub returned it, e.g. `"v3.0.4"`.
    pub tag: String,
    /// The tag without the `"v"` prefix, e.g. `"3.0.4"`.
    ///
    /// Parsing the semver wants a plain version string, and the dialog shows
    /// this stripped form to the user.
    pub version: String,
    /// Markdown body of the GitHub Release (the changelog).
    pub body: String,
    /// Direct download URL for the architecture we are running on.
    pub download_url: String,
    /// Size of the zip in bytes -- shown in the dialog.
    pub download_size: u64,
}

/// Something that can go wrong during an update check or download.
#[derive(Debug, Clone)]
pub struct UpdateError {
    pub message: String,
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for UpdateError {}

impl From<reqwest::Error> for UpdateError {
    fn from(error: reqwest::Error) -> Self {
        UpdateError {
            message: format!("Network error: {error}"),
        }
    }
}

impl From<std::io::Error> for UpdateError {
    fn from(error: std::io::Error) -> Self {
        UpdateError {
            message: format!("Filesystem error: {error}"),
        }
    }
}

impl From<zip::result::ZipError> for UpdateError {
    fn from(error: zip::result::ZipError) -> Self {
        UpdateError {
            message: format!("Zip error: {error}"),
        }
    }
}

// ── Internal: the GitHub response shapes we care about ────────────────

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    body: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

/// The architecture suffix GitHub's CI names the zip after.
///
/// Our release.yml produces `EyePet-x86_64.zip` and `EyePet-arm64.zip`.
/// We pick the matching asset at compile time.
#[cfg(target_arch = "x86_64")]
const ARCH_ASSET_SUFFIX: &str = "x86_64.zip";
#[cfg(target_arch = "aarch64")]
const ARCH_ASSET_SUFFIX: &str = "arm64.zip";
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
const ARCH_ASSET_SUFFIX: &str = "unknown.zip";

// ── Public API ────────────────────────────────────────────────────────

/// Fetch the latest GitHub Release and decide whether it is newer than
/// `current_version`.
///
/// READS: network.
/// WRITES: nothing.
///
/// Must be called on a **background thread** -- the HTTP call blocks.
/// `current_version` is expected without the `v` prefix (so `"3.1.0"`, not
/// `"v3.1.0"`). Returns `Ok(None)` if the latest release is older than or
/// equal to `current_version`, or `Ok(Some(info))` if there is a newer one.
pub fn check_for_update(current_version: &str) -> Result<Option<ReleaseInfo>, UpdateError> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(15))
        .build()?;

    let response = client
        .get(GITHUB_LATEST_URL)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()?;

    if !response.status().is_success() {
        return Err(UpdateError {
            message: format!(
                "GitHub API returned {} when checking for updates",
                response.status()
            ),
        });
    }

    let release: GhRelease = response.json()?;
    let stripped_tag = strip_v_prefix(&release.tag_name);

    // Skip releases that are not newer than what we already have.
    if !is_newer(current_version, &stripped_tag)? {
        return Ok(None);
    }

    let asset = match pick_matching_asset(&release.assets) {
        Some(a) => a,
        None => {
            return Err(UpdateError {
                message: format!(
                    "Latest release {} has no build for this architecture ({})",
                    release.tag_name, ARCH_ASSET_SUFFIX
                ),
            });
        }
    };

    Ok(Some(ReleaseInfo {
        tag: release.tag_name,
        version: stripped_tag,
        body: release.body,
        download_url: asset.browser_download_url.clone(),
        download_size: asset.size,
    }))
}

/// Download the zip, extract it, swap the `.app` into place, and relaunch.
///
/// READS: the current `.app` path, network.
/// WRITES: the cache dir and the current `.app` location.
///
/// Must be called on a **background thread** so the download (which can be
/// tens of MB) does not block the main thread.
///
/// This function does **not** return on success -- it calls [`relaunch`]
/// which replaces the running binary and exits the current process.
pub fn perform_update(release: &ReleaseInfo) -> Result<(), UpdateError> {
    let cache_dir = cache_dir();
    std::fs::create_dir_all(&cache_dir)?;

    let zip_path = cache_dir.join(format!("EyePet-{}.zip", release.version));

    // 1. Download
    download_file(&release.download_url, &zip_path)?;

    // 2. Extract into cache dir (creates EyePet.app inside cache_dir)
    let new_app_path = extract_app(&zip_path, &cache_dir)?;

    // 3. Swap
    let current_app = current_app_path()?;
    let backup_path = current_app.with_extension("app.old");
    if backup_path.exists() {
        std::fs::remove_dir_all(&backup_path)?;
    }
    if current_app.exists() {
        std::fs::rename(&current_app, &backup_path)?;
    }
    std::fs::rename(&new_app_path, &current_app)?;

    // 4. Clean up zip + old (best-effort, don't fail on error)
    let _ = std::fs::remove_file(&zip_path);
    let _ = std::fs::remove_dir_all(&backup_path);

    // 5. Relaunch (never returns)
    relaunch()?;
    Ok(())
}

/// Replace the running process with the freshly-downloaded `.app`.
///
/// READS: the current `.app` path.
/// WRITES: nothing visible.
///
/// This uses `open <path>` (macOS LaunchServices) which is the canonical
/// way to relaunch a `.app` bundle. We spawn it as a child process and
/// then `exit(0)` -- the kernel will reap us; the new `.app` starts up
/// fresh in a clean runloop.
///
/// The function never returns on success.
pub fn relaunch() -> Result<(), UpdateError> {
    let current_app = current_app_path()?;

    // Ask LaunchServices to start the new copy. `open` returns as soon as
    // the bundle is registered; the new process is forked by launchd.
    std::process::Command::new("open")
        .arg(&current_app)
        .spawn()
        .map_err(|error| UpdateError {
            message: format!("Could not relaunch the app: {error}"),
        })?;

    // Give LaunchServices a beat to start the new one before we vanish.
    std::thread::sleep(std::time::Duration::from_millis(200));

    // Goodbye. The process never returns on the success path.
    std::process::exit(0)
}

// ── Helpers ───────────────────────────────────────────────────────────

/// Strip a leading `v` from a version string. `"v3.0.4"` → `"3.0.4"`.
/// `"3.0.4"` (no `v`) passes through unchanged.
fn strip_v_prefix(tag: &str) -> String {
    tag.strip_prefix('v').unwrap_or(tag).to_string()
}

/// Compare two semver strings. Returns `Ok(true)` if `latest` is strictly
/// newer than `current`. Returns an error if either string cannot be parsed
/// as a valid semver.
fn is_newer(current: &str, latest: &str) -> Result<bool, UpdateError> {
    let cur = semver::Version::parse(current).map_err(|e| UpdateError {
        message: format!("Could not parse current version '{current}': {e}"),
    })?;
    let lat = semver::Version::parse(latest).map_err(|e| UpdateError {
        message: format!("Could not parse release version '{latest}': {e}"),
    })?;
    Ok(lat > cur)
}

/// Pick the asset that matches the architecture this binary was compiled
/// for. Returns `None` if no matching asset is present -- the release is
/// mis-packaged and we cannot safely update.
fn pick_matching_asset(assets: &[GhAsset]) -> Option<&GhAsset> {
    assets.iter().find(|a| a.name.ends_with(ARCH_ASSET_SUFFIX))
}

/// `~/Library/Caches/EyePet/` -- where we stage the download.
fn cache_dir() -> PathBuf {
    let home = std::env::var_os("HOME").unwrap_or_else(|| std::ffi::OsString::from("/tmp"));
    PathBuf::from(home)
        .join("Library")
        .join("Caches")
        .join(CACHE_DIR_NAME)
}

/// The path to the `.app` bundle that is currently running.
///
/// Derived from `std::env::current_exe()` which points at something like
/// `/Applications/EyePet.app/Contents/MacOS/eyepet`. We walk up three
/// parents to land on `/Applications/EyePet.app`.
fn current_app_path() -> Result<PathBuf, UpdateError> {
    let exe = std::env::current_exe()?;
    let mut path = exe.clone();
    // exe → MacOS → Contents → EyePet.app
    for _ in 0..3 {
        if path.pop() {
            continue;
        }
        return Err(UpdateError {
            message: format!(
                "Could not walk up from current_exe '{}' to find the .app bundle",
                exe.display()
            ),
        });
    }
    Ok(path)
}

/// Download `url` into `dest`, creating any missing parent directories.
fn download_file(url: &str, dest: &Path) -> Result<(), UpdateError> {
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }

    let client = reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(300)) // zips are ~15MB
        .build()?;

    let response = client.get(url).send()?.error_for_status()?;
    let bytes = response.bytes()?;

    let mut file = std::fs::File::create(dest)?;
    use std::io::Write;
    file.write_all(&bytes)?;

    Ok(())
}

/// Extract `zip_path` into `dest_dir`, verifying the archive contains a
/// top-level `EyePet.app/` and returning its path.
fn extract_app(zip_path: &Path, dest_dir: &Path) -> Result<PathBuf, UpdateError> {
    let file = std::fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(name) = entry.enclosed_name() else {
            continue; // skip entries with traversal characters
        };
        let out_path = dest_dir.join(name);

        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }
            let mut fs = std::fs::File::create(&out_path)?;
            std::io::copy(&mut entry, &mut fs)?;

            // Restore Unix executable bit if the entry had one (zip stores
            // external attributes as Unix permissions + MS-DOS dir flag).
            let unix_perm = entry.unix_mode().unwrap_or(0) & 0o777;
            if unix_perm & 0o111 != 0 {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::set_permissions(
                        &out_path,
                        std::fs::Permissions::from_mode(unix_perm),
                    )?;
                }
                let _ = std::fs::metadata(&out_path); // silence unused warning
            }
        }
    }

    // GitHub's zip nests everything inside a top-level `EyePet.app/` dir.
    let extracted_app = dest_dir.join("EyePet.app");
    if !extracted_app.exists() {
        return Err(UpdateError {
            message: format!(
                "Zip did not contain a top-level EyePet.app/ directory at {}",
                dest_dir.display()
            ),
        });
    }
    Ok(extracted_app)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A newer tag means an update; the same or an older one does not.
    #[test]
    fn only_a_strictly_newer_release_counts() {
        assert!(is_newer("3.0.4", "3.1.0").unwrap());
        assert!(!is_newer("3.1.0", "3.1.0").unwrap());
        assert!(!is_newer("3.1.0", "3.0.4").unwrap());
    }

    /// A malformed version is an error, not a silent "no update".
    #[test]
    fn a_bad_version_is_an_error() {
        assert!(is_newer("3.1.0", "not-a-version").is_err());
    }

    /// The leading v GitHub puts in tag names is removed before comparison.
    #[test]
    fn a_tag_loses_its_v_prefix() {
        assert_eq!(strip_v_prefix("v3.1.0"), "3.1.0");
        assert_eq!(strip_v_prefix("3.1.0"), "3.1.0");
    }

    /// The asset chosen must be the one CI built for this architecture.
    /// The other architecture's zip and unrelated files are ignored.
    #[test]
    fn the_matching_asset_is_picked() {
        let other = if ARCH_ASSET_SUFFIX == "x86_64.zip" {
            "EyePet-arm64.zip"
        } else {
            "EyePet-x86_64.zip"
        };
        let assets: Vec<GhAsset> = [
            ("README.txt", "https://example.test/readme", 1),
            (other, "https://example.test/wrong", 2),
            ("EyePet.tiff", "https://example.test/icon", 3),
        ]
        .into_iter()
        .map(|(name, browser_download_url, size)| GhAsset {
            name: name.to_string(),
            browser_download_url: browser_download_url.to_string(),
            size,
        })
        .collect();
        assert!(pick_matching_asset(&assets).is_none());

        let mut assets = assets;
        assets.push(GhAsset {
            name: format!("EyePet-{ARCH_ASSET_SUFFIX}"),
            browser_download_url: "https://example.test/right".to_string(),
            size: 4,
        });
        assert_eq!(
            pick_matching_asset(&assets).unwrap().browser_download_url,
            "https://example.test/right"
        );
    }
}
