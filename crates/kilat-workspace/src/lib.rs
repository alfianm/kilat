//! `kilat-workspace`: model workspace (root folder), file tree lazy yang
//! menghormati `.gitignore`, dan normalisasi path.

mod ignore_rules;
mod index;
mod ops;
pub mod path;
mod tree;
mod watch;

use std::{
    io,
    path::{Path, PathBuf},
    sync::Arc,
};

pub use ignore_rules::IgnoreRules;
pub use index::{FileIndex, IndexMatch, MAX_INDEXED};
pub use tree::{Entry, EntryKind, FileTree, Row, list_dir};
pub use watch::{DEBOUNCE as WATCH_DEBOUNCE, WorkspaceWatcher, watch};

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{0} bukan folder")]
    NotADirectory(PathBuf),
    #[error("{0} berada di luar workspace")]
    OutsideRoot(PathBuf),
    #[error("nama `{name}` tidak valid: {reason}")]
    InvalidName { name: String, reason: String },
}

/// Satu folder project yang terbuka.
#[derive(Clone)]
pub struct Workspace {
    root: PathBuf,
    rules: Arc<IgnoreRules>,
}

impl Workspace {
    /// Buka `path` sebagai workspace. Path dikanonikkan; hanya folder yang
    /// diterima. Tidak membaca isi folder sama sekali.
    pub fn open(path: &Path, respect_gitignore: bool) -> Result<Self, WorkspaceError> {
        let root = path.canonicalize().map_err(|source| WorkspaceError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        if !root.is_dir() {
            return Err(WorkspaceError::NotADirectory(root));
        }
        let rules = Arc::new(IgnoreRules::new(&root, respect_gitignore));
        Ok(Self { root, rules })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn name(&self) -> String {
        self.root
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.root.display().to_string())
    }

    pub fn rules(&self) -> &Arc<IgnoreRules> {
        &self.rules
    }

    /// `path` (setelah normalisasi) ada di dalam root.
    pub fn contains(&self, path: &Path) -> bool {
        path::is_within(&self.root, path)
    }

    /// Baca isi satu folder workspace.
    pub fn list(&self, dir: &Path, parent_ignored: bool) -> Result<Vec<Entry>, WorkspaceError> {
        list_dir(&self.root, dir, parent_ignored, &self.rules)
    }

    /// Path relatif terhadap root untuk ditampilkan (fallback ke path penuh).
    pub fn relative<'a>(&self, path: &'a Path) -> &'a Path {
        path.strip_prefix(&self.root).unwrap_or(path)
    }
}

#[cfg(test)]
mod tests;
