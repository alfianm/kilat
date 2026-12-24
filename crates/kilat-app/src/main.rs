//! Kilat: code editor ringan berbasis GPUI untuk macOS.

mod assets;
mod editor_pane;
mod file_tree;
mod find_bar;
mod fonts;
#[cfg(test)]
mod frame_time;
mod keymap;
mod language_mark;
mod logging;
mod open;
mod project_search;
mod quick_open;
mod root;
mod search_colors;
mod theme;
mod top_bar;
#[cfg(test)]
mod ui_shots;

use std::{path::PathBuf, time::Instant};

use anyhow::Result;
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;
use kilat_config::{ConfigDir, DraftStore, Keymap, Settings};
use kilat_workspace::Workspace;

actions!(
    kilat,
    [
        Quit,
        ToggleSidebar,
        CloseTab,
        ReopenClosedTab,
        Save,
        SaveAll,
        NewFile,
        NewFolder,
        RenameEntry,
        DeleteEntry,
        RevealInFinder,
        Find,
        FindReplace,
        QuickOpenFile,
        FindInProject,
        SelectNextOccurrence,
        ToggleLineComment,
        DuplicateLine,
        MoveLineUp,
        MoveLineDown,
        ToggleSoftWrap,
        OpenFolder,
        GoToLine,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        OpenSettings,
        NextTab,
        PreviousTab
    ]
);

fn main() -> Result<()> {
    let started = Instant::now();
    let _log_guard = logging::init()?;

    let args = parse_args(std::env::args_os().skip(1));
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        root = ?args.root,
        files = args.files.len(),
        "kilat start"
    );

    tracing::debug!(ms = started.elapsed().as_millis(), "logging siap");
    let config = load_config();
    let workspace = args.root.and_then(|root| {
        Workspace::open(&root, config.settings.files.respect_gitignore)
            .inspect_err(|err| tracing::error!("gagal membuka workspace: {err}"))
            .ok()
    });
    // Finder (double-click, Open With, `open -a Kilat`) mengirim URL `file://`
    // lewat delegate macOS, bisa sebelum window pertama dibuka.
    let (open_tx, open_rx) = async_channel::unbounded::<Vec<PathBuf>>();
    let app = gpui_kit::application().with_assets(assets::AppAssets);
    app.on_open_urls(move |urls| {
        let paths = open::paths_from_urls(&urls);
        if !paths.is_empty() {
            let _ = open_tx.try_send(paths);
        }
    });
    app.run(move |cx| {
        tracing::debug!(ms = started.elapsed().as_millis(), "platform siap");
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        theme::apply(&theme::load(&config.settings, config.dir.as_ref()), cx);
        bind_global_keys(&config.keymap, cx);
        cx.set_global(AppConfig {
            settings: config.settings.clone(),
            drafts: config.drafts.clone(),
            dir: config.dir.clone(),
            watch_files: true,
        });
        fonts::apply_editor_font(&config.settings.editor, cx);
        tracing::debug!(ms = started.elapsed().as_millis(), "gpui_kit::init selesai");

        let mut pending = Vec::new();
        while let Ok(paths) = open_rx.try_recv() {
            pending.extend(paths);
        }
        let from_cli = workspace.is_some() || !args.files.is_empty();
        if from_cli || pending.is_empty() {
            let init = root::MainWindowInit {
                workspace,
                files: args.files,
                settings: config.settings,
                drafts: config.drafts,
                config_dir: config.dir,
                watch_files: true,
                started,
            };
            if let Err(err) = root::open_main_window(init, cx) {
                tracing::error!("gagal membuka window: {err:#}");
                cx.quit();
            }
        }
        if !pending.is_empty() {
            open::open_paths(pending, cx);
        }
        cx.spawn(async move |cx| {
            while let Ok(paths) = open_rx.recv().await {
                cx.update(|cx| open::open_paths(paths, cx));
            }
        })
        .detach();
    });

    tracing::info!("kilat exit");
    Ok(())
}

/// Argumen command line: folder workspace (folder pertama) dan file yang
/// langsung dibuka sebagai tab.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub root: Option<PathBuf>,
    pub files: Vec<PathBuf>,
}

fn parse_args(args: impl Iterator<Item = std::ffi::OsString>) -> Args {
    let mut parsed = Args::default();
    for arg in args.map(PathBuf::from) {
        if arg.to_string_lossy().starts_with('-') {
            continue;
        }
        match arg.canonicalize() {
            Ok(path) if path.is_dir() && parsed.root.is_none() => parsed.root = Some(path),
            Ok(path) if path.is_file() => parsed.files.push(path),
            Ok(path) => tracing::warn!(path = %path.display(), "argumen diabaikan"),
            Err(err) => tracing::warn!(path = %arg.display(), "path tidak bisa dibuka: {err}"),
        }
    }
    parsed
}

/// Config yang dibutuhkan untuk membuka window baru (Cmd+O, Finder).
pub struct AppConfig {
    pub settings: Settings,
    pub drafts: Option<DraftStore>,
    pub dir: Option<ConfigDir>,
    /// Lihat `MainWindowInit::watch_files`.
    pub watch_files: bool,
}

impl Global for AppConfig {}

/// Cmd+O: pilih file dan/atau folder. Folder dibuka di window baru, file
/// sebagai tab di window aktif.
fn open_folder(_: &OpenFolder, cx: &mut App) {
    let picked = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: true,
        multiple: true,
        prompt: Some("Buka".into()),
    });
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = picked.await else {
            return;
        };
        cx.update(|cx| open::open_paths(paths, cx));
    })
    .detach();
}

/// Settings dan keymap yang sudah dimuat (default kalau file rusak).
pub struct Config {
    pub settings: Settings,
    pub keymap: Keymap,
    /// `None` kalau home/config tidak tersedia; draft autosave dinonaktifkan.
    pub drafts: Option<DraftStore>,
    pub dir: Option<ConfigDir>,
}

/// Muat `settings.toml` dan `keymap.toml`. Tidak pernah gagal: masalah apa pun
/// dicatat di log oleh `kilat-config` dan app jalan dengan default.
fn load_config() -> Config {
    let dir = match ConfigDir::from_env() {
        Ok(dir) => dir,
        Err(err) => {
            tracing::error!("folder config tidak tersedia: {err}; memakai default");
            return Config {
                settings: Settings::default(),
                keymap: Keymap::default(),
                drafts: None,
                dir: None,
            };
        }
    };
    let settings = Settings::load(&dir);
    let keymap = Keymap::load(&dir);
    Config {
        settings: settings.value,
        keymap: keymap.value,
        drafts: Some(DraftStore::new(dir.drafts_path())),
        dir: Some(dir),
    }
}

fn bind_global_keys(keymap: &Keymap, cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(open_folder);
    find_bar::bind_keys(cx);
    project_search::bind_keys(cx);
    quick_open::bind_keys(cx);
    keymap::bind(keymap, cx);
    set_menus(cx);
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
}

fn set_menus(cx: &mut App) {
    use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
    cx.set_menus([
        Menu::new("Kilat").items([
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action("Quit Kilat", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("File Baru…", NewFile),
            MenuItem::action("Buka…", OpenFolder),
            MenuItem::separator(),
            MenuItem::action("Simpan", Save),
            MenuItem::action("Simpan Semua", SaveAll),
            MenuItem::separator(),
            MenuItem::action("Tutup File", CloseTab),
            MenuItem::action("Buka Lagi File yang Ditutup", ReopenClosedTab),
        ]),
        Menu::new("Edit").items([
            MenuItem::action("Undo", Undo),
            MenuItem::action("Redo", Redo),
            MenuItem::separator(),
            MenuItem::action("Cut", Cut),
            MenuItem::action("Copy", Copy),
            MenuItem::action("Paste", Paste),
            MenuItem::action("Pilih Semua", SelectAll),
            MenuItem::separator(),
            MenuItem::action("Cari", Find),
            MenuItem::action("Ganti", FindReplace),
            MenuItem::action("Cari di Project", FindInProject),
            MenuItem::separator(),
            MenuItem::action("Pilih Kemunculan Berikut", SelectNextOccurrence),
            MenuItem::action("Toggle Komentar", ToggleLineComment),
            MenuItem::action("Duplikat Baris", DuplicateLine),
        ]),
        Menu::new("View").items([
            MenuItem::action("Sidebar", ToggleSidebar),
            MenuItem::action("Cari File", QuickOpenFile),
            MenuItem::separator(),
            MenuItem::action("Perbesar", ZoomIn),
            MenuItem::action("Perkecil", ZoomOut),
            MenuItem::action("Ukuran Normal", ZoomReset),
            MenuItem::separator(),
            MenuItem::action("Soft Wrap", ToggleSoftWrap),
        ]),
        Menu::new("Go").items([
            MenuItem::action("Ke Baris…", GoToLine),
            MenuItem::action("File Terbuka Berikut", NextTab),
            MenuItem::action("File Terbuka Sebelumnya", PreviousTab),
        ]),
    ]);
}

#[cfg(test)]
mod tests {
    use super::{Args, parse_args};

    #[test]
    fn args_pick_directory_and_files() {
        let dir = std::env::temp_dir().canonicalize().unwrap();
        let file = std::env::current_exe().unwrap().canonicalize().unwrap();
        let args = parse_args(
            [
                "--flag".into(),
                dir.clone().into_os_string(),
                file.clone().into_os_string(),
            ]
            .into_iter(),
        );
        assert_eq!(
            args,
            Args {
                root: Some(dir),
                files: vec![file],
            }
        );
    }

    #[test]
    fn args_ignore_missing_paths() {
        assert_eq!(
            parse_args(["/tidak/ada/sama/sekali".into()].into_iter()),
            Args::default()
        );
    }
}
