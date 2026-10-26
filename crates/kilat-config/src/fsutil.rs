//! Utilitas filesystem bersama: tulis atomik.

use std::{
    fs,
    io::{self, Write as _},
    path::{Path, PathBuf},
};

/// Tulis `bytes` ke `path` lewat file sementara di folder yang sama lalu
/// `rename`, sehingga pembaca tidak pernah melihat file setengah jadi dan crash
/// di tengah tulis tidak merusak isi lama.
///
/// Permission file lama dipertahankan kalau file sudah ada.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path tanpa nama file"))?;

    let tmp = temp_path(dir, &file_name.to_string_lossy());
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        file.write_all(bytes)?;
        if let Ok(meta) = fs::metadata(path) {
            file.set_permissions(meta.permissions())?;
        }
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn temp_path(dir: &Path, file_name: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    dir.join(format!(".{file_name}.kilat-{}-{n}.tmp", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_replaces_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        atomic_write(&path, b"satu").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"satu");
        atomic_write(&path, b"dua").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"dua");

        let leftovers: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "file temp tertinggal");
    }

    #[test]
    fn keeps_permissions() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("script.sh");
        fs::write(&path, "x").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        atomic_write(&path, b"y").unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);
    }

    #[test]
    fn fails_cleanly_when_dir_missing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tidak-ada").join("a.txt");
        assert!(atomic_write(&path, b"x").is_err());
    }
}
