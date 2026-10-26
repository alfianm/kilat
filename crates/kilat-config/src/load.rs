//! Loader generik: baca file TOML, buat dari default kalau belum ada, jatuh ke
//! default kalau rusak.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::de::DeserializeOwned;

use crate::{SCHEMA_VERSION, fsutil::atomic_write};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("home directory tidak ditemukan")]
    NoHome,
    #[error("gagal membaca {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{path} tidak valid: {message}")]
    Parse { path: PathBuf, message: String },
}

/// Hasil memuat satu file config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadStatus {
    /// File dibaca dan valid.
    Loaded,
    /// File belum ada; dibuat dari default.
    Created,
    /// File ada tapi tidak bisa dipakai; app memakai default. Berisi pesan
    /// error untuk ditampilkan/log.
    Invalid(String),
}

#[derive(Debug, Clone)]
pub struct Loaded<T> {
    pub value: T,
    pub status: LoadStatus,
    /// Nilai yang di-clamp atau diabaikan saat validasi.
    pub warnings: Vec<String>,
}

pub(crate) fn load_or_create<T>(
    path: &Path,
    default_text: &str,
    validate: impl FnOnce(&mut T) -> Vec<String>,
) -> Loaded<T>
where
    T: DeserializeOwned + Default,
{
    let kind = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();

    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            let mut warnings = Vec::new();
            if let Err(err) = create_default(path, default_text) {
                warnings.push(format!("gagal membuat {}: {err}", path.display()));
            }
            log_outcome(&kind, &LoadStatus::Created, &warnings);
            return Loaded {
                value: T::default(),
                status: LoadStatus::Created,
                warnings,
            };
        }
        Err(source) => {
            let error = ConfigError::Io {
                path: path.to_path_buf(),
                source,
            };
            return invalid(&kind, error);
        }
    };

    match parse::<T>(path, &text) {
        Ok(mut value) => {
            let warnings = validate(&mut value);
            log_outcome(&kind, &LoadStatus::Loaded, &warnings);
            Loaded {
                value,
                status: LoadStatus::Loaded,
                warnings,
            }
        }
        Err(error) => invalid(&kind, error),
    }
}

fn invalid<T: Default>(kind: &str, error: ConfigError) -> Loaded<T> {
    let status = LoadStatus::Invalid(error.to_string());
    log_outcome(kind, &status, &[]);
    Loaded {
        value: T::default(),
        status,
        warnings: Vec::new(),
    }
}

fn create_default(path: &Path, default_text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    atomic_write(path, default_text.as_bytes())
}

/// Parse dua tahap: tabel mentah dulu untuk cek `schema_version`, baru
/// deserialisasi ke tipe akhir.
fn parse<T: DeserializeOwned>(path: &Path, text: &str) -> Result<T, ConfigError> {
    let parse_error = |message: String| ConfigError::Parse {
        path: path.to_path_buf(),
        message,
    };
    let table: toml::Table = toml::from_str(text).map_err(|err| parse_error(err.to_string()))?;

    let version = match table.get("schema_version") {
        None => SCHEMA_VERSION,
        Some(toml::Value::Integer(v)) => u32::try_from(*v)
            .map_err(|_| parse_error(format!("schema_version tidak valid: {v}")))?,
        Some(other) => {
            return Err(parse_error(format!(
                "schema_version harus angka, bukan {}",
                other.type_str()
            )));
        }
    };
    if version > SCHEMA_VERSION {
        return Err(parse_error(format!(
            "schema_version {version} lebih baru dari yang didukung ({SCHEMA_VERSION})"
        )));
    }
    let table = migrate(version, table);

    T::deserialize(toml::Value::Table(table)).map_err(|err| parse_error(err.to_string()))
}

/// Migrasi skema lama ke [`SCHEMA_VERSION`]. Belum ada versi lama di v1.
fn migrate(_from: u32, table: toml::Table) -> toml::Table {
    table
}

fn log_outcome(kind: &str, status: &LoadStatus, warnings: &[String]) {
    match status {
        LoadStatus::Loaded => tracing::info!("{kind} dimuat"),
        LoadStatus::Created => tracing::info!("{kind} belum ada, dibuat dari default"),
        LoadStatus::Invalid(message) => {
            tracing::error!("{message}; memakai default (file tidak diubah)")
        }
    }
    for warning in warnings {
        tracing::warn!("{kind}: {warning}");
    }
}
