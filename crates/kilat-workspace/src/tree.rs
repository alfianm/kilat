//! File tree lazy: satu folder dibaca hanya saat dibuka.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use crate::{IgnoreRules, WorkspaceError, path::is_within};

/// Nama yang tidak pernah ditampilkan di tree.
const HIDDEN_NAMES: &[&str] = &[".git", ".DS_Store"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Dir,
    /// Symlink yang menunjuk keluar root workspace atau rusak. Ditampilkan
    /// tapi tidak diikuti: tidak bisa dibuka atau di-expand.
    ExternalSymlink,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Path absolut di dalam root (tidak di-resolve kalau symlink).
    pub path: PathBuf,
    pub name: String,
    pub kind: EntryKind,
    /// Di-ignore `.gitignore` (atau berada di folder yang di-ignore).
    /// Tetap ditampilkan dengan opacity 50%.
    pub ignored: bool,
    pub is_symlink: bool,
}

impl Entry {
    pub fn is_dir(&self) -> bool {
        self.kind == EntryKind::Dir
    }
}

/// Baca isi satu folder. `dir` harus di dalam `root` (kanonik).
/// `parent_ignored` diteruskan supaya isi folder yang di-ignore ikut di-ignore.
pub fn list_dir(
    root: &Path,
    dir: &Path,
    parent_ignored: bool,
    rules: &IgnoreRules,
) -> Result<Vec<Entry>, WorkspaceError> {
    if !is_within(root, dir) {
        return Err(WorkspaceError::OutsideRoot(dir.to_path_buf()));
    }
    let read = fs::read_dir(dir).map_err(|source| WorkspaceError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    let mut entries = Vec::new();
    for item in read {
        let item = match item {
            Ok(item) => item,
            Err(err) => {
                tracing::debug!("lewati entri di {}: {err}", dir.display());
                continue;
            }
        };
        let name = item.file_name().to_string_lossy().into_owned();
        if HIDDEN_NAMES.contains(&name.as_str()) {
            continue;
        }
        let path = item.path();
        let Ok(file_type) = item.file_type() else {
            continue;
        };

        let is_symlink = file_type.is_symlink();
        let kind = if is_symlink {
            symlink_kind(root, &path)
        } else if file_type.is_dir() {
            EntryKind::Dir
        } else {
            EntryKind::File
        };
        let ignored = parent_ignored || rules.is_ignored(&path, matches!(kind, EntryKind::Dir));
        entries.push(Entry {
            path,
            name,
            kind,
            ignored,
            is_symlink,
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir()
            .cmp(&a.is_dir())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(entries)
}

/// Symlink diikuti hanya kalau targetnya tetap di dalam root.
fn symlink_kind(root: &Path, path: &Path) -> EntryKind {
    match fs::canonicalize(path) {
        Ok(target) if target.starts_with(root) => {
            if target.is_dir() {
                EntryKind::Dir
            } else {
                EntryKind::File
            }
        }
        _ => EntryKind::ExternalSymlink,
    }
}

/// Satu baris tree yang terlihat, siap dirender sebagai list datar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub entry: Entry,
    pub depth: usize,
    pub expanded: bool,
}

/// State tree: anak per folder yang sudah dibaca dan folder yang terbuka.
/// Membaca disk tidak dilakukan di sini; pemanggil membaca dengan
/// [`list_dir`] (biasanya di background) lalu memanggil [`FileTree::set_children`].
#[derive(Debug, Default)]
pub struct FileTree {
    root: PathBuf,
    children: HashMap<PathBuf, Vec<Entry>>,
    expanded: HashSet<PathBuf>,
}

impl FileTree {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            ..Default::default()
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn set_children(&mut self, dir: PathBuf, entries: Vec<Entry>) {
        self.children.insert(dir, entries);
    }

    pub fn children(&self, dir: &Path) -> Option<&[Entry]> {
        self.children.get(dir).map(Vec::as_slice)
    }

    pub fn is_loaded(&self, dir: &Path) -> bool {
        self.children.contains_key(dir)
    }

    pub fn is_expanded(&self, dir: &Path) -> bool {
        self.expanded.contains(dir)
    }

    /// Buka/tutup folder. Mengembalikan `true` kalau folder baru dibuka dan
    /// isinya belum pernah dibaca (pemanggil perlu memanggil `list_dir`).
    pub fn toggle(&mut self, dir: &Path) -> bool {
        if self.expanded.remove(dir) {
            return false;
        }
        self.expanded.insert(dir.to_path_buf());
        !self.is_loaded(dir)
    }

    /// Hapus cache folder (setelah perubahan di disk) supaya dibaca ulang.
    pub fn invalidate(&mut self, dir: &Path) {
        self.children.remove(dir);
    }

    /// Folder yang terbuka dan sudah dibaca: dipakai untuk refresh.
    pub fn loaded_dirs(&self) -> Vec<PathBuf> {
        self.children.keys().cloned().collect()
    }

    /// Cari entri yang sudah dibaca berdasarkan path.
    pub fn entry(&self, path: &Path) -> Option<&Entry> {
        let parent = path.parent()?;
        self.children
            .get(parent)?
            .iter()
            .find(|entry| entry.path == path)
    }

    /// Baris yang terlihat: root tidak ditampilkan, anak folder terbuka
    /// mengikuti di bawah induknya.
    pub fn visible_rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        self.push_rows(&self.root, 0, &mut rows);
        rows
    }

    fn push_rows(&self, dir: &Path, depth: usize, rows: &mut Vec<Row>) {
        let Some(entries) = self.children.get(dir) else {
            return;
        };
        for entry in entries {
            let expanded = entry.is_dir() && self.expanded.contains(&entry.path);
            rows.push(Row {
                entry: entry.clone(),
                depth,
                expanded,
            });
            if expanded {
                self.push_rows(&entry.path, depth + 1, rows);
            }
        }
    }
}
