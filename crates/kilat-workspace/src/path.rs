//! Normalisasi path dan validasi nama file dari input user.

use std::path::{Component, Path, PathBuf};

use crate::WorkspaceError;

/// Normalisasi leksikal: buang `.`, selesaikan `..` tanpa menyentuh disk.
/// `..` di awal path relatif dipertahankan; `..` di atas root absolut dibuang.
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let can_pop = matches!(out.components().next_back(), Some(Component::Normal(_)));
                if can_pop {
                    out.pop();
                } else if !out.has_root() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// `path` (setelah normalisasi leksikal) berada di dalam `root` atau sama
/// dengan `root`. `root` diasumsikan sudah kanonik.
pub fn is_within(root: &Path, path: &Path) -> bool {
    normalize(path).starts_with(root)
}

/// Validasi nama file/folder baru dari input user (new file, rename): satu
/// komponen, tanpa separator, bukan `.`/`..`, tanpa NUL.
pub fn validate_file_name(name: &str) -> Result<(), WorkspaceError> {
    let invalid = |reason: &str| WorkspaceError::InvalidName {
        name: name.to_string(),
        reason: reason.to_string(),
    };
    if name.trim().is_empty() {
        return Err(invalid("nama kosong"));
    }
    if name == "." || name == ".." {
        return Err(invalid("nama khusus tidak diizinkan"));
    }
    if name.contains('/') || name.contains('\0') {
        return Err(invalid("nama tidak boleh berisi '/' atau NUL"));
    }
    if name.len() > 255 {
        return Err(invalid("nama lebih dari 255 byte"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_resolves_dots() {
        assert_eq!(normalize(Path::new("/a/./b/../c")), PathBuf::from("/a/c"));
        assert_eq!(normalize(Path::new("/a/../../etc")), PathBuf::from("/etc"));
        assert_eq!(normalize(Path::new("a/../../b")), PathBuf::from("../b"));
        assert_eq!(normalize(Path::new("/")), PathBuf::from("/"));
    }

    #[test]
    fn within_root_rejects_escape() {
        let root = Path::new("/proj");
        assert!(is_within(root, Path::new("/proj/src/main.rs")));
        assert!(is_within(root, Path::new("/proj")));
        assert!(!is_within(root, Path::new("/proj/../etc/passwd")));
        assert!(!is_within(root, Path::new("/project-lain/a")));
    }

    #[test]
    fn file_names_are_validated() {
        assert!(validate_file_name("main.rs").is_ok());
        assert!(validate_file_name(".env").is_ok());
        for bad in ["", "  ", ".", "..", "a/b", "../x", "a\0b"] {
            assert!(validate_file_name(bad).is_err(), "{bad:?} harus ditolak");
        }
        assert!(validate_file_name(&"x".repeat(256)).is_err());
    }
}
