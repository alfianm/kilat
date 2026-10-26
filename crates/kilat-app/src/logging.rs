//! Logging ke `~/Library/Logs/Kilat/kilat.log` lewat `tracing`.
//!
//! Level default `info`; override dengan env `KILAT_LOG` (contoh `KILAT_LOG=debug`).
//! Folder log bisa dipindah dengan `KILAT_LOG_DIR` (dipakai `script/measure.sh`).

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{EnvFilter, fmt};

pub const LOG_FILE_NAME: &str = "kilat.log";
/// Level default. Peringatan "duplicate font" dari text system macOS GPUI
/// muncul di setiap start dan tidak bisa ditindaklanjuti, jadi diredam.
const DEFAULT_FILTER: &str = "info,gpui_apple::text_system=error";
/// Log lebih besar dari ini dipindah ke `kilat.log.old` saat startup.
const MAX_LOG_BYTES: u64 = 10 * 1024 * 1024;

/// Folder log: `KILAT_LOG_DIR` kalau di-set, selain itu `~/Library/Logs/Kilat`.
pub fn log_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("KILAT_LOG_DIR") {
        return Ok(PathBuf::from(dir));
    }
    let base = directories::BaseDirs::new().context("home directory tidak ditemukan")?;
    Ok(base.home_dir().join("Library").join("Logs").join("Kilat"))
}

/// Pasang subscriber global. Guard wajib disimpan sampai `main` selesai supaya
/// log yang masih di buffer ikut ditulis.
pub fn init() -> Result<WorkerGuard> {
    let dir = log_dir()?;
    fs::create_dir_all(&dir).with_context(|| format!("gagal membuat {}", dir.display()))?;
    rotate_if_large(&dir.join(LOG_FILE_NAME), MAX_LOG_BYTES);

    let appender = tracing_appender::rolling::never(&dir, LOG_FILE_NAME);
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let filter =
        EnvFilter::try_from_env("KILAT_LOG").unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER));

    fmt()
        .with_env_filter(filter)
        .with_writer(writer)
        .with_ansi(false)
        .with_target(true)
        .try_init()
        .map_err(|err| anyhow::anyhow!("gagal memasang logger: {err}"))?;

    Ok(guard)
}

fn rotate_if_large(path: &Path, max_bytes: u64) {
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    if meta.len() > max_bytes {
        // Gagal rotasi tidak fatal; log tetap ditambahkan ke file lama.
        let _ = fs::rename(path, path.with_extension("log.old"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_moves_large_file() {
        let dir = std::env::temp_dir().join(format!("kilat-log-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(LOG_FILE_NAME);
        fs::write(&path, vec![b'x'; 32]).unwrap();

        rotate_if_large(&path, 64);
        assert!(path.exists(), "file kecil tidak dirotasi");

        rotate_if_large(&path, 16);
        assert!(!path.exists());
        assert!(dir.join("kilat.log.old").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
