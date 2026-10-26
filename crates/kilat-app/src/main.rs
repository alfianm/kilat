//! Kilat: code editor ringan berbasis GPUI untuk macOS.

mod file_tree;
mod fonts;
mod keymap;
mod logging;
mod root;

use std::{path::PathBuf, time::Instant};

use anyhow::Result;
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;
use kilat_config::{ConfigDir, Keymap, Settings};
use kilat_workspace::Workspace;

actions!(kilat, [Quit, ToggleSidebar]);

fn main() -> Result<()> {
    let started = Instant::now();
    let _log_guard = logging::init()?;

    let workspace_root = workspace_root_from_args(std::env::args_os().skip(1));
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        root = ?workspace_root,
        "kilat start"
    );

    tracing::debug!(ms = started.elapsed().as_millis(), "logging siap");
    let config = load_config();
    let workspace = workspace_root.and_then(|root| {
        Workspace::open(&root, config.settings.files.respect_gitignore)
            .inspect_err(|err| tracing::error!("gagal membuka workspace: {err}"))
            .ok()
    });
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            tracing::debug!(ms = started.elapsed().as_millis(), "platform siap");
            gpui_kit::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            bind_global_keys(&config.keymap, cx);
            fonts::apply_editor_font(&config.settings.editor, cx);
            tracing::debug!(ms = started.elapsed().as_millis(), "gpui_kit::init selesai");

            if let Err(err) = root::open_main_window(workspace, started, cx) {
                tracing::error!("gagal membuka window: {err:#}");
                cx.quit();
            }
        });

    tracing::info!("kilat exit");
    Ok(())
}

/// Argumen pertama yang bukan flag dianggap folder workspace.
fn workspace_root_from_args(args: impl Iterator<Item = std::ffi::OsString>) -> Option<PathBuf> {
    args.map(PathBuf::from)
        .find(|arg| !arg.to_string_lossy().starts_with('-'))
        .and_then(|path| match path.canonicalize() {
            Ok(path) if path.is_dir() => Some(path),
            Ok(path) => {
                tracing::warn!(path = %path.display(), "argumen bukan folder, diabaikan");
                None
            }
            Err(err) => {
                tracing::warn!(path = %path.display(), "path tidak bisa dibuka: {err}");
                None
            }
        })
}

/// Settings dan keymap yang sudah dimuat (default kalau file rusak).
pub struct Config {
    pub settings: Settings,
    pub keymap: Keymap,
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
            };
        }
    };
    let settings = Settings::load(&dir);
    let keymap = Keymap::load(&dir);
    Config {
        settings: settings.value,
        keymap: keymap.value,
    }
}

fn bind_global_keys(keymap: &Keymap, cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    keymap::bind(keymap, cx);
    cx.set_menus([Menu::new("Kilat").items([MenuItem::action("Quit Kilat", Quit)])]);
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::workspace_root_from_args;

    #[test]
    fn args_pick_existing_directory() {
        let dir = std::env::temp_dir();
        let root =
            workspace_root_from_args(["--flag".into(), dir.clone().into_os_string()].into_iter());
        assert_eq!(root, Some(dir.canonicalize().unwrap()));
    }

    #[test]
    fn args_ignore_missing_path_and_files() {
        assert_eq!(
            workspace_root_from_args(["/tidak/ada/sama/sekali".into()].into_iter()),
            None
        );
        let file = std::env::current_exe().unwrap();
        assert_eq!(
            workspace_root_from_args([file.into_os_string()].into_iter()),
            None
        );
    }
}
