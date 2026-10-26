//! Operasi file dari sidebar: file/folder baru, rename, pindah ke Trash.
//! Semua path dicek berada di dalam root workspace; nama divalidasi.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{Workspace, WorkspaceError, path::validate_file_name};

impl Workspace {
    /// Path anak `name` di folder `dir`, setelah validasi nama dan root.
    fn child_path(&self, dir: &Path, name: &str) -> Result<PathBuf, WorkspaceError> {
        validate_file_name(name)?;
        let path = dir.join(name);
        if !self.contains(dir) || !self.contains(&path) {
            return Err(WorkspaceError::OutsideRoot(path));
        }
        Ok(path)
    }

    /// Buat file kosong `name` di `dir`. Gagal kalau sudah ada.
    pub fn create_file(&self, dir: &Path, name: &str) -> Result<PathBuf, WorkspaceError> {
        let path = self.child_path(dir, name)?;
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|source| io_error(&path, source))?;
        Ok(path)
    }

    /// Buat folder `name` di `dir`. Gagal kalau sudah ada.
    pub fn create_dir(&self, dir: &Path, name: &str) -> Result<PathBuf, WorkspaceError> {
        let path = self.child_path(dir, name)?;
        fs::create_dir(&path).map_err(|source| io_error(&path, source))?;
        Ok(path)
    }

    /// Ganti nama `path` menjadi `new_name` di folder yang sama. Gagal kalau
    /// nama tujuan sudah ada (tidak menimpa).
    pub fn rename(&self, path: &Path, new_name: &str) -> Result<PathBuf, WorkspaceError> {
        if !self.contains(path) || path == self.root() {
            return Err(WorkspaceError::OutsideRoot(path.to_path_buf()));
        }
        let parent = path
            .parent()
            .ok_or_else(|| WorkspaceError::OutsideRoot(path.to_path_buf()))?;
        let target = self.child_path(parent, new_name)?;
        if target == path {
            return Ok(target);
        }
        // Rename yang hanya mengubah huruf besar/kecil di APFS case-insensitive
        // menunjuk file yang sama; selain itu tujuan tidak boleh ada.
        let same_file = fs::canonicalize(path).ok() == fs::canonicalize(&target).ok();
        if target.symlink_metadata().is_ok() && !same_file {
            return Err(io_error(
                &target,
                io::Error::new(io::ErrorKind::AlreadyExists, "nama sudah dipakai"),
            ));
        }
        fs::rename(path, &target).map_err(|source| io_error(path, source))?;
        Ok(target)
    }

    /// Pindahkan `path` ke Trash macOS (bisa dipulihkan), bukan hapus permanen.
    pub fn move_to_trash(&self, path: &Path) -> Result<(), WorkspaceError> {
        if !self.contains(path) || path == self.root() {
            return Err(WorkspaceError::OutsideRoot(path.to_path_buf()));
        }
        use trash::macos::{DeleteMethod, TrashContextExtMacos as _};
        let mut context = trash::TrashContext::default();
        // NSFileManager langsung, bukan AppleScript ke Finder (tanpa subprocess).
        context.set_delete_method(DeleteMethod::NsFileManager);
        context
            .delete(path)
            .map_err(|err| io_error(path, io::Error::other(err.to_string())))
    }
}

fn io_error(path: &Path, source: io::Error) -> WorkspaceError {
    WorkspaceError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> (tempfile::TempDir, Workspace) {
        let tmp = tempfile::tempdir().unwrap();
        let ws = Workspace::open(tmp.path(), true).unwrap();
        (tmp, ws)
    }

    #[test]
    fn create_file_and_dir() {
        let (_tmp, ws) = workspace();
        let dir = ws.create_dir(ws.root(), "src").unwrap();
        assert!(dir.is_dir());
        let file = ws.create_file(&dir, "main.rs").unwrap();
        assert!(file.is_file());
        assert!(matches!(
            ws.create_file(&dir, "main.rs"),
            Err(WorkspaceError::Io { .. })
        ));
        assert!(matches!(
            ws.create_file(&dir, "../keluar.rs"),
            Err(WorkspaceError::InvalidName { .. })
        ));
        assert!(matches!(
            ws.create_file(Path::new("/tmp"), "x.rs"),
            Err(WorkspaceError::OutsideRoot(_))
        ));
    }

    #[test]
    fn rename_validates_and_never_overwrites() {
        let (_tmp, ws) = workspace();
        let a = ws.create_file(ws.root(), "a.txt").unwrap();
        let b = ws.create_file(ws.root(), "b.txt").unwrap();
        fs::write(&b, "jangan ditimpa").unwrap();

        assert!(ws.rename(&a, "b.txt").is_err());
        assert_eq!(fs::read_to_string(&b).unwrap(), "jangan ditimpa");
        assert!(matches!(
            ws.rename(&a, ""),
            Err(WorkspaceError::InvalidName { .. })
        ));
        assert!(matches!(
            ws.rename(&a, "x/y"),
            Err(WorkspaceError::InvalidName { .. })
        ));

        let c = ws.rename(&a, "c.txt").unwrap();
        assert!(c.is_file() && !a.exists());
        // Ganti huruf besar/kecil saja.
        let upper = ws.rename(&c, "C.txt").unwrap();
        assert_eq!(upper.file_name().unwrap(), "C.txt");
        assert!(ws.rename(ws.root(), "x").is_err());
    }

    #[test]
    fn trash_rejects_root_and_outside_paths() {
        let (_tmp, ws) = workspace();
        assert!(ws.move_to_trash(ws.root()).is_err());
        assert!(ws.move_to_trash(Path::new("/etc/hosts")).is_err());
    }

    /// Memindahkan file sungguhan ke Trash user; jalankan manual:
    /// `cargo test -p kilat-workspace -- --ignored trash_moves_file`.
    #[test]
    #[ignore]
    fn trash_moves_file() {
        let (_tmp, ws) = workspace();
        let file = ws.create_file(ws.root(), "kilat-trash-test.txt").unwrap();
        ws.move_to_trash(&file).unwrap();
        assert!(!file.exists());
    }
}
