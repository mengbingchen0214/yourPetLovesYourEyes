//! A scratch directory for the tests that touch the filesystem.
//!
//! Implements `.planning/phases/05-plushie-rust/05-02-PLAN.md`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// A directory that removes itself when the test ends.
pub struct TempDir(PathBuf);

impl TempDir {
    /// A fresh, empty directory named after the test that wants it.
    ///
    /// The name is made unique with the process id and a counter, so tests
    /// running at the same time never share one.
    pub fn new(name: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);

        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "eyepet-test-{name}-{}-{unique}",
            std::process::id()
        ));

        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("can create the temp directory");

        TempDir(path)
    }

    /// A path inside the directory.
    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
