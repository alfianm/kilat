//! Aturan `.gitignore` per folder, dibangun malas (hanya untuk folder yang
//! pernah dibuka di tree).

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
};

use ignore::{
    Match,
    gitignore::{Gitignore, GitignoreBuilder},
};

/// Matcher `.gitignore` untuk satu workspace. Aman dipakai lintas thread.
///
/// Urutan prioritas sama dengan git: `.gitignore` folder terdalam menang,
/// lalu naik sampai root, lalu `.git/info/exclude` dan excludes global user.
pub struct IgnoreRules {
    root: PathBuf,
    enabled: bool,
    per_dir: Mutex<HashMap<PathBuf, Option<Gitignore>>>,
    repo_wide: Vec<Gitignore>,
}

impl IgnoreRules {
    /// `root` harus path kanonik. `enabled = false` (setting
    /// `files.respect_gitignore`) membuat semua entri dianggap tidak di-ignore.
    pub fn new(root: &Path, enabled: bool) -> Self {
        let mut repo_wide = Vec::new();
        if enabled {
            let exclude = root.join(".git").join("info").join("exclude");
            if exclude.is_file() {
                let mut builder = GitignoreBuilder::new(root);
                if let Some(err) = builder.add(&exclude) {
                    tracing::debug!("gagal membaca {}: {err}", exclude.display());
                }
                if let Ok(matcher) = builder.build() {
                    repo_wide.push(matcher);
                }
            }
            let (global, err) = Gitignore::global();
            if let Some(err) = err {
                tracing::debug!("gitignore global: {err}");
            }
            if !global.is_empty() {
                repo_wide.push(global);
            }
        }
        Self {
            root: root.to_path_buf(),
            enabled,
            per_dir: Mutex::new(HashMap::new()),
            repo_wide,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Apakah `path` (di dalam root) di-ignore oleh aturan yang berlaku.
    /// Tidak memeriksa apakah folder induknya di-ignore; pemanggil meneruskan
    /// status induk (lihat [`crate::list_dir`]).
    pub fn is_ignored(&self, path: &Path, is_dir: bool) -> bool {
        if !self.enabled || !path.starts_with(&self.root) {
            return false;
        }
        let mut dir = path.parent();
        while let Some(current) = dir {
            if !current.starts_with(&self.root) {
                break;
            }
            if let Some(matcher) = self.matcher_for(current) {
                match matcher.matched(path, is_dir) {
                    Match::Ignore(_) => return true,
                    Match::Whitelist(_) => return false,
                    Match::None => {}
                }
            }
            dir = current.parent();
        }
        for matcher in &self.repo_wide {
            match matcher.matched(path, is_dir) {
                Match::Ignore(_) => return true,
                Match::Whitelist(_) => return false,
                Match::None => {}
            }
        }
        false
    }

    fn matcher_for(&self, dir: &Path) -> Option<Gitignore> {
        let Ok(mut cache) = self.per_dir.lock() else {
            return None;
        };
        cache
            .entry(dir.to_path_buf())
            .or_insert_with(|| {
                let file = dir.join(".gitignore");
                if !file.is_file() {
                    return None;
                }
                let mut builder = GitignoreBuilder::new(dir);
                if let Some(err) = builder.add(&file) {
                    tracing::debug!("gagal membaca {}: {err}", file.display());
                }
                builder.build().ok().filter(|matcher| !matcher.is_empty())
            })
            .clone()
    }

    /// Lupakan matcher yang sudah dibaca (dipanggil saat `.gitignore` berubah).
    pub fn invalidate(&self) {
        if let Ok(mut cache) = self.per_dir.lock() {
            cache.clear();
        }
    }
}
