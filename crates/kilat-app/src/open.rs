//! Membuka path dari luar app: argumen command line, Finder (double-click /
//! Open With / `open -a Kilat`), dan Cmd+O.
//!
//! Folder dibuka sebagai workspace di window baru; file dibuka sebagai tab di
//! window aktif (atau window baru tanpa folder kalau belum ada window).

use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use gpui_kit::*;
use kilat_workspace::Workspace;

use crate::{
    AppConfig,
    root::{self, KilatWindow, MainWindowInit},
};

/// Window Kilat yang terbuka, untuk memilih tujuan file.
#[derive(Default)]
pub struct OpenWindows(Vec<(AnyWindowHandle, WeakEntity<KilatWindow>)>);

impl Global for OpenWindows {}

pub fn register_window(handle: AnyWindowHandle, window: &Entity<KilatWindow>, cx: &mut App) {
    if !cx.has_global::<OpenWindows>() {
        cx.set_global(OpenWindows::default());
    }
    let windows = &mut cx.global_mut::<OpenWindows>().0;
    windows.retain(|(_, entity)| entity.upgrade().is_some());
    windows.push((handle, window.downgrade()));
}

/// URL `file://` dari macOS → path. Skema lain diabaikan.
pub fn paths_from_urls(urls: &[String]) -> Vec<PathBuf> {
    urls.iter()
        .filter_map(|url| {
            let rest = url.strip_prefix("file://")?;
            // `file://localhost/...` juga sah.
            let rest = rest.strip_prefix("localhost").unwrap_or(rest);
            percent_decode(rest).map(PathBuf::from)
        })
        .collect()
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

type KilatWindowHandle = (AnyWindowHandle, Entity<KilatWindow>);

/// Buka window baru untuk `workspace` (boleh `None`) dengan `files` sebagai tab.
pub fn open_window(
    workspace: Option<Workspace>,
    files: Vec<PathBuf>,
    cx: &mut App,
) -> Option<KilatWindowHandle> {
    let Some(config) = cx.try_global::<AppConfig>() else {
        tracing::error!("config app belum siap");
        return None;
    };
    let init = MainWindowInit {
        workspace,
        files,
        settings: config.settings.clone(),
        drafts: config.drafts.clone(),
        config_dir: config.dir.clone(),
        watch_files: config.watch_files,
        started: Instant::now(),
    };
    root::open_main_window(init, cx)
        .inspect_err(|err| tracing::error!("gagal membuka window: {err:#}"))
        .ok()
}

/// Buka campuran file dan folder.
pub fn open_paths(paths: Vec<PathBuf>, cx: &mut App) {
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for path in paths {
        match path.canonicalize() {
            Ok(path) if path.is_dir() => dirs.push(path),
            Ok(path) if path.is_file() => files.push(path),
            Ok(path) => tracing::warn!(path = %path.display(), "bukan file atau folder"),
            Err(err) => tracing::warn!(path = %path.display(), "tidak bisa dibuka: {err}"),
        }
    }
    tracing::info!(folders = dirs.len(), files = files.len(), "buka dari luar");

    // File yang dibuka bersama folder masuk ke window folder terakhir.
    let mut target = None;
    for dir in dirs {
        target = open_folder(&dir, cx).or(target);
    }
    if !files.is_empty() {
        open_files(files, target.or_else(|| target_window(cx)), cx);
    }
}

/// Folder sebagai workspace di window baru; window kosong (tanpa folder dan
/// tanpa tab) yang ada ditutup supaya tidak tertinggal.
fn open_folder(dir: &Path, cx: &mut App) -> Option<KilatWindowHandle> {
    let respect_gitignore = cx
        .try_global::<AppConfig>()
        .map(|config| config.settings.files.respect_gitignore)
        .unwrap_or(true);
    let workspace = match Workspace::open(dir, respect_gitignore) {
        Ok(workspace) => workspace,
        Err(err) => {
            tracing::error!("gagal membuka folder: {err}");
            return None;
        }
    };
    let pristine = pristine_windows(cx);
    let opened = open_window(Some(workspace), Vec::new(), cx)?;
    for handle in pristine {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    }
    Some(opened)
}

/// File sebagai tab di `target`; kalau belum ada window sama sekali, buka
/// window baru tanpa folder.
fn open_files(files: Vec<PathBuf>, target: Option<KilatWindowHandle>, cx: &mut App) {
    let Some((handle, entity)) = target else {
        open_window(None, files, cx);
        return;
    };
    let opened = handle.update(cx, |_, window, cx| {
        window.activate_window();
        entity.update(cx, |this, cx| this.open_files(files.clone(), window, cx));
    });
    match opened {
        Ok(()) => cx.activate(true),
        Err(_) => {
            open_window(None, files, cx);
        }
    }
}

fn live_windows(cx: &App) -> Vec<KilatWindowHandle> {
    cx.try_global::<OpenWindows>()
        .map(|windows| {
            windows
                .0
                .iter()
                .filter_map(|(handle, entity)| Some((*handle, entity.upgrade()?)))
                .collect()
        })
        .unwrap_or_default()
}

/// Window aktif, atau window yang terakhir dibuka.
fn target_window(cx: &App) -> Option<KilatWindowHandle> {
    let windows = live_windows(cx);
    let active = cx.active_window();
    windows
        .iter()
        .find(|(handle, _)| Some(*handle) == active)
        .or_else(|| windows.last())
        .cloned()
}

fn pristine_windows(cx: &App) -> Vec<AnyWindowHandle> {
    live_windows(cx)
        .into_iter()
        .filter(|(_, entity)| entity.read(cx).is_pristine(cx))
        .map(|(handle, _)| handle)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use gpui_kit::TestAppContext;
    use kilat_config::Settings;

    use super::{live_windows, open_paths, open_window, paths_from_urls};
    use crate::AppConfig;

    #[test]
    fn file_urls_become_paths() {
        let urls = vec![
            "file:///Users/alfian/Kode%20Saya/app.blade.php".to_string(),
            "file://localhost/tmp/a.rs".to_string(),
            "file:///tmp/caf%C3%A9.txt".to_string(),
            "https://example.com/x".to_string(),
            "file:///tmp/rusak%ZZ".to_string(),
        ];
        assert_eq!(
            paths_from_urls(&urls),
            vec![
                PathBuf::from("/Users/alfian/Kode Saya/app.blade.php"),
                PathBuf::from("/tmp/a.rs"),
                PathBuf::from("/tmp/café.txt"),
            ]
        );
    }

    fn window_state(cx: &mut TestAppContext) -> Vec<(bool, usize)> {
        cx.run_until_parked();
        cx.update(|cx| {
            live_windows(cx)
                .into_iter()
                .filter(|(handle, _)| cx.windows().contains(handle))
                .map(|(_, view)| {
                    let view = view.read(cx);
                    (view.has_workspace(), view.tab_count(cx))
                })
                .collect()
        })
    }

    /// Finder / Cmd+O: file masuk ke window yang ada, folder membuka window
    /// baru dan menutup window kosong.
    #[gpui_kit::test]
    fn opened_paths_route_to_windows(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(|cx| {
            cx.set_global(AppConfig {
                settings: Settings::default(),
                drafts: None,
                dir: None,
                watch_files: false,
            })
        });
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("proyek");
        fs::create_dir(&project).unwrap();
        let a = tmp.path().join("a.rs");
        let b = tmp.path().join("b.php");
        fs::write(&a, "fn a() {}\n").unwrap();
        fs::write(&b, "<?php echo 1;\n").unwrap();

        // Belum ada window: file membuka window baru tanpa folder.
        cx.update(|cx| open_paths(vec![a.clone()], cx));
        assert_eq!(window_state(cx), vec![(false, 1)]);

        // Ada window: file berikutnya jadi tab di window itu.
        cx.update(|cx| open_paths(vec![b.clone(), a.clone()], cx));
        assert_eq!(window_state(cx), vec![(false, 2)]);

        // Folder di window baru; window berisi tab tetap ada.
        cx.update(|cx| open_paths(vec![project.clone()], cx));
        assert_eq!(window_state(cx), vec![(false, 2), (true, 0)]);

        // Window kosong ditutup saat folder dibuka; file ikut ke window folder.
        cx.update(|cx| {
            for (handle, _) in live_windows(cx) {
                let _ = handle.update(cx, |_, window, _| window.remove_window());
            }
        });
        cx.run_until_parked();
        cx.update(|cx| open_window(None, Vec::new(), cx));
        assert_eq!(window_state(cx), vec![(false, 0)]);
        cx.update(|cx| open_paths(vec![project.clone(), a.clone()], cx));
        assert_eq!(window_state(cx), vec![(true, 1)]);
    }
}
