//! Membaca file dari disk untuk dibuka di editor.

use std::{
    fs,
    io::{self, Read as _},
    path::{Path, PathBuf},
    time::SystemTime,
};

use kilat_config::fsutil::atomic_write;
use kilat_syntax::{LanguageId, detect_with_first_line};

/// File di atas batas ini tidak dibuka sama sekali (melindungi RAM).
pub const HARD_LIMIT_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("gagal membuka {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{0} bukan file UTF-8; Kilat v1 hanya membuka file UTF-8")]
    NotUtf8(PathBuf),
    #[error("{path} terlalu besar ({size} byte, batas {limit} byte)")]
    TooLarge {
        path: PathBuf,
        size: u64,
        limit: u64,
    },
    #[error("{0} bukan file biasa")]
    NotAFile(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedFile {
    pub path: PathBuf,
    pub text: String,
    pub language: LanguageId,
    pub disk_mtime: Option<SystemTime>,
    /// Lebih besar dari `max_highlight_bytes`: dibuka read-only tanpa
    /// highlighting, dengan pemberitahuan di bawah kode.
    pub large: bool,
}

/// Baca `path` sebagai UTF-8. File lebih besar dari `max_highlight_bytes`
/// ditandai `large` (bahasa dipaksa plain text).
pub fn load_file(path: &Path, max_highlight_bytes: u64) -> Result<LoadedFile, LoadError> {
    let io_error = |source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    };
    let meta = fs::metadata(path).map_err(io_error)?;
    if !meta.is_file() {
        return Err(LoadError::NotAFile(path.to_path_buf()));
    }
    if meta.len() > HARD_LIMIT_BYTES {
        return Err(LoadError::TooLarge {
            path: path.to_path_buf(),
            size: meta.len(),
            limit: HARD_LIMIT_BYTES,
        });
    }

    let mut bytes = Vec::with_capacity(meta.len() as usize);
    fs::File::open(path)
        .and_then(|mut file| file.read_to_end(&mut bytes))
        .map_err(io_error)?;
    let text = String::from_utf8(bytes).map_err(|_| LoadError::NotUtf8(path.to_path_buf()))?;

    let large = text.len() as u64 > max_highlight_bytes;
    let language = if large {
        LanguageId::PlainText
    } else {
        let first_line = text.lines().next().unwrap_or_default();
        detect_with_first_line(path, first_line)
    };
    Ok(LoadedFile {
        path: path.to_path_buf(),
        text,
        language,
        disk_mtime: meta.modified().ok(),
        large,
    })
}

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("gagal menyimpan {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{path} berubah di disk sejak dibuka")]
    Conflict { path: PathBuf },
}

/// mtime file di disk saat ini (`None` kalau file tidak ada).
pub fn disk_mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

/// Simpan `text` ke `path` secara atomik (temp di folder yang sama + `rename`).
///
/// Kalau `expected_mtime` diberikan dan mtime di disk berbeda, file telah
/// diubah pihak lain: kembalikan [`SaveError::Conflict`] tanpa menulis.
/// Mengembalikan mtime baru setelah tulis.
pub fn save_file(
    path: &Path,
    text: &str,
    expected_mtime: Option<SystemTime>,
) -> Result<Option<SystemTime>, SaveError> {
    if let Some(expected) = expected_mtime
        && let Some(current) = disk_mtime(path)
        && current != expected
    {
        return Err(SaveError::Conflict {
            path: path.to_path_buf(),
        });
    }
    atomic_write(path, text.as_bytes()).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(disk_mtime(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_writes_atomically_and_detects_conflicts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.rs");
        fs::write(&path, "lama").unwrap();
        let loaded = load_file(&path, 1024).unwrap();

        let mtime = save_file(&path, "baru", loaded.disk_mtime).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "baru");
        assert!(mtime.is_some());
        let leftovers = fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(leftovers, 1, "file temp tertinggal");

        // Diubah pihak lain setelah save terakhir: konflik, isi tidak ditimpa.
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&path, "dari luar").unwrap();
        let stale = Some(std::time::UNIX_EPOCH);
        assert!(matches!(
            save_file(&path, "milik kilat", stale),
            Err(SaveError::Conflict { .. })
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), "dari luar");

        // Tanpa mtime yang diharapkan (paksa simpan): ditulis.
        save_file(&path, "paksa", None).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "paksa");
    }

    #[test]
    fn save_to_missing_dir_fails() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tidak/ada.rs");
        assert!(matches!(
            save_file(&path, "x", None),
            Err(SaveError::Io { .. })
        ));
    }

    #[test]
    fn loads_utf8_and_detects_language() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.rs");
        fs::write(&path, "fn main() {}\n").unwrap();
        let loaded = load_file(&path, 1024).unwrap();
        assert_eq!(loaded.language, LanguageId::Rust);
        assert_eq!(loaded.text, "fn main() {}\n");
        assert!(!loaded.large);
        assert!(loaded.disk_mtime.is_some());
    }

    #[test]
    fn shebang_detects_language_without_extension() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("artisan");
        fs::write(&path, "#!/usr/bin/env php\n<?php echo 1;\n").unwrap();
        assert_eq!(load_file(&path, 1024).unwrap().language, LanguageId::Php);
    }

    #[test]
    fn large_file_is_plain_text() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("big.rs");
        fs::write(&path, "x".repeat(2048)).unwrap();
        let loaded = load_file(&path, 1024).unwrap();
        assert!(loaded.large);
        assert_eq!(loaded.language, LanguageId::PlainText);
    }

    #[test]
    fn non_utf8_is_rejected_with_clear_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("latin1.txt");
        fs::write(&path, [b'c', b'a', b'f', 0xE9]).unwrap();
        let err = load_file(&path, 1024).unwrap_err();
        assert!(matches!(err, LoadError::NotUtf8(_)));
        assert!(err.to_string().contains("UTF-8"));
    }

    #[test]
    fn directories_and_missing_files_fail() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            load_file(dir.path(), 1024),
            Err(LoadError::NotAFile(_))
        ));
        assert!(matches!(
            load_file(&dir.path().join("nope"), 1024),
            Err(LoadError::Io { .. })
        ));
    }
}
