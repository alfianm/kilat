//! Pantau perubahan file di workspace (FSEvents lewat `notify`), dengan
//! debounce supaya satu operasi simpan/checkout menjadi satu batch.

use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
    sync::mpsc,
    thread,
    time::Duration,
};

use notify::{EventKind, RecursiveMode, Watcher as _};

use crate::WorkspaceError;

/// Jeda pengumpulan event setelah event pertama.
pub const DEBOUNCE: Duration = Duration::from_millis(50);

/// Watcher aktif selama nilai ini hidup; di-drop = berhenti memantau.
pub struct WorkspaceWatcher {
    _watcher: notify::RecommendedWatcher,
}

/// Pantau `root` secara rekursif. `on_change` dipanggil dari thread watcher
/// dengan daftar path unik yang berubah (dibuat, diubah, dihapus, rename),
/// paling cepat sekali per [`DEBOUNCE`]. Isi `.git/` diabaikan.
pub fn watch(
    root: &Path,
    on_change: impl Fn(Vec<PathBuf>) + Send + 'static,
) -> Result<WorkspaceWatcher, WorkspaceError> {
    let (tx, rx) = mpsc::channel::<notify::Result<notify::Event>>();
    let mut watcher = notify::recommended_watcher(tx).map_err(|err| watch_error(root, err))?;
    watcher
        .watch(root, RecursiveMode::Recursive)
        .map_err(|err| watch_error(root, err))?;

    thread::Builder::new()
        .name("kilat-watch".into())
        .spawn(move || debounce_loop(rx, on_change))
        .map_err(|err| WorkspaceError::Io {
            path: root.to_path_buf(),
            source: err,
        })?;
    Ok(WorkspaceWatcher { _watcher: watcher })
}

fn watch_error(root: &Path, err: notify::Error) -> WorkspaceError {
    WorkspaceError::Io {
        path: root.to_path_buf(),
        source: std::io::Error::other(err.to_string()),
    }
}

fn debounce_loop(
    rx: mpsc::Receiver<notify::Result<notify::Event>>,
    on_change: impl Fn(Vec<PathBuf>),
) {
    // Berakhir saat watcher di-drop (sender ikut di-drop).
    while let Ok(first) = rx.recv() {
        let mut paths = BTreeSet::new();
        collect(first, &mut paths);
        while let Ok(next) = rx.recv_timeout(DEBOUNCE) {
            collect(next, &mut paths);
        }
        if !paths.is_empty() {
            on_change(paths.into_iter().collect());
        }
    }
}

fn collect(event: notify::Result<notify::Event>, out: &mut BTreeSet<PathBuf>) {
    let event = match event {
        Ok(event) => event,
        Err(err) => {
            tracing::debug!("watcher: {err}");
            return;
        }
    };
    if matches!(event.kind, EventKind::Access(_)) {
        return;
    }
    for path in event.paths {
        if !in_git_dir(&path) {
            out.insert(path);
        }
    }
}

fn in_git_dir(path: &Path) -> bool {
    path.components()
        .any(|component| component == Component::Normal(".git".as_ref()))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        sync::{Arc, Mutex},
        time::Instant,
    };

    use super::*;

    type Events = Arc<Mutex<Vec<(Instant, Vec<PathBuf>)>>>;

    fn wait_for(events: &Events, predicate: impl Fn(&[PathBuf]) -> bool) -> Option<Instant> {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if let Some((at, _)) = events
                .lock()
                .unwrap()
                .iter()
                .find(|(_, paths)| predicate(paths))
            {
                return Some(*at);
            }
            thread::sleep(Duration::from_millis(5));
        }
        None
    }

    /// AC T11 (bagian watcher): perubahan dari luar terdeteksi jauh di bawah
    /// 200 ms, dan isi `.git/` tidak dilaporkan.
    #[test]
    fn external_change_is_reported_quickly() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        let file = root.join("main.rs");
        fs::write(&file, "lama").unwrap();

        let events: Events = Arc::default();
        let sink = events.clone();
        let _watcher = watch(&root, move |paths| {
            sink.lock().unwrap().push((Instant::now(), paths));
        })
        .unwrap();
        // FSEvents butuh sedikit waktu sebelum stream aktif.
        thread::sleep(Duration::from_millis(300));
        events.lock().unwrap().clear();

        fs::write(root.join(".git/index"), "x").unwrap();
        let written = Instant::now();
        fs::write(&file, "baru").unwrap();
        let seen = wait_for(&events, |paths| paths.contains(&file)).expect("event diterima");
        let latency = seen.duration_since(written);
        println!("latensi watcher: {latency:?}");
        assert!(latency < Duration::from_millis(200), "latensi {latency:?}");
        assert!(
            events
                .lock()
                .unwrap()
                .iter()
                .all(|(_, paths)| paths.iter().all(|p| !in_git_dir(p))),
            ".git diabaikan"
        );
    }

    #[test]
    fn git_paths_are_detected() {
        assert!(in_git_dir(Path::new("/a/.git/index")));
        assert!(!in_git_dir(Path::new("/a/.gitignore")));
        assert!(!in_git_dir(Path::new("/a/src/git.rs")));
    }

    #[test]
    fn missing_root_fails() {
        assert!(watch(Path::new("/tidak/ada/sama/sekali"), |_| {}).is_err());
    }
}
