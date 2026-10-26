//! Draft autosave: salinan isi buffer yang belum disimpan, supaya crash atau
//! `kill -9` tidak menghilangkan perubahan.
//!
//! Satu file per dokumen di `drafts/` (permission folder `0700`). Nama file =
//! hash FNV-1a 64-bit dari path (stabil antar versi Rust). Format:
//!
//! ```text
//! kilat-draft 1
//! <path asli>
//! <isi buffer apa adanya>
//! ```

use std::{
    fs, io,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
};

use crate::fsutil::atomic_write;

const MAGIC: &str = "kilat-draft 1";

#[derive(Debug, Clone)]
pub struct DraftStore {
    dir: PathBuf,
}

impl DraftStore {
    /// `dir` biasanya `ConfigDir::drafts_path()`. Folder dibuat saat draft
    /// pertama ditulis.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn draft_path(&self, file: &Path) -> PathBuf {
        self.dir.join(format!(
            "{:016x}.draft",
            fnv1a(file.as_os_str().as_encoded_bytes())
        ))
    }

    /// Tulis draft untuk `file` secara atomik. Path berisi newline ditolak
    /// (header satu baris).
    pub fn save(&self, file: &Path, contents: &str) -> io::Result<()> {
        let path_text = file
            .to_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path bukan UTF-8"))?;
        if path_text.contains('\n') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "path berisi newline",
            ));
        }
        self.ensure_dir()?;
        let mut data = String::with_capacity(MAGIC.len() + path_text.len() + contents.len() + 2);
        data.push_str(MAGIC);
        data.push('\n');
        data.push_str(path_text);
        data.push('\n');
        data.push_str(contents);
        let target = self.draft_path(file);
        atomic_write(&target, data.as_bytes())?;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600))
    }

    /// Isi draft untuk `file`, kalau ada dan valid.
    pub fn load(&self, file: &Path) -> Option<String> {
        let data = fs::read_to_string(self.draft_path(file)).ok()?;
        let rest = data.strip_prefix(MAGIC)?.strip_prefix('\n')?;
        let (stored_path, contents) = rest.split_once('\n')?;
        (Path::new(stored_path) == file).then(|| contents.to_string())
    }

    /// Hapus draft (setelah save atau "jangan simpan"). Tidak ada = sukses.
    pub fn remove(&self, file: &Path) -> io::Result<()> {
        match fs::remove_file(self.draft_path(file)) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        }
    }

    fn ensure_dir(&self) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        fs::set_permissions(&self.dir, fs::Permissions::from_mode(0o700))
    }
}

/// FNV-1a 64-bit.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_remove_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let store = DraftStore::new(tmp.path().join("drafts"));
        let file = Path::new("/proj/src/main.rs");
        assert_eq!(store.load(file), None);

        store.save(file, "fn main() {}\nbaris dua\n").unwrap();
        assert_eq!(
            store.load(file).as_deref(),
            Some("fn main() {}\nbaris dua\n")
        );
        store.save(file, "").unwrap();
        assert_eq!(store.load(file).as_deref(), Some(""));

        store.remove(file).unwrap();
        assert_eq!(store.load(file), None);
        store.remove(file).unwrap();
    }

    #[test]
    fn drafts_dir_is_private() {
        let tmp = tempfile::tempdir().unwrap();
        let store = DraftStore::new(tmp.path().join("drafts"));
        let file = Path::new("/proj/a.txt");
        store.save(file, "x").unwrap();
        let dir_mode = fs::metadata(store.dir()).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);
        let file_mode = fs::metadata(store.draft_path(file))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(file_mode, 0o600);
    }

    #[test]
    fn different_files_do_not_collide_and_bad_input_is_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let store = DraftStore::new(tmp.path());
        store.save(Path::new("/a/x.rs"), "a").unwrap();
        store.save(Path::new("/b/x.rs"), "b").unwrap();
        assert_eq!(store.load(Path::new("/a/x.rs")).as_deref(), Some("a"));
        assert_eq!(store.load(Path::new("/b/x.rs")).as_deref(), Some("b"));
        assert!(store.save(Path::new("/a/b\nc"), "x").is_err());

        // Draft rusak diabaikan.
        fs::write(store.draft_path(Path::new("/c")), "sampah").unwrap();
        assert_eq!(store.load(Path::new("/c")), None);
    }

    #[test]
    fn fnv_is_stable() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    }
}
