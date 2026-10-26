//! Window utama: sidebar (dock kiri), area editor, status bar.

use std::{
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use gpui_kit::component::{
    ActiveTheme as _, h_resizable, resizable_panel, status_bar::StatusBar, v_flex,
};
use gpui_kit::*;
use kilat_config::{DraftStore, Settings};
use kilat_editor::EditorOptions;
use kilat_workspace::Workspace;

use crate::{
    CloseTab, NewFile, NextTab, PreviousTab, ReopenClosedTab, Save, SaveAll, ToggleSidebar,
    editor_pane::{EditorPane, EditorPaneEvent, PaneConfig, display_path},
    file_tree::{FileTreeEvent, FileTreeView},
};

const SIDEBAR_WIDTH: f32 = 240.;

/// Semua yang dibutuhkan untuk membuka window utama.
pub struct MainWindowInit {
    pub workspace: Option<Workspace>,
    /// File dari command line, dibuka sebagai tab.
    pub files: Vec<PathBuf>,
    pub settings: Settings,
    pub drafts: Option<DraftStore>,
    pub started: Instant,
}

pub struct KilatWindow {
    workspace: Option<Workspace>,
    file_tree: Entity<FileTreeView>,
    editor_pane: Entity<EditorPane>,
    sidebar_open: bool,
    /// Fokus root: menerima keybinding global saat tidak ada editor aktif.
    focus_handle: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

pub fn open_main_window(init: MainWindowInit, cx: &mut App) -> Result<()> {
    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(640.), px(400.))),
        titlebar: Some(TitlebarOptions {
            title: Some(window_title(init.workspace.as_ref()).into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let started = init.started;

    gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| KilatWindow::new(init, window, cx))
    })?;
    tracing::debug!(ms = started.elapsed().as_millis(), "window dibuka");
    cx.activate(true);
    Ok(())
}

fn window_title(workspace: Option<&Workspace>) -> String {
    workspace
        .map(|ws| format!("{} — Kilat", ws.name()))
        .unwrap_or_else(|| "Kilat".to_string())
}

fn editor_options(settings: &Settings) -> EditorOptions {
    EditorOptions {
        tab_size: settings.editor.tab_size as usize,
        insert_spaces: settings.editor.insert_spaces,
        soft_wrap: settings.editor.soft_wrap,
        line_numbers: true,
    }
}

impl KilatWindow {
    fn new(init: MainWindowInit, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let started = init.started;
        cx.on_next_frame(window, move |_, _, _| log_startup(started));

        let file_tree = cx.new(|cx| FileTreeView::new(init.workspace.clone(), cx));
        let editor_pane = cx.new(|_| {
            EditorPane::new(PaneConfig {
                options: editor_options(&init.settings),
                max_highlight_bytes: init.settings.files.max_highlight_bytes,
                drafts: init.drafts.clone(),
                draft_delay: Duration::from_secs(init.settings.files.autosave_draft_secs),
            })
        });
        // Hot exit: perubahan yang belum disimpan ditulis sebagai draft saat
        // keluar, lalu dipulihkan saat file dibuka lagi.
        let pane_for_quit = editor_pane.clone();
        cx.on_app_quit(move |_, cx| {
            pane_for_quit.read(cx).flush_drafts(cx);
            async {}
        })
        .detach();
        let subscriptions = vec![
            cx.subscribe_in(&file_tree, window, Self::on_file_tree_event),
            cx.subscribe_in(&editor_pane, window, Self::on_editor_pane_event),
        ];
        editor_pane.update(cx, |pane, cx| {
            for path in init.files {
                pane.open(path, true, window, cx);
            }
        });

        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        Self {
            workspace: init.workspace,
            file_tree,
            editor_pane,
            sidebar_open: true,
            focus_handle,
            _subscriptions: subscriptions,
        }
    }

    fn on_file_tree_event(
        &mut self,
        _: &Entity<FileTreeView>,
        event: &FileTreeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            FileTreeEvent::Open { path, permanent } => {
                tracing::debug!(path = %path.display(), permanent, "buka file dari tree");
                let (path, permanent) = (path.clone(), *permanent);
                self.editor_pane
                    .update(cx, |pane, cx| pane.open(path, permanent, window, cx));
            }
            FileTreeEvent::Renamed { from, to } => {
                self.editor_pane
                    .update(cx, |pane, cx| pane.rename_path(from, to, cx));
            }
            FileTreeEvent::Trashed(path) => {
                self.editor_pane
                    .update(cx, |pane, cx| pane.close_under(path, window, cx));
            }
        }
    }

    fn on_editor_pane_event(
        &mut self,
        _: &Entity<EditorPane>,
        event: &EditorPaneEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            EditorPaneEvent::ActiveChanged(path) => {
                if path.is_none() {
                    window.focus(&self.focus_handle, cx);
                }
                self.file_tree
                    .update(cx, |tree, cx| tree.select(path.clone(), cx));
                cx.notify();
            }
        }
    }

    fn toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }

    fn close_tab(&mut self, _: &CloseTab, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_pane
            .update(cx, |pane, cx| pane.close_active(window, cx));
    }

    fn reopen_closed_tab(
        &mut self,
        _: &ReopenClosedTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor_pane
            .update(cx, |pane, cx| pane.reopen_closed(window, cx));
    }

    fn new_file(&mut self, action: &NewFile, window: &mut Window, cx: &mut Context<Self>) {
        self.file_tree
            .update(cx, |tree, cx| tree.new_file(action, window, cx));
    }

    fn save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_pane
            .update(cx, |pane, cx| pane.save_active(window, cx));
    }

    fn save_all(&mut self, _: &SaveAll, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_pane
            .update(cx, |pane, cx| pane.save_all(window, cx));
    }

    fn next_tab(&mut self, _: &NextTab, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_pane
            .update(cx, |pane, cx| pane.activate_relative(1, window, cx));
    }

    fn previous_tab(&mut self, _: &PreviousTab, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_pane
            .update(cx, |pane, cx| pane.activate_relative(-1, window, cx));
    }

    fn status_left(&self, cx: &App) -> SharedString {
        let root = self.workspace.as_ref().map(|ws| ws.root());
        match self.editor_pane.read(cx).active_document() {
            Some(doc) => display_path(&doc.path, root).display().to_string().into(),
            None => root
                .map(|root| root.display().to_string())
                .unwrap_or_else(|| "Tidak ada folder terbuka".to_string())
                .into(),
        }
    }

    fn status_right(&self, cx: &App) -> SharedString {
        match self.editor_pane.read(cx).active_document() {
            Some(doc) => {
                let mode = if doc.backend_read_only(cx) {
                    " · read-only"
                } else {
                    ""
                };
                format!("{}{mode}", doc.language.language().display_name).into()
            }
            None => concat!("Kilat ", env!("CARGO_PKG_VERSION")).into(),
        }
    }
}

/// Dicetak sekali saat frame pertama selesai dirender. `script/measure.sh`
/// membaca `startup_ms` dan `ready_epoch_ms` dari baris ini.
fn log_startup(started: Instant) {
    let startup_ms = started.elapsed().as_millis();
    let ready_epoch_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    tracing::info!(startup_ms, ready_epoch_ms, "first frame ready");
}

impl Render for KilatWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status_left = self.status_left(cx);
        let status_right = self.status_right(cx);
        let theme = cx.theme();

        v_flex()
            .id("kilat-root")
            .key_context("KilatWindow")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(Self::close_tab))
            .on_action(cx.listener(Self::reopen_closed_tab))
            .on_action(cx.listener(Self::new_file))
            .on_action(cx.listener(Self::save))
            .on_action(cx.listener(Self::save_all))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::previous_tab))
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div().flex_1().min_h_0().w_full().child(
                    h_resizable("kilat-main")
                        .child(
                            resizable_panel()
                                .size(px(SIDEBAR_WIDTH))
                                .size_range(px(160.)..px(600.))
                                .visible(self.sidebar_open)
                                .child(self.file_tree.clone()),
                        )
                        .child(resizable_panel().child(self.editor_pane.clone())),
                ),
            )
            .child(StatusBar::new().left(status_left).right(status_right))
    }
}

#[cfg(test)]
mod tests {
    use kilat_workspace::Workspace;

    use super::window_title;

    #[test]
    fn title_uses_folder_name() {
        assert_eq!(window_title(None), "Kilat");
        let dir = std::env::temp_dir().join(format!("proyek-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ws = Workspace::open(&dir, true).unwrap();
        assert_eq!(window_title(Some(&ws)), format!("{} — Kilat", ws.name()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    use std::{fs, time::Instant};

    use gpui_kit::{AppContext as _, TestAppContext};
    use kilat_config::{Keymap, Settings};

    use super::{KilatWindow, MainWindowInit};

    /// Buka window seperti app sungguhan (`gpui_kit::open_window` membungkus
    /// view dengan `Root`, dibutuhkan notifikasi dan dialog).
    fn open_kilat(
        cx: &mut TestAppContext,
        init: MainWindowInit,
    ) -> (
        gpui_kit::Entity<KilatWindow>,
        &mut gpui_kit::VisualTestContext,
    ) {
        let (window, view) = cx.update(|cx| {
            gpui_kit::open_window(gpui_kit::WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| KilatWindow::new(init, window, cx))
            })
            .unwrap()
        });
        let vcx = gpui_kit::VisualTestContext::from_window(window, cx).into_mut();
        (view, vcx)
    }

    /// AC T6: Cmd+W menutup tab, Cmd+Shift+T membukanya kembali (lewat
    /// keybinding sungguhan, bukan memanggil method langsung).
    #[gpui_kit::test]
    fn cmd_w_and_cmd_shift_t(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(|cx| crate::keymap::bind(&Keymap::default(), cx));
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("main.rs");
        fs::write(&file, "fn main() {}\n").unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let file = workspace.root().join("main.rs");

        let (root, cx) = cx.add_window_view(|window, cx| {
            KilatWindow::new(
                MainWindowInit {
                    workspace: Some(workspace),
                    files: vec![file.clone()],
                    settings: Settings::default(),
                    drafts: None,
                    started: Instant::now(),
                },
                window,
                cx,
            )
        });
        cx.run_until_parked();
        let open_count = |cx: &mut gpui_kit::VisualTestContext| {
            root.read_with(cx, |root, cx| {
                root.editor_pane
                    .read(cx)
                    .active_document()
                    .map(|doc| doc.path.clone())
            })
        };
        assert_eq!(open_count(cx), Some(file.clone()));

        cx.simulate_keystrokes("cmd-w");
        cx.run_until_parked();
        assert_eq!(open_count(cx), None);

        cx.simulate_keystrokes("cmd-shift-t");
        cx.run_until_parked();
        assert_eq!(open_count(cx), Some(file));
    }

    /// AC T7: Cmd+S menyimpan; menutup tab dirty meminta konfirmasi.
    #[gpui_kit::test]
    fn cmd_s_saves_and_dirty_close_prompts(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(|cx| crate::keymap::bind(&Keymap::default(), cx));
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("a.txt"), "isi\n").unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let file = workspace.root().join("a.txt");

        let (root, vcx) = cx.add_window_view(|window, cx| {
            KilatWindow::new(
                MainWindowInit {
                    workspace: Some(workspace),
                    files: vec![file.clone()],
                    settings: Settings::default(),
                    drafts: None,
                    started: Instant::now(),
                },
                window,
                cx,
            )
        });
        vcx.run_until_parked();
        let dirty = |vcx: &mut gpui_kit::VisualTestContext| {
            root.read_with(vcx, |root, cx| {
                root.editor_pane
                    .read(cx)
                    .active_document()
                    .map(|doc| doc.dirty)
            })
        };

        vcx.simulate_input("baru ");
        vcx.run_until_parked();
        assert_eq!(dirty(vcx), Some(true));
        vcx.simulate_keystrokes("cmd-s");
        vcx.run_until_parked();
        assert_eq!(dirty(vcx), Some(false));
        assert_eq!(fs::read_to_string(&file).unwrap(), "baru isi\n");

        vcx.simulate_input("lagi ");
        vcx.run_until_parked();
        vcx.simulate_keystrokes("cmd-w");
        vcx.run_until_parked();
        assert!(
            vcx.has_pending_prompt(),
            "tab dirty harus meminta konfirmasi"
        );
        vcx.simulate_prompt_answer("Batal");
        vcx.run_until_parked();
        assert_eq!(dirty(vcx), Some(true), "Batal: tab tetap terbuka");

        vcx.simulate_keystrokes("cmd-w");
        vcx.run_until_parked();
        vcx.simulate_prompt_answer("Jangan Simpan");
        vcx.run_until_parked();
        assert_eq!(dirty(vcx), None, "tab ditutup tanpa menyimpan");
        assert_eq!(fs::read_to_string(&file).unwrap(), "baru isi\n");
    }

    /// T3b: file baru dibuka sebagai tab; rename memindahkan tab yang terbuka.
    #[gpui_kit::test]
    fn tree_new_file_and_rename_follow_tabs(cx: &mut TestAppContext) {
        use crate::file_tree::NameOp;

        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let root_dir = workspace.root().to_path_buf();

        let (root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                workspace: Some(workspace),
                files: Vec::new(),
                settings: Settings::default(),
                drafts: None,
                started: Instant::now(),
            },
        );
        vcx.run_until_parked();
        let tree = root.read_with(vcx, |root, _| root.file_tree.clone());
        let active = |vcx: &mut gpui_kit::VisualTestContext| {
            root.read_with(vcx, |root, cx| {
                root.editor_pane
                    .read(cx)
                    .active_document()
                    .map(|doc| doc.path.clone())
            })
        };

        let src = root_dir.join("src");
        tree.update_in(vcx, |tree, window, cx| {
            tree.apply_name_op(NameOp::NewFile { dir: src.clone() }, "baru.rs", window, cx)
        });
        vcx.run_until_parked();
        let created = src.join("baru.rs");
        assert!(created.is_file());
        assert_eq!(active(vcx), Some(created.clone()));

        // Nama tidak valid: tidak ada yang berubah.
        tree.update_in(vcx, |tree, window, cx| {
            tree.apply_name_op(
                NameOp::NewFile { dir: src.clone() },
                "../luar.rs",
                window,
                cx,
            )
        });
        vcx.run_until_parked();
        assert!(!root_dir.join("luar.rs").exists());

        tree.update_in(vcx, |tree, window, cx| {
            tree.apply_name_op(
                NameOp::Rename {
                    path: created.clone(),
                },
                "lama.rs",
                window,
                cx,
            )
        });
        vcx.run_until_parked();
        let renamed = src.join("lama.rs");
        assert!(renamed.is_file() && !created.exists());
        assert_eq!(active(vcx), Some(renamed.clone()));
        tree.read_with(vcx, |tree, _| {
            assert_eq!(tree.selected.as_deref(), Some(renamed.as_path()));
        });

        // Rename folder: tab di dalamnya ikut pindah.
        tree.update_in(vcx, |tree, window, cx| {
            tree.apply_name_op(NameOp::Rename { path: src.clone() }, "lib", window, cx)
        });
        vcx.run_until_parked();
        assert_eq!(active(vcx), Some(root_dir.join("lib/lama.rs")));
    }
}
