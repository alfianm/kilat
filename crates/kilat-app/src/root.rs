//! Window utama: sidebar di kiri dan area editor di kanan, masing-masing dengan
//! bagian baris atasnya.

use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use gpui_kit::component::{
    ActiveTheme as _, Theme, TitleBar, WindowExt as _,
    button::Button,
    h_flex, h_resizable,
    input::{Input, InputState},
    resizable_panel, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_config::{ConfigDir, DraftStore, Settings};
use kilat_editor::{CursorPosition, EditorOptions};
use kilat_workspace::{FileIndex, Workspace, WorkspaceWatcher};

use crate::{
    CloseTab, Find, FindInProject, FindReplace, GoToLine, NewFile, NextTab, OpenSettings,
    PreviousTab, QuickOpenFile, ReopenClosedTab, Save, SaveAll, ToggleSidebar, ZoomIn, ZoomOut,
    ZoomReset,
    editor_pane::{EditorPane, EditorPaneEvent, PaneConfig},
    file_tree::{FileTreeEvent, FileTreeView},
    project_search::{ProjectSearch, ProjectSearchEvent},
    quick_open::{QuickOpen, QuickOpenEvent},
    top_bar::{self, Page},
};

const SIDEBAR_WIDTH: f32 = 272.;
/// Sisa minimum untuk kode: sidebar yang lebar mengalah saat window sempit.
const MIN_PAGE_WIDTH: f32 = 360.;
const SETTINGS_POLL: Duration = Duration::from_secs(1);
const MIN_FONT_SIZE: f32 = 8.;
const MAX_FONT_SIZE: f32 = 40.;

/// `"12"` → baris 12 kolom 1; `"12:5"` → baris 12 kolom 5 (input 1-based,
/// hasil 0-based). `None` untuk input tidak valid.
pub fn parse_line_column(text: &str) -> Option<CursorPosition> {
    let mut parts = text.trim().splitn(2, ':');
    let line: u32 = parts.next()?.trim().parse().ok()?;
    let column: u32 = match parts.next() {
        Some(column) => column.trim().parse().ok()?,
        None => 1,
    };
    (line >= 1 && column >= 1).then(|| CursorPosition {
        line: line - 1,
        column: column - 1,
    })
}

/// Penanda perubahan config: mtime + ukuran `settings.toml` dan mtime
/// terbaru di folder `themes/`.
fn settings_stamp(dir: &ConfigDir) -> Option<(SystemTime, u64, Option<SystemTime>)> {
    let meta = std::fs::metadata(dir.settings_path()).ok()?;
    let themes = std::fs::read_dir(dir.root().join("themes"))
        .ok()
        .and_then(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| entry.metadata().ok()?.modified().ok())
                .max()
        });
    Some((meta.modified().ok()?, meta.len(), themes))
}

/// Semua yang dibutuhkan untuk membuka window utama.
pub struct MainWindowInit {
    pub workspace: Option<Workspace>,
    /// File dari command line, dibuka sebagai tab.
    pub files: Vec<PathBuf>,
    pub settings: Settings,
    pub drafts: Option<DraftStore>,
    /// Folder config untuk hot-reload `settings.toml` (dan tema user).
    pub config_dir: Option<ConfigDir>,
    /// Pantau perubahan file workspace (dimatikan di sebagian test GPUI:
    /// scheduler test tidak menerima wake dari thread watcher).
    pub watch_files: bool,
    pub started: Instant,
}

/// Isi sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidebarView {
    Explorer,
    Search,
}

pub struct KilatWindow {
    workspace: Option<Workspace>,
    pub(crate) file_tree: Entity<FileTreeView>,
    project_search: Entity<ProjectSearch>,
    sidebar_view: SidebarView,
    editor_pane: Entity<EditorPane>,
    sidebar_open: bool,
    /// Fokus root: menerima keybinding global saat tidak ada editor aktif.
    focus_handle: FocusHandle,
    _watcher: Option<WorkspaceWatcher>,
    /// Index nama file untuk Cmd+P; `None` selama dibangun.
    file_index: Option<Arc<FileIndex>>,
    /// File dibuat/dihapus sejak index dibangun: bangun ulang saat Cmd+P.
    index_stale: bool,
    index_task: Option<Task<()>>,
    quick_open: Option<Entity<QuickOpen>>,
    quick_open_visible: bool,
    _quick_open_subscription: Option<Subscription>,
    respect_gitignore: bool,
    config_dir: Option<ConfigDir>,
    /// Ukuran font editor dari settings; zoom menambah/mengurangi.
    base_font_size: f32,
    zoom: f32,
    _subscriptions: Vec<Subscription>,
}

pub fn open_main_window(
    init: MainWindowInit,
    cx: &mut App,
) -> Result<(AnyWindowHandle, Entity<KilatWindow>)> {
    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
    // Baris atas digambar sendiri (`top_bar`). Judul tetap diset untuk menu
    // Window dan Mission Control.
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(640.), px(400.))),
        titlebar: Some(TitlebarOptions {
            title: Some(window_title(init.workspace.as_ref()).into()),
            traffic_light_position: Some(top_bar::window_buttons_position()),
            ..TitleBar::title_bar_options()
        }),
        ..TitleBar::window_options()
    };
    let started = init.started;

    let (handle, view) = gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| KilatWindow::new(init, window, cx))
    })?;
    crate::open::register_window(handle, &view, cx);
    tracing::debug!(ms = started.elapsed().as_millis(), "window dibuka");
    cx.activate(true);
    Ok((handle, view))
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
        let respect_gitignore = init.settings.files.respect_gitignore;
        let project_search =
            cx.new(|cx| ProjectSearch::new(init.workspace.clone(), respect_gitignore, window, cx));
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
            cx.subscribe_in(&project_search, window, Self::on_project_search_event),
        ];
        editor_pane.update(cx, |pane, cx| {
            for path in init.files {
                pane.open(path, true, window, cx);
            }
        });

        if let Some(dir) = init.config_dir.clone() {
            Self::watch_settings(dir, window, cx);
        }
        let watcher = init
            .workspace
            .as_ref()
            .filter(|_| init.watch_files)
            .and_then(|workspace| Self::watch_workspace(workspace, window, cx));
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        // Bangun index quick open di background segera setelah window ada.
        let index_root = init.workspace.as_ref().map(|ws| ws.root().to_path_buf());
        if let Some(root) = index_root.clone() {
            cx.defer_in(window, move |this, _, cx| this.rebuild_index(root, cx));
        }
        Self {
            workspace: init.workspace,
            file_tree,
            project_search,
            sidebar_view: SidebarView::Explorer,
            editor_pane,
            sidebar_open: true,
            focus_handle,
            _watcher: watcher,
            file_index: None,
            index_stale: false,
            index_task: None,
            quick_open: None,
            quick_open_visible: false,
            _quick_open_subscription: None,
            respect_gitignore: init.settings.files.respect_gitignore,
            config_dir: init.config_dir.clone(),
            base_font_size: init.settings.editor.font_size,
            zoom: 0.,
            _subscriptions: subscriptions,
        }
    }

    /// Pantau perubahan file workspace; batch path diteruskan ke tree dan
    /// editor di UI thread.
    /// Buka `paths` sebagai tab permanen (dari Finder / Cmd+O).
    pub fn open_files(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_pane.update(cx, |pane, cx| {
            for path in paths {
                pane.open(path, true, window, cx);
            }
        });
    }

    #[cfg(test)]
    pub fn has_workspace(&self) -> bool {
        self.workspace.is_some()
    }

    #[cfg(test)]
    pub fn tab_count(&self, cx: &App) -> usize {
        self.editor_pane.read(cx).tab_count()
    }

    /// Window kosong: tanpa folder dan tanpa tab. Ditutup saat folder dibuka
    /// dari luar supaya tidak tertinggal.
    pub fn is_pristine(&self, cx: &App) -> bool {
        self.workspace.is_none() && self.editor_pane.read(cx).is_empty()
    }

    fn watch_workspace(
        workspace: &Workspace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<WorkspaceWatcher> {
        let (tx, rx) = async_channel::unbounded::<Vec<PathBuf>>();
        let watcher = kilat_workspace::watch(workspace.root(), move |paths| {
            let _ = tx.send_blocking(paths);
        })
        .inspect_err(|err| tracing::warn!("file watcher tidak aktif: {err}"))
        .ok()?;
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(paths) = rx.recv().await {
                let handled = this.update_in(cx, |this, window, cx| {
                    this.on_disk_change(&paths, window, cx)
                });
                if handled.is_err() {
                    break;
                }
            }
        })
        .detach();
        Some(watcher)
    }

    /// Bangun index nama file di background.
    fn rebuild_index(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let respect_gitignore = self.respect_gitignore;
        self.index_stale = false;
        let build = cx.background_executor().spawn(async move {
            let started = std::time::Instant::now();
            let index = FileIndex::build(&root, respect_gitignore);
            (index, started.elapsed())
        });
        self.index_task = Some(cx.spawn(async move |this, cx| {
            let (index, elapsed) = build.await;
            tracing::info!(
                files = index.len(),
                truncated = index.truncated,
                index_ms = elapsed.as_millis(),
                "index quick open siap"
            );
            let index = Arc::new(index);
            let _ = this.update(cx, |this, cx| {
                this.file_index = Some(index.clone());
                if let Some(quick_open) = &this.quick_open {
                    quick_open.update(cx, |quick_open, cx| quick_open.set_index(index, cx));
                }
            });
        }));
    }

    fn go_to_line(&mut self, _: &GoToLine, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor_pane.read(cx).active_document().is_none() {
            return;
        }
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("baris atau baris:kolom"));
        let line_input = input.clone();
        let pane = self.editor_pane.downgrade();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let input = input.clone();
            let pane = pane.clone();
            dialog
                .title("Ke baris")
                .child(Input::new(&input))
                .show_cancel(true)
                .on_ok(move |_, window, cx| {
                    let position = parse_line_column(&input.read(cx).value());
                    // Ditutup di sini, bukan lewat `true` yang mengembalikan
                    // fokus 250 ms kemudian: ketikan berikutnya untuk editor.
                    window.close_dialog(cx);
                    if let Some(position) = position {
                        let _ = pane.update(cx, |pane, cx| pane.go_to(position, window, cx));
                    }
                    false
                })
        });
        // Sesudah dialog dibuka: dialog mengambil fokus.
        line_input.update(cx, |input, cx| input.focus(window, cx));
    }

    fn zoom_in(&mut self, _: &ZoomIn, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom + 1., cx);
    }

    fn zoom_out(&mut self, _: &ZoomOut, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom - 1., cx);
    }

    fn zoom_reset(&mut self, _: &ZoomReset, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(0., cx);
    }

    /// Zoom = ukuran font editor dari settings ± langkah 1 px (8–40 px).
    fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        let size = (self.base_font_size + zoom).clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
        self.zoom = size - self.base_font_size;
        Theme::update(cx, |theme| theme.mono_font_size = px(size));
        cx.notify();
    }

    fn open_settings(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.config_dir.as_ref().map(ConfigDir::settings_path) else {
            return;
        };
        self.editor_pane
            .update(cx, |pane, cx| pane.open(path, true, window, cx));
    }

    fn find_in_project(&mut self, _: &FindInProject, window: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.is_none() {
            return;
        }
        self.sidebar_open = true;
        self.sidebar_view = SidebarView::Search;
        self.project_search
            .update(cx, |search, cx| search.focus(window, cx));
        cx.notify();
    }

    fn on_project_search_event(
        &mut self,
        _: &Entity<ProjectSearch>,
        event: &ProjectSearchEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            ProjectSearchEvent::Open { path, line, column } => {
                let position = CursorPosition {
                    line: *line,
                    column: *column,
                };
                let path = path.clone();
                self.editor_pane
                    .update(cx, |pane, cx| pane.open_at(path, position, window, cx));
            }
        }
    }

    pub(crate) fn active_page(&self, cx: &App) -> Option<Page> {
        let root = self.workspace.as_ref().map(|ws| ws.root());
        let doc = self.editor_pane.read(cx).active_document()?;
        Some(Page::new(doc, root, cx))
    }

    fn render_sidebar(
        &self,
        toggle: Button,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let bar = top_bar::sidebar_bar(self.workspace.as_ref(), toggle, window, cx);
        let root = self.workspace.as_ref().map(|ws| ws.root().to_path_buf());
        let open_files = self
            .editor_pane
            .update(cx, |pane, cx| pane.render_open_files(root, window, cx));
        // File yang dibuka bersama foldernya selesai dimuat sesudah tree tampil.
        // Selama itu tree tidak ditahan, supaya tetap mulai dari baris pertama.
        if !self.editor_pane.read(cx).is_loading() {
            self.file_tree
                .update(cx, |tree, _| tree.start_holding_rows());
        }
        let theme = cx.theme();
        let tab = |id: &'static str, label: &'static str, view: SidebarView, active: bool| {
            div()
                .id(id)
                .px_2()
                .py_1()
                .text_xs()
                .when(active, |el| el.text_color(theme.foreground))
                .when(!active, |el| el.text_color(theme.muted_foreground))
                .hover(|style| style.text_color(theme.foreground))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.sidebar_view = view;
                    cx.notify();
                }))
        };
        let content = match self.sidebar_view {
            SidebarView::Explorer => self.file_tree.clone().into_any_element(),
            SidebarView::Search => self.project_search.clone().into_any_element(),
        };
        v_flex()
            .size_full()
            .bg(theme.sidebar)
            .child(bar)
            .child(
                h_flex()
                    .px_1()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(tab(
                        "sidebar-explorer",
                        "EXPLORER",
                        SidebarView::Explorer,
                        self.sidebar_view == SidebarView::Explorer,
                    ))
                    .child(tab(
                        "sidebar-search",
                        "CARI",
                        SidebarView::Search,
                        self.sidebar_view == SidebarView::Search,
                    )),
            )
            .children(open_files.into_iter().flatten())
            .child(div().flex_1().min_h_0().child(content))
    }

    fn quick_open_file(&mut self, _: &QuickOpenFile, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = self.workspace.as_ref().map(|ws| ws.root().to_path_buf()) else {
            return;
        };
        if self.index_stale {
            self.rebuild_index(root, cx);
        }
        let quick_open = match &self.quick_open {
            Some(quick_open) => quick_open.clone(),
            None => {
                let quick_open = cx.new(|cx| QuickOpen::new(window, cx));
                self._quick_open_subscription =
                    Some(cx.subscribe_in(&quick_open, window, Self::on_quick_open_event));
                self.quick_open = Some(quick_open.clone());
                quick_open
            }
        };
        let index = self.file_index.clone();
        quick_open.update(cx, |quick_open, cx| {
            if let Some(index) = index {
                quick_open.set_index(index, cx);
            }
            quick_open.show(window, cx);
        });
        self.quick_open_visible = true;
        cx.notify();
    }

    fn on_quick_open_event(
        &mut self,
        _: &Entity<QuickOpen>,
        event: &QuickOpenEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.quick_open_visible = false;
        match event {
            QuickOpenEvent::Open(path) => {
                let path = path.clone();
                self.editor_pane
                    .update(cx, |pane, cx| pane.open(path, true, window, cx));
            }
            QuickOpenEvent::Dismissed => {
                let has_doc = self.editor_pane.read(cx).active_document().is_some();
                if has_doc {
                    self.editor_pane
                        .update(cx, |pane, cx| pane.focus_active(window, cx));
                } else {
                    window.focus(&self.focus_handle, cx);
                }
            }
        }
        cx.notify();
    }

    /// File dibuat/dihapus → index quick open basi.
    fn mark_index_stale(&mut self, paths: &[PathBuf]) {
        let (Some(index), Some(workspace)) = (&self.file_index, &self.workspace) else {
            return;
        };
        let stale = paths.iter().any(|path| {
            let relative = workspace.relative(path).to_string_lossy().into_owned();
            index.contains(&relative) != path.is_file()
        });
        self.index_stale |= stale;
    }

    fn on_disk_change(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        tracing::debug!(count = paths.len(), "perubahan di disk");
        self.mark_index_stale(paths);
        self.file_tree
            .update(cx, |tree, cx| tree.on_disk_change(paths, cx));
        self.editor_pane
            .update(cx, |pane, cx| pane.on_disk_change(paths, window, cx));
    }

    /// Polling mtime `settings.toml` dan folder `themes/` tiap detik; kalau
    /// berubah, tema dan font diterapkan ulang tanpa restart.
    fn watch_settings(dir: ConfigDir, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            let mut last = settings_stamp(&dir);
            loop {
                cx.background_executor().timer(SETTINGS_POLL).await;
                let stamp = settings_stamp(&dir);
                if stamp == last {
                    continue;
                }
                last = stamp;
                let reloaded = this.update_in(cx, |this, _, cx| this.reload_settings(&dir, cx));
                if reloaded.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn reload_settings(&mut self, dir: &ConfigDir, cx: &mut Context<Self>) {
        let settings = Settings::load(dir).value;
        crate::theme::apply(&crate::theme::load(&settings, Some(dir)), cx);
        crate::fonts::apply_editor_font(&settings.editor, cx);
        self.editor_pane
            .update(cx, |pane, cx| pane.refresh_theme(cx));
        cx.notify();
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

    fn find(&mut self, _: &Find, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_pane
            .update(cx, |pane, cx| pane.open_find(false, window, cx));
    }

    fn find_replace(&mut self, _: &FindReplace, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_pane
            .update(cx, |pane, cx| pane.open_find(true, window, cx));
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let toggle = top_bar::sidebar_toggle(
            self.sidebar_open,
            cx.listener(|this, _: &ClickEvent, window, cx| {
                this.toggle_sidebar(&ToggleSidebar, window, cx)
            }),
            cx,
        );
        let (sidebar, page_toggle) = if self.sidebar_open {
            let sidebar = self.render_sidebar(toggle, window, cx).into_any_element();
            (Some(sidebar), None)
        } else {
            (None, Some(toggle))
        };
        let page_bar = top_bar::page_bar(
            self.active_page(cx),
            page_toggle,
            cx.listener(|this, _: &ClickEvent, window, cx| this.go_to_line(&GoToLine, window, cx)),
            window,
            cx,
        );
        let max_sidebar_width = window.viewport_size().width - px(MIN_PAGE_WIDTH);
        let theme = cx.theme();

        v_flex()
            .id("kilat-root")
            .relative()
            .key_context("KilatWindow")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(Self::close_tab))
            .on_action(cx.listener(Self::reopen_closed_tab))
            .on_action(cx.listener(Self::new_file))
            .on_action(cx.listener(Self::quick_open_file))
            .on_action(cx.listener(Self::go_to_line))
            .on_action(cx.listener(Self::zoom_in))
            .on_action(cx.listener(Self::zoom_out))
            .on_action(cx.listener(Self::zoom_reset))
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(Self::find_in_project))
            .on_action(cx.listener(Self::find))
            .on_action(cx.listener(Self::find_replace))
            .on_action(cx.listener(Self::save))
            .on_action(cx.listener(Self::save_all))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::previous_tab))
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                h_resizable("kilat-main")
                    .child(
                        resizable_panel()
                            .size(px(SIDEBAR_WIDTH))
                            .size_range(px(160.)..max_sidebar_width.min(px(600.)))
                            .fixed()
                            .visible(self.sidebar_open)
                            .children(sidebar),
                    )
                    .child(
                        resizable_panel().child(
                            v_flex()
                                .size_full()
                                .child(page_bar)
                                .child(div().flex_1().min_h_0().child(self.editor_pane.clone())),
                        ),
                    ),
            )
            .when_some(
                self.quick_open.clone().filter(|_| self.quick_open_visible),
                |root, quick_open| {
                    root.child(
                        div()
                            .absolute()
                            .top(px(56.))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(quick_open),
                    )
                },
            )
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

    use gpui_kit::{
        AppContext as _, Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
        Pixels, Point, TestAppContext, VisualTestContext, component::WindowExt as _, point, px,
        size,
    };
    use kilat_config::{Keymap, Settings};
    use kilat_editor::EditorBackend as _;

    use super::{KilatWindow, MainWindowInit, Page, SidebarView};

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
                    config_dir: None,
                    watch_files: false,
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
                    config_dir: None,
                    watch_files: false,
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
                config_dir: None,
                watch_files: false,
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

    /// AC T22: tombol di judul bagian File membuat folder dan file lewat dialog
    /// yang sama dengan menu konteks, lalu isi file barunya bisa langsung diketik.
    #[gpui_kit::test]
    fn sidebar_buttons_create_folder_and_file(cx: &mut TestAppContext) {
        let (root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        for (button, name) in [("tree-new-folder", "src"), ("tree-new-file", "main.rs")] {
            let bounds = vcx.debug_bounds(button).unwrap();
            vcx.simulate_click(bounds.center(), gpui_kit::Modifiers::none());
            vcx.run_until_parked();
            vcx.simulate_input(name);
            vcx.simulate_keystrokes("enter");
            // Lewati animasi tutup dialog, yang memindahkan fokus di akhirnya.
            vcx.executor()
                .advance_clock(std::time::Duration::from_millis(300));
            vcx.run_until_parked();
        }
        vcx.simulate_input("fn");

        let (path, text) = root.read_with(vcx, |root, cx| {
            let pane = root.editor_pane.read(cx);
            let doc = pane.active_document().unwrap();
            let folder = root.workspace.as_ref().unwrap().root().to_path_buf();
            let path = doc.path.strip_prefix(folder).unwrap().to_path_buf();
            (path, doc.backend.text(cx))
        });
        assert_eq!(path, std::path::Path::new("src/main.rs"));
        assert_eq!(text, "fn");
    }

    /// AC T22: "File Baru…", pilihan pertama di menu konteks, tetap bekerja.
    #[gpui_kit::test]
    fn context_menu_still_creates_files(cx: &mut TestAppContext) {
        use gpui_kit::{Modifiers, MouseButton};

        let (_root, vcx, _backend, tmp) = editor_window(cx, "a.txt", "");
        let row = vcx.debug_bounds("tree-row-0").unwrap().center();
        vcx.simulate_mouse_down(row, MouseButton::Right, Modifiers::none());
        vcx.simulate_mouse_up(row, MouseButton::Right, Modifiers::none());
        vcx.run_until_parked();
        vcx.simulate_keystrokes("down enter");
        vcx.run_until_parked();
        vcx.simulate_input("b.txt");
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        assert!(tmp.path().join("b.txt").is_file());
    }

    /// T22: setelah dialog nama dibatalkan, ketikan kembali masuk ke editor.
    #[gpui_kit::test]
    fn cancelled_name_dialog_returns_focus_to_the_editor(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "");
        vcx.simulate_keystrokes("cmd-n");
        vcx.run_until_parked();
        vcx.simulate_input("batal");
        vcx.simulate_keystrokes("escape");
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        vcx.run_until_parked();
        vcx.simulate_input("x");
        assert_eq!(text_of(vcx, &backend), "x");
    }

    /// AC T9: mengganti tema/warna kurung di `settings.toml` berlaku tanpa
    /// restart.
    #[gpui_kit::test]
    fn settings_change_applies_without_restart(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let dir = kilat_config::ConfigDir::new(tmp.path().join("config"));
        let settings = Settings::load(&dir).value;
        cx.update(|cx| crate::theme::apply(&crate::theme::load(&settings, Some(&dir)), cx));

        let (_root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                workspace: None,
                files: Vec::new(),
                settings,
                drafts: None,
                config_dir: Some(dir.clone()),
                watch_files: false,
                started: Instant::now(),
            },
        );
        vcx.run_until_parked();
        let brackets = |vcx: &mut gpui_kit::VisualTestContext| {
            vcx.update(|_, cx| {
                cx.global::<crate::theme::KilatTheme>()
                    .0
                    .brackets
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(brackets(vcx), ["#FFD700", "#DA70D6", "#179FFF"]);

        // Beri jeda supaya mtime pasti berubah, lalu ubah settings.
        std::thread::sleep(std::time::Duration::from_millis(20));
        let text = fs::read_to_string(dir.settings_path()).unwrap().replace(
            "bracket_colors = [\"#FFD700\", \"#DA70D6\", \"#179FFF\"]",
            "bracket_colors = [\"#111111\", \"#222222\", \"#333333\"]",
        );
        fs::write(dir.settings_path(), text).unwrap();
        vcx.executor()
            .advance_clock(std::time::Duration::from_secs(2));
        vcx.run_until_parked();
        assert_eq!(brackets(vcx), ["#111111", "#222222", "#333333"]);
    }

    /// Cmd+F saat editor fokus membuka find bar Kilat, bukan panel Search
    /// bawaan gpui-component (override konteks `Input`).
    #[gpui_kit::test]
    fn cmd_f_opens_kilat_find_bar(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(|cx| {
            crate::find_bar::bind_keys(cx);
            crate::keymap::bind(&Keymap::default(), cx);
        });
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("a.txt"), "halo dunia\n").unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let file = workspace.root().join("a.txt");
        let (root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                workspace: Some(workspace),
                files: vec![file],
                settings: Settings::default(),
                drafts: None,
                config_dir: None,
                watch_files: false,
                started: Instant::now(),
            },
        );
        vcx.run_until_parked();
        vcx.simulate_keystrokes("cmd-f");
        vcx.run_until_parked();
        let visible = root.read_with(vcx, |root, cx| root.editor_pane.read(cx).find_visible());
        assert!(visible);
        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        let visible = root.read_with(vcx, |root, cx| root.editor_pane.read(cx).find_visible());
        assert!(!visible, "Esc menutup find bar");
    }

    /// AC T11 end-to-end: file diubah dari luar (seperti dari terminal) →
    /// buffer bersih dimuat ulang < 200 ms lewat watcher FSEvents sungguhan.
    #[gpui_kit::test]
    fn external_edit_reloads_clean_buffer_quickly(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.executor().allow_parking();
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("t.txt"), "awal\n").unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let file = workspace.root().join("t.txt");
        let (root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                workspace: Some(workspace),
                files: vec![file.clone()],
                settings: Settings::default(),
                drafts: None,
                config_dir: None,
                watch_files: true,
                started: Instant::now(),
            },
        );
        vcx.run_until_parked();
        // Beri FSEvents waktu untuk mulai.
        std::thread::sleep(std::time::Duration::from_millis(300));
        vcx.run_until_parked();

        let written = std::time::Instant::now();
        fs::write(&file, "dari terminal\n").unwrap();
        let mut reloaded = None;
        while written.elapsed() < std::time::Duration::from_secs(3) {
            std::thread::sleep(std::time::Duration::from_millis(2));
            vcx.run_until_parked();
            let text = root.read_with(vcx, |root, cx| {
                root.editor_pane
                    .read(cx)
                    .active_document()
                    .map(|doc| doc.backend.text(cx))
            });
            if text.as_deref() == Some("dari terminal\n") {
                reloaded = Some(written.elapsed());
                break;
            }
        }
        let elapsed = reloaded.expect("buffer dimuat ulang");
        println!("reload setelah perubahan luar: {elapsed:?}");
        assert!(
            elapsed < std::time::Duration::from_millis(200),
            "{elapsed:?}"
        );
    }

    /// AC T12: Cmd+P, ketik `usrctrl`, `UserController.php` di 5 teratas,
    /// Enter membukanya; panah memindah pilihan; Esc menutup.
    #[gpui_kit::test]
    fn cmd_p_quick_open_finds_user_controller(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(|cx| {
            crate::quick_open::bind_keys(cx);
            crate::keymap::bind(&Keymap::default(), cx);
        });
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/sample-project");
        let workspace = Workspace::open(&fixture, true).unwrap();
        let (root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                workspace: Some(workspace),
                files: Vec::new(),
                settings: Settings::default(),
                drafts: None,
                config_dir: None,
                watch_files: false,
                started: Instant::now(),
            },
        );
        vcx.run_until_parked();
        assert!(
            root.read_with(vcx, |root, _| root.file_index.is_some()),
            "index dibangun"
        );

        vcx.simulate_keystrokes("cmd-p");
        vcx.run_until_parked();
        vcx.simulate_input("usrctrl");
        vcx.run_until_parked();
        let quick_open = root.read_with(vcx, |root, _| root.quick_open.clone().unwrap());
        let top: Vec<String> = quick_open.read_with(vcx, |qo, _| {
            qo.results()
                .iter()
                .take(5)
                .map(|m| m.path.clone())
                .collect()
        });
        assert!(
            top.iter().any(|path| path.ends_with("UserController.php")),
            "{top:?}"
        );

        vcx.simulate_keystrokes("down");
        vcx.simulate_keystrokes("up");
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        let opened = root.read_with(vcx, |root, cx| {
            root.editor_pane
                .read(cx)
                .active_document()
                .map(|doc| doc.path.clone())
        });
        assert!(
            opened.is_some_and(|path| path.ends_with("UserController.php")),
            "file terbuka"
        );
        assert!(!root.read_with(vcx, |root, _| root.quick_open_visible));

        vcx.simulate_keystrokes("cmd-p");
        vcx.run_until_parked();
        assert!(root.read_with(vcx, |root, _| root.quick_open_visible));
        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        assert!(!root.read_with(vcx, |root, _| root.quick_open_visible));
    }

    /// AC T13: Cmd+Shift+F, hasil mengalir, `.gitignore` dihormati, klik hasil
    /// membuka file di baris dan kolom yang tepat.
    #[gpui_kit::test]
    fn find_in_project_opens_result_at_line_and_column(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(|cx| crate::keymap::bind(&Keymap::default(), cx));
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join(".gitignore"), "build/\n").unwrap();
        fs::create_dir_all(tmp.path().join("build")).unwrap();
        fs::write(tmp.path().join("build/out.js"), "needle\n").unwrap();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        fs::write(
            tmp.path().join("src/a.rs"),
            "fn a() {}\n\n    let x = needle();\n",
        )
        .unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let target = workspace.root().join("src/a.rs");
        let (root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                workspace: Some(workspace),
                files: Vec::new(),
                settings: Settings::default(),
                drafts: None,
                config_dir: None,
                watch_files: false,
                started: Instant::now(),
            },
        );
        vcx.run_until_parked();
        vcx.simulate_keystrokes("cmd-shift-f");
        vcx.run_until_parked();
        assert!(root.read_with(vcx, |root, _| root.sidebar_view
            == super::SidebarView::Search));

        vcx.simulate_input("needle");
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        vcx.run_until_parked();
        let search = root.read_with(vcx, |root, _| root.project_search.clone());
        let found: Vec<_> = search.read_with(vcx, |search, _| {
            search
                .files()
                .iter()
                .map(|file| file.path.clone())
                .collect()
        });
        assert_eq!(found, vec![target.clone()], "build/ di-ignore");

        // Baris 0 = judul file, baris 1 = hasil pertama.
        search.update(vcx, |search, cx| search.open_row(1, cx));
        vcx.run_until_parked();
        let (path, cursor) = root.read_with(vcx, |root, cx| {
            let doc = root.editor_pane.read(cx).active_document().unwrap();
            (doc.path.clone(), doc.backend.cursor(cx))
        });
        assert_eq!(path, target);
        assert_eq!(
            cursor,
            kilat_editor::CursorPosition {
                line: 2,
                column: 12
            }
        );
    }

    /// Window dengan satu file terbuka dan keymap default; kursor di `cursor`.
    fn editor_window<'a>(
        cx: &'a mut TestAppContext,
        name: &str,
        text: &str,
    ) -> (
        gpui_kit::Entity<KilatWindow>,
        &'a mut gpui_kit::VisualTestContext,
        kilat_editor::CodeEditorBackend,
        tempfile::TempDir,
    ) {
        cx.update(gpui_kit::init);
        cx.update(|cx| crate::keymap::bind(&Keymap::default(), cx));
        let tmp = tempfile::tempdir().unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let file = workspace.root().join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, text).unwrap();
        let (root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                workspace: Some(workspace),
                files: vec![file],
                settings: Settings::default(),
                drafts: None,
                config_dir: None,
                watch_files: false,
                started: Instant::now(),
            },
        );
        vcx.run_until_parked();
        let backend = root.read_with(vcx, |root, cx| {
            root.editor_pane
                .read(cx)
                .active_document()
                .unwrap()
                .backend
                .clone()
        });
        (root, vcx, backend, tmp)
    }

    fn text_of(
        vcx: &mut gpui_kit::VisualTestContext,
        backend: &kilat_editor::CodeEditorBackend,
    ) -> String {
        vcx.update(|_, cx| backend.text(cx))
    }

    fn place(
        vcx: &mut gpui_kit::VisualTestContext,
        backend: &kilat_editor::CodeEditorBackend,
        range: std::ops::Range<usize>,
    ) {
        vcx.update(|window, cx| backend.select_range(range, window, cx));
    }

    /// AC T14: Cmd+D memilih kata lalu menambah kursor di kemunculan berikut;
    /// mengetik mengganti semua seleksi.
    #[gpui_kit::test]
    fn cmd_d_adds_next_occurrence(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "foo bar foo baz foo");
        place(vcx, &backend, 1..1);
        vcx.simulate_keystrokes("cmd-d");
        assert_eq!(vcx.update(|_, cx| backend.selection(cx)), 0..3);
        vcx.simulate_keystrokes("cmd-d");
        vcx.simulate_input("x");
        assert_eq!(text_of(vcx, &backend), "x bar x baz foo");
    }

    /// AC T14: Esc kembali ke satu kursor.
    #[gpui_kit::test]
    fn escape_returns_to_single_cursor(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "foo foo foo");
        place(vcx, &backend, 0..0);
        vcx.simulate_keystrokes("cmd-d cmd-d cmd-d");
        vcx.simulate_keystrokes("escape");
        vcx.simulate_input("y");
        let text = text_of(vcx, &backend);
        assert_eq!(text.matches('y').count(), 1, "{text}");
        assert_eq!(text.matches("foo").count(), 2, "{text}");
    }

    /// AC T14: Cmd+/ toggle komentar sesuai bahasa.
    #[gpui_kit::test]
    fn cmd_slash_toggles_comment(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) =
            editor_window(cx, "a.rs", "fn a() {\n    let x = 1;\n}\n");
        place(vcx, &backend, 14..14);
        vcx.simulate_keystrokes("cmd-/");
        assert_eq!(text_of(vcx, &backend), "fn a() {\n    // let x = 1;\n}\n");
        vcx.simulate_keystrokes("cmd-/");
        assert_eq!(text_of(vcx, &backend), "fn a() {\n    let x = 1;\n}\n");
    }

    #[gpui_kit::test]
    fn cmd_slash_uses_block_comment_for_html(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.html", "<p>x</p>\n");
        place(vcx, &backend, 2..2);
        vcx.simulate_keystrokes("cmd-/");
        assert_eq!(text_of(vcx, &backend), "<!-- <p>x</p> -->\n");
    }

    /// AC T14: Cmd+Shift+D duplikat baris.
    #[gpui_kit::test]
    fn cmd_shift_d_duplicates_line(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "satu\ndua\n");
        place(vcx, &backend, 6..6);
        vcx.simulate_keystrokes("cmd-shift-d");
        assert_eq!(text_of(vcx, &backend), "satu\ndua\ndua\n");
        assert_eq!(vcx.update(|_, cx| backend.selection(cx)), 10..10);
    }

    /// AC T14: Option+↑/↓ memindah baris.
    #[gpui_kit::test]
    fn alt_up_down_moves_lines(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "1\n2\n3");
        place(vcx, &backend, 2..2);
        vcx.simulate_keystrokes("alt-down");
        assert_eq!(text_of(vcx, &backend), "1\n3\n2");
        vcx.simulate_keystrokes("alt-up alt-up");
        assert_eq!(text_of(vcx, &backend), "2\n1\n3");
        // Undo mengembalikan satu langkah.
        vcx.simulate_keystrokes("cmd-z");
        assert_eq!(text_of(vcx, &backend), "1\n2\n3");
    }

    /// AC T14: auto-indent mengikuti baris sebelumnya dan membuka blok.
    #[gpui_kit::test]
    fn enter_auto_indents(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.rs", "fn a() {\n    let x = 1;\n");
        place(vcx, &backend, 8..8);
        vcx.simulate_keystrokes("enter");
        let text = text_of(vcx, &backend);
        assert!(text.starts_with("fn a() {\n    "), "{text:?}");
        let end = text.find("let x").unwrap() + "let x = 1;".len();
        place(vcx, &backend, end..end);
        vcx.simulate_keystrokes("enter");
        vcx.simulate_input("y");
        let text = text_of(vcx, &backend);
        assert!(text.contains("let x = 1;\n    y"), "{text:?}");
    }

    /// Option+Z toggle soft wrap per buffer.
    #[gpui_kit::test]
    fn alt_z_toggles_soft_wrap(cx: &mut TestAppContext) {
        let (root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "x");
        let wrap = |vcx: &mut gpui_kit::VisualTestContext| {
            root.read_with(vcx, |root, cx| root.editor_pane.read(cx).active_soft_wrap())
        };
        assert_eq!(wrap(vcx), Some(false));
        vcx.simulate_keystrokes("alt-z");
        assert_eq!(wrap(vcx), Some(true));
    }

    #[test]
    fn parse_line_column_inputs() {
        use super::parse_line_column;
        use kilat_editor::CursorPosition;
        assert_eq!(
            parse_line_column("12"),
            Some(CursorPosition {
                line: 11,
                column: 0
            })
        );
        assert_eq!(
            parse_line_column(" 3:7 "),
            Some(CursorPosition { line: 2, column: 6 })
        );
        assert_eq!(parse_line_column("0"), None);
        assert_eq!(parse_line_column("abc"), None);
        assert_eq!(parse_line_column("2:"), None);
    }

    /// T14b: Cmd+= / Cmd+- / Cmd+0 mengubah ukuran font editor.
    #[gpui_kit::test]
    fn zoom_changes_editor_font(cx: &mut TestAppContext) {
        let (_root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "x");
        let size = |vcx: &mut gpui_kit::VisualTestContext| {
            vcx.update(|_, cx| {
                f32::from(gpui_kit::component::ActiveTheme::theme(cx).mono_font_size)
            })
        };
        vcx.simulate_keystrokes("cmd-=");
        assert_eq!(size(vcx), 14.);
        vcx.simulate_keystrokes("cmd-- cmd--");
        assert_eq!(size(vcx), 12.);
        vcx.simulate_keystrokes("cmd-0");
        assert_eq!(size(vcx), 13.);
    }

    /// Tombol ikon di baris atas membuka/menutup sidebar (selain Cmd+B).
    #[gpui_kit::test]
    fn top_bar_button_toggles_sidebar(cx: &mut TestAppContext) {
        let (root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "x");
        let click_toggle = |vcx: &mut gpui_kit::VisualTestContext| {
            let bounds = vcx
                .debug_bounds("sidebar-toggle")
                .expect("tombol sidebar dirender");
            vcx.simulate_click(bounds.center(), gpui_kit::Modifiers::none());
            vcx.run_until_parked();
        };
        let open = |vcx: &mut gpui_kit::VisualTestContext| {
            root.read_with(vcx, |root, _| root.sidebar_open)
        };
        assert!(open(vcx));
        click_toggle(vcx);
        assert!(!open(vcx));
        click_toggle(vcx);
        assert!(open(vcx));
        vcx.simulate_keystrokes("cmd-b");
        assert!(!open(vcx));
    }

    /// T14b: Ke baris memindahkan kursor.
    #[gpui_kit::test]
    fn go_to_moves_cursor(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "a\nb\ncdef\n");
        let position = super::parse_line_column("3:3").unwrap();
        root.update_in(vcx, |root, window, cx| {
            root.editor_pane
                .update(cx, |pane, cx| pane.go_to(position, window, cx))
        });
        assert_eq!(
            vcx.update(|_, cx| backend.cursor(cx)),
            kilat_editor::CursorPosition { line: 2, column: 2 }
        );
    }

    /// AC T23: Ke Baris langsung menerima ketikan, lewat Cmd+G maupun klik
    /// posisi kursor; sesudah Enter, ketikan masuk ke editor di posisi itu.
    #[gpui_kit::test]
    fn go_to_line_takes_typing_then_returns_it_to_the_editor(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "a\nb\ncdef\n");
        let finish_closing = |vcx: &mut VisualTestContext| {
            vcx.executor()
                .advance_clock(std::time::Duration::from_millis(300));
            vcx.run_until_parked();
        };
        vcx.simulate_keystrokes("cmd-g");
        vcx.simulate_input("3:3");
        vcx.simulate_keystrokes("enter");
        vcx.simulate_input("X");
        assert_eq!(text_of(vcx, &backend), "a\nb\ncdXef\n");
        finish_closing(vcx);

        // Dari kolom Cari di project: setelah animasi tutup dialog, fokusnya
        // tidak kembali ke kolom itu.
        vcx.simulate_keystrokes("cmd-shift-f");
        let position = vcx.debug_bounds("Baris 3, kolom 4").unwrap();
        vcx.simulate_click(position.center(), Modifiers::none());
        vcx.simulate_input("1");
        vcx.simulate_keystrokes("enter");
        finish_closing(vcx);
        vcx.simulate_input("Z");
        assert_eq!(text_of(vcx, &backend), "Za\nb\ncdXef\n");
    }

    /// AC T23: keterangan file aktif di baris atas; posisinya mengikuti kursor.
    #[gpui_kit::test]
    fn top_bar_describes_the_active_file(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "src/a.rs", "fn a() {}\nfn b() {}\n");
        let page = |vcx: &mut VisualTestContext| {
            root.read_with(vcx, |root, cx| root.active_page(cx))
                .unwrap()
        };
        let mut expected = Page {
            mark: "&",
            name: "a.rs".into(),
            preview: false,
            dirty: false,
            folder: "src".into(),
            position: "Baris 1, kolom 1".into(),
            language: "Rust".into(),
        };
        assert_eq!(page(vcx), expected);
        assert!(vcx.debug_bounds("Baris 1, kolom 1").is_some());
        assert!(vcx.debug_bounds("page-dirty").is_none());

        vcx.simulate_keystrokes("down right right");
        assert!(vcx.debug_bounds("Baris 2, kolom 3").is_some());
        assert!(vcx.debug_bounds("Baris 1, kolom 1").is_none());

        vcx.simulate_input("x");
        vcx.update(|_, cx| backend.set_read_only(true, cx));
        expected.dirty = true;
        expected.position = "Baris 2, kolom 4".into();
        expected.language = "Rust, hanya baca".into();
        assert_eq!(page(vcx), expected);
        assert!(vcx.debug_bounds("page-dirty").is_some());
    }

    /// Tekan di `from` sebagai klik ke-`click_count`, geser `by` px, lalu lepas.
    fn drag(vcx: &mut VisualTestContext, from: Point<Pixels>, by: f32, click_count: usize) {
        vcx.simulate_event(MouseDownEvent {
            position: from,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count,
            first_mouse: false,
        });
        for step in [by / 2., by] {
            let to = from + point(px(step), px(0.));
            vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        }
        let to = from + point(px(by), px(0.));
        vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    }

    /// AC T23: baris atas memindahkan window. Window uji tidak bisa dipindahkan:
    /// permintaannya selalu panic, dan itulah yang diperiksa.
    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    fn dragging_the_sidebar_bar_moves_the_window(cx: &mut TestAppContext) {
        let (_root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        let folder = vcx.debug_bounds("folder-name").unwrap();
        drag(vcx, folder.center(), 6., 1);
    }

    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    fn dragging_the_page_bar_moves_the_window(cx: &mut TestAppContext) {
        let (_root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        let folder = vcx.debug_bounds("page-folder").unwrap();
        drag(vcx, folder.center(), 6., 1);
    }

    #[gpui_kit::test]
    fn pressing_top_bar_buttons_does_not_move_the_window(cx: &mut TestAppContext) {
        let (_root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        for button in ["sidebar-toggle", "Baris 1, kolom 1"] {
            let button = vcx.debug_bounds(button).unwrap();
            drag(vcx, button.center(), 6., 1);
        }
    }

    /// AC T23: sesudah klik pertama tombolnya pindah atau tertutup dialog. Klik
    /// kedua di titik itu tidak sampai ke baris atas maupun latar dialog.
    #[gpui_kit::test]
    fn double_click_on_a_top_bar_button_counts_once(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "a\nb\nc\n");
        for open in [false, true] {
            let toggle = vcx.debug_bounds("sidebar-toggle").unwrap().center();
            vcx.simulate_click(toggle, Modifiers::none());
            drag(vcx, toggle, 6., 2);
            assert_eq!(root.read_with(vcx, |root, _| root.sidebar_open), open);
        }
        let position = vcx.debug_bounds("Baris 1, kolom 1").unwrap().center();
        vcx.simulate_click(position, Modifiers::none());
        drag(vcx, position, 6., 2);
        vcx.simulate_input("3");
        vcx.simulate_keystrokes("enter");
        vcx.simulate_input("X");
        assert_eq!(text_of(vcx, &backend), "a\nb\nXc\n");
    }

    /// Klik ganda di area kosong tetap diteruskan, juga sesudah tombol dipakai.
    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    fn double_click_on_the_page_bar_reaches_the_window(cx: &mut TestAppContext) {
        let (_root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        for element in ["sidebar-toggle", "page-folder"] {
            let element = vcx.debug_bounds(element).unwrap();
            vcx.simulate_click(element.center(), Modifiers::none());
        }
        let folder = vcx.debug_bounds("page-folder").unwrap();
        drag(vcx, folder.center(), 6., 2);
    }

    /// AC T23: tombol window (berakhir di 76 px) tidak tertutup, dan di layar
    /// penuh tempatnya tidak disisakan.
    #[gpui_kit::test]
    fn top_bar_makes_room_for_the_window_buttons(cx: &mut TestAppContext) {
        let (_root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        let left = |vcx: &mut VisualTestContext, element: &'static str| {
            vcx.debug_bounds(element).unwrap().left()
        };
        assert_eq!(left(vcx, "folder-name"), px(92.));
        vcx.simulate_keystrokes("cmd-b");
        assert!(vcx.debug_bounds("folder-name").is_none());
        let toggle = vcx.debug_bounds("sidebar-toggle").unwrap();
        assert_eq!(toggle.left(), px(90.));
        assert!(left(vcx, "page-name") > toggle.right());

        vcx.update(|window, _| window.toggle_fullscreen());
        vcx.simulate_resize(size(px(1920.), px(1080.)));
        assert_eq!(left(vcx, "sidebar-toggle"), px(8.));
        vcx.simulate_keystrokes("cmd-b");
        assert_eq!(left(vcx, "folder-name"), px(16.));
    }

    /// AC T23: saat nama file makin panjang di lebar 640 px, bahasa hilang
    /// dulu, lalu posisi kursor, dan baru sesudah itu namanya terpotong.
    #[gpui_kit::test]
    fn narrow_top_bar_drops_details_before_cutting_the_name(cx: &mut TestAppContext) {
        let (root, vcx, _backend, tmp) = editor_window(cx, "a", "");
        let mut stages = Vec::new();
        for length in 1..=32 {
            let file = tmp.path().join("n".repeat(length));
            fs::write(&file, "").unwrap();
            root.update_in(vcx, |root, window, cx| {
                root.open_files(vec![file], window, cx)
            });
            vcx.run_until_parked();
            vcx.simulate_resize(size(px(1600.), px(400.)));
            let full_width = vcx.debug_bounds("page-name").unwrap().size.width;
            vcx.simulate_resize(size(px(640.), px(400.)));
            let width = vcx.debug_bounds("page-name").unwrap().size.width;
            let bottom = vcx.debug_bounds("page-details").unwrap().bottom();
            let mut shown = |element| vcx.debug_bounds(element).unwrap().top() < bottom;
            stages.push((
                shown("page-language"),
                shown("Baris 1, kolom 1"),
                width == full_width,
            ));
        }
        stages.dedup();
        assert_eq!(
            stages,
            [
                (true, true, true),
                (false, true, true),
                (false, false, true),
                (false, false, false),
            ]
        );
    }

    /// AC T23: lebar sidebar 272 px, bisa digeser, dan tidak ikut berubah saat
    /// window diubah ukurannya.
    #[gpui_kit::test]
    fn sidebar_keeps_its_width_when_the_window_is_resized(cx: &mut TestAppContext) {
        let (_root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        let width_at = |vcx: &mut VisualTestContext, window_width: f32| {
            vcx.simulate_resize(size(px(window_width), px(800.)));
            // Tombolnya 8 px dari tepi kanan sidebar.
            vcx.debug_bounds("sidebar-toggle").unwrap().right() + px(8.)
        };
        for window_width in [1280., 640., 1920.] {
            assert_eq!(width_at(vcx, window_width), px(272.));
        }
        drag(vcx, point(px(272.), px(400.)), 60., 1);
        assert_eq!(width_at(vcx, 1280.), px(332.));
        // Kode selalu mendapat 360 px; sidebar kembali selebar tadi sesudahnya.
        assert_eq!(width_at(vcx, 640.), px(280.));
        assert_eq!(width_at(vcx, 1920.), px(332.));
    }

    /// Window 1280 × 800 untuk project berisi `names`; belum ada yang terbuka.
    fn project_window<'a>(
        cx: &'a mut TestAppContext,
        names: &[&str],
    ) -> (
        Entity<KilatWindow>,
        &'a mut VisualTestContext,
        tempfile::TempDir,
    ) {
        started_with(cx, names, &[])
    }

    /// Seperti [`project_window`], tetapi `files` ditulis di command line.
    fn started_with<'a>(
        cx: &'a mut TestAppContext,
        names: &[&str],
        files: &[&str],
    ) -> (
        Entity<KilatWindow>,
        &'a mut VisualTestContext,
        tempfile::TempDir,
    ) {
        cx.update(gpui_kit::init);
        cx.update(|cx| crate::keymap::bind(&Keymap::default(), cx));
        let tmp = tempfile::tempdir().unwrap();
        for name in names {
            let file = tmp.path().join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "needle\n").unwrap();
        }
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let (root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                files: files
                    .iter()
                    .map(|file| workspace.root().join(file))
                    .collect(),
                workspace: Some(workspace),
                settings: Settings::default(),
                drafts: None,
                config_dir: None,
                watch_files: false,
                started: Instant::now(),
            },
        );
        vcx.simulate_resize(size(px(1280.), px(800.)));
        vcx.run_until_parked();
        (root, vcx, tmp)
    }

    /// Buka satu per satu, supaya urutannya sama dengan `names`.
    fn open_in_order(root: &Entity<KilatWindow>, vcx: &mut VisualTestContext, names: &[&str]) {
        for name in names {
            root.update_in(vcx, |root, window, cx| {
                let file = root.workspace.as_ref().unwrap().root().join(name);
                root.open_files(vec![file], window, cx);
            });
            vcx.run_until_parked();
        }
    }

    /// File yang terbuka sesuai urutan daftarnya. `*` = aktif, `~` = preview.
    fn listed(root: &Entity<KilatWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
        root.read_with(vcx, |root, cx| {
            let pane = root.editor_pane.read(cx);
            let active = pane.active_document().map(|doc| &doc.path);
            let documents = pane.documents().iter().map(|doc| {
                let active = if active == Some(&doc.path) { "*" } else { "" };
                let preview = if doc.preview { "~" } else { "" };
                format!("{active}{preview}{}", doc.title())
            });
            documents.collect()
        })
    }

    fn row(vcx: &mut VisualTestContext, kind: &str, ix: usize) -> Bounds<Pixels> {
        let id = format!("{kind}-{ix}").leak();
        vcx.debug_bounds(id)
            .unwrap_or_else(|| panic!("{id} tidak tampil"))
    }

    /// Klik ke-`click_count` di `position`; klik ganda = klik ke-1 lalu ke-2
    /// tanpa menggerakkan mouse.
    fn click(vcx: &mut VisualTestContext, position: Point<Pixels>, click_count: usize) {
        let (modifiers, button) = (Modifiers::none(), MouseButton::Left);
        if click_count == 1 {
            vcx.simulate_mouse_move(position, None, modifiers);
        }
        vcx.simulate_event(MouseDownEvent {
            position,
            modifiers,
            button,
            click_count,
            first_mouse: false,
        });
        vcx.simulate_event(MouseUpEvent {
            position,
            modifiers,
            button,
            click_count,
        });
        vcx.run_until_parked();
    }

    /// Cari `text` di project lewat panel CARI.
    fn search(vcx: &mut VisualTestContext, text: &str) {
        vcx.simulate_keystrokes("cmd-shift-f");
        vcx.simulate_input(text);
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        vcx.run_until_parked();
    }

    /// AC T24: satu baris 28 px per file. Tombol tutup baru terlihat saat baris
    /// disorot, menggantikan titik belum disimpan.
    #[gpui_kit::test]
    fn open_files_are_listed_in_the_sidebar(cx: &mut TestAppContext) {
        let names = ["main.rs", "a/mod.rs", "b/mod.rs"];
        let (root, vcx, tmp) = project_window(cx, &names);
        assert!(vcx.debug_bounds("open-files").is_none());
        open_in_order(&root, vcx, &names);
        vcx.simulate_input("x");

        let first = row(vcx, "open-row", 0);
        for ix in 0..names.len() {
            let (row, mark) = (row(vcx, "open-row", ix), row(vcx, "open-mark", ix));
            assert_eq!(row.size, size(px(264.), px(28.)));
            assert_eq!(
                row.origin,
                first.origin + point(px(0.), px(28.) * ix as f32)
            );
            assert_eq!(row.right(), px(272.), "menempel ke halaman");
            assert_eq!(mark.size, size(px(20.), px(20.)));
            assert_eq!(mark.left(), row.left() + px(7.));
            assert_eq!(mark.center().y, row.center().y);
        }
        // Hanya nama yang kembar yang diberi nama folder.
        for (id, shown) in [
            ("open-folder-0", false),
            ("open-folder-1", true),
            ("open-folder-2", true),
        ] {
            assert_eq!(vcx.debug_bounds(id).is_some(), shown, "{id}");
        }

        // Nama yang panjang terpotong, foldernya tidak.
        let long = "/AuthenticatedSessionController.php";
        let twins = [format!("a{long}"), format!("b{long}")];
        for name in &twins {
            let file = tmp.path().join(name);
            fs::write(file, "").unwrap();
        }
        let short = row(vcx, "open-folder", 1).size;
        open_in_order(&root, vcx, &[&twins[0], &twins[1]]);
        assert_eq!(row(vcx, "open-folder", 3).size, short);
        assert_eq!(row(vcx, "open-folder", 4).size, short);

        let ends = |vcx: &mut VisualTestContext| {
            [
                "open-dirty-0",
                "open-close-0",
                "open-dirty-2",
                "open-close-2",
            ]
            .map(|id| vcx.debug_bounds(id).is_some())
        };
        assert_eq!(ends(vcx), [false, false, true, false]);
        for (ix, expected) in [
            (0, [false, true, true, false]),
            (2, [false, false, false, true]),
        ] {
            let row = row(vcx, "open-row", ix).center();
            vcx.simulate_mouse_move(row, None, Modifiers::none());
            assert_eq!(ends(vcx), expected);
        }
        let close = row(vcx, "open-close", 2);
        assert_eq!(close.size, size(px(20.), px(20.)));
        assert_eq!(close.right(), px(262.));
    }

    /// AC T24: klik mengaktifkan, klik ganda menjadikan permanen, dan menutup
    /// file yang belum disimpan tetap bertanya.
    #[gpui_kit::test]
    fn open_files_react_to_the_mouse(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["a.txt", "b.txt", "c.txt"]);
        open_in_order(&root, vcx, &["a.txt", "b.txt"]);
        let preview = row(vcx, "tree-row", 2).center();
        click(vcx, preview, 1);
        assert_eq!(listed(&root, vcx), ["a.txt", "b.txt", "*~c.txt"]);

        let first = row(vcx, "open-row", 0).center();
        click(vcx, first, 1);
        assert_eq!(listed(&root, vcx), ["*a.txt", "b.txt", "~c.txt"]);
        let last = row(vcx, "open-row", 2).center();
        click(vcx, last, 1);
        // Klik kanan sesudahnya bukan bagian dari klik ganda, begitu juga klik
        // ganda di kode.
        vcx.simulate_event(MouseDownEvent {
            position: last,
            modifiers: Modifiers::none(),
            button: MouseButton::Right,
            click_count: 2,
            first_mouse: false,
        });
        click(vcx, last, 1);
        let code = point(px(800.), px(400.));
        click(vcx, code, 1);
        click(vcx, code, 2);
        assert_eq!(listed(&root, vcx), ["a.txt", "b.txt", "*~c.txt"]);
        click(vcx, last, 1);
        click(vcx, last, 2);
        assert_eq!(listed(&root, vcx), ["a.txt", "b.txt", "*c.txt"]);

        let click_close = |vcx: &mut VisualTestContext, ix| {
            let row = row(vcx, "open-row", ix).center();
            vcx.simulate_mouse_move(row, None, Modifiers::none());
            let close = self::row(vcx, "open-close", ix).center();
            click(vcx, close, 1);
        };
        click_close(vcx, 0);
        assert_eq!(listed(&root, vcx), ["b.txt", "*c.txt"]);

        vcx.simulate_input("x");
        for (answer, left) in [
            ("Batal", vec!["b.txt", "*c.txt"]),
            ("Jangan Simpan", vec!["*b.txt"]),
        ] {
            click_close(vcx, 1);
            assert!(vcx.has_pending_prompt(), "harus bertanya dulu");
            vcx.simulate_prompt_answer(answer);
            vcx.run_until_parked();
            assert_eq!(listed(&root, vcx), left);
        }
    }

    /// AC T24: tinggi daftar mengikuti isinya sampai 40% sidebar, dan baris
    /// aktif selalu terlihat utuh.
    #[gpui_kit::test]
    fn open_list_is_capped_and_shows_the_active_file(cx: &mut TestAppContext) {
        let folder = |ix| if ix < 10 { "a/" } else { "" };
        let names: Vec<_> = (0..30)
            .map(|ix| format!("{}f{ix:02}.txt", folder(ix)))
            .collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let (root, vcx, _tmp) = project_window(cx, &names);
        let height =
            |vcx: &mut VisualTestContext| vcx.debug_bounds("open-files").unwrap().size.height;
        open_in_order(&root, vcx, &names[..3]);
        assert_eq!(height(vcx), px(28. * 3.));
        open_in_order(&root, vcx, &names[3..]);
        assert_eq!(height(vcx), px(800. * 0.4));

        let shows_active = |vcx: &mut VisualTestContext, step: &str| {
            let active = listed(&root, vcx)
                .iter()
                .position(|name| name.starts_with('*'))
                .unwrap();
            let row = row(vcx, "open-row", active);
            let list = vcx.debug_bounds("open-files").unwrap();
            assert!(
                row.top() >= list.top() && row.bottom() <= list.bottom(),
                "{step}: baris {active} di {row:?}, daftar di {list:?}"
            );
        };
        shows_active(vcx, "dibuka");
        // Ke bawah memutar ke file pertama, lalu ke atas kembali ke yang terakhir.
        for key in ["cmd-alt-right", "cmd-alt-left"] {
            for step in 0..names.len() + 1 {
                vcx.simulate_keystrokes(key);
                shows_active(vcx, &format!("{key} ke-{step}"));
            }
        }
        vcx.simulate_resize(size(px(640.), px(400.)));
        assert_eq!(height(vcx), px(400. * 0.4));
        shows_active(vcx, "window dikecilkan");

        // Digulir dengan mouse, daftar tidak ditarik kembali ke baris aktif.
        vcx.simulate_resize(size(px(1280.), px(800.)));
        let top = row(vcx, "open-row", names.len() - 1).top();
        let position = vcx.debug_bounds("open-files").unwrap().center();
        vcx.simulate_event(gpui_kit::ScrollEvent {
            position,
            delta: gpui_kit::ScrollDelta::Pixels(point(px(0.), px(2000.))),
            ..Default::default()
        });
        vcx.run_until_parked();
        assert_eq!(row(vcx, "open-row", 0).top(), top + px(28.) - height(vcx));
        open_in_order(&root, vcx, &names[29..]);
        shows_active(vcx, "file aktif dibuka lagi");

        // Sepuluh baris di atas file aktif hilang sekaligus.
        for _ in 0..17 {
            vcx.simulate_keystrokes("cmd-alt-left");
        }
        assert_eq!(listed(&root, vcx)[12], "*f12.txt");
        root.update_in(vcx, |root, window, cx| {
            let folder = root.workspace.as_ref().unwrap().root().join("a");
            root.editor_pane
                .update(cx, |pane, cx| pane.close_under(&folder, window, cx));
        });
        vcx.run_until_parked();
        assert_eq!(listed(&root, vcx)[2], "*f12.txt");
        shows_active(vcx, "folder dipindah ke Trash");
    }

    /// AC T24: daftar bertambah dan berkurang, tetapi baris tree tidak bergeser
    /// di layar.
    #[gpui_kit::test]
    fn tree_rows_stay_put_while_the_open_list_changes(cx: &mut TestAppContext) {
        let names: Vec<_> = (0..60).map(|ix| format!("f{ix:02}.txt")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let (root, vcx, _tmp) = project_window(cx, &names);
        let place = row(vcx, "tree-row", 14);
        let stays = |vcx: &mut VisualTestContext, step: &str| {
            assert_eq!(row(vcx, "tree-row", 14), place, "{step}");
        };
        for ix in 10..18 {
            let position = row(vcx, "tree-row", ix).center();
            click(vcx, position, 1);
            stays(vcx, &format!("klik baris {ix}"));
            click(vcx, position, 2);
            stays(vcx, &format!("klik ganda baris {ix}"));
        }
        assert_eq!(listed(&root, vcx).len(), 8);
        open_in_order(&root, vcx, &names[20..30]);
        stays(vcx, "dibuka tanpa mouse");
        for left in (0..18).rev() {
            vcx.simulate_keystrokes("cmd-w");
            vcx.run_until_parked();
            assert_eq!(listed(&root, vcx).len(), left);
            stays(vcx, &format!("tersisa {left}"));
        }
    }

    /// AC T24: daftar berubah saat tree atau hasil pencarian tersembunyi, lewat
    /// Cmd+B atau pindah panel. Barisnya tetap di tempatnya saat tampil lagi.
    #[gpui_kit::test]
    fn rows_stay_put_while_their_list_is_hidden(cx: &mut TestAppContext) {
        let names: Vec<_> = (0..60).map(|ix| format!("f{ix:02}.txt")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let (root, vcx, _tmp) = project_window(cx, &names);
        search(vcx, "needle");
        let show = |vcx: &mut VisualTestContext, sidebar_open: bool, view: SidebarView| {
            root.update(vcx, |root, cx| {
                (root.sidebar_open, root.sidebar_view) = (sidebar_open, view);
                cx.notify();
            });
            vcx.run_until_parked();
        };
        for (kind, view, other) in [
            ("tree-row", SidebarView::Explorer, SidebarView::Search),
            ("search-row", SidebarView::Search, SidebarView::Explorer),
        ] {
            show(vcx, true, view);
            let places = [0, 9].map(|ix| row(vcx, kind, ix));
            for hidden in [(false, view), (true, other)] {
                let step = format!("{kind}, sidebar tampil: {}", hidden.0);
                // Bertambah saat terlihat, berkurang saat tersembunyi.
                open_in_order(&root, vcx, &names[..5]);
                assert_eq!(row(vcx, kind, 9), places[1], "{step}");
                show(vcx, hidden.0, hidden.1);
                vcx.simulate_keystrokes("cmd-w cmd-w cmd-w cmd-w cmd-w");
                show(vcx, true, view);
                assert_eq!([0, 9].map(|ix| row(vcx, kind, ix)), places, "{step}");
                // Bertambah saat tersembunyi, berkurang saat terlihat.
                show(vcx, hidden.0, hidden.1);
                open_in_order(&root, vcx, &names[..5]);
                show(vcx, true, view);
                assert_eq!(row(vcx, kind, 9), places[1], "{step}");
                vcx.simulate_keystrokes("cmd-w cmd-w cmd-w cmd-w cmd-w");
                assert_eq!([0, 9].map(|ix| row(vcx, kind, ix)), places, "{step}");
                assert!(listed(&root, vcx).is_empty());
            }
        }
    }

    /// File yang dibuka bersama foldernya, dari command line atau Finder, dimuat
    /// sesudah tree tampil. Tree tetap mulai dari baris pertama, dan baru
    /// ditahan sesudahnya, juga kalau ada file yang gagal dimuat.
    #[gpui_kit::test]
    fn files_opened_with_their_folder_leave_the_tree_at_the_top(cx: &mut TestAppContext) {
        let names: Vec<_> = (0..60).map(|ix| format!("f{ix:02}.txt")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let check = |vcx: &mut VisualTestContext, route: &str| {
            row(vcx, "open-row", 1);
            let buttons = vcx.debug_bounds("tree-new-file").unwrap();
            let first = row(vcx, "tree-row", 0);
            assert_eq!(first.top(), buttons.center().y + px(14.), "{route}");

            let place = row(vcx, "tree-row", 9);
            click(vcx, place.center(), 1);
            row(vcx, "open-row", 2);
            assert_eq!(row(vcx, "tree-row", 9), place, "{route}");
        };
        let files = ["f01.txt", "f02.txt", "tidak-ada.txt"];
        let (_, vcx, tmp) = started_with(cx, &names, &files);
        check(vcx, "command line");

        cx.update(|cx| {
            cx.set_global(crate::AppConfig {
                settings: Settings::default(),
                drafts: None,
                dir: None,
                watch_files: false,
            });
            let paths = ["", "f01.txt", "f02.txt"].map(|name| tmp.path().join(name));
            crate::open::open_paths(paths.to_vec(), cx);
        });
        let window = *cx.windows().last().unwrap();
        let vcx = VisualTestContext::from_window(window, cx).into_mut();
        vcx.simulate_resize(size(px(1280.), px(800.)));
        vcx.run_until_parked();
        check(vcx, "Finder");
    }

    /// AC T24: tree dan hasil pencarian yang pendek tidak bisa digulir, jadi
    /// barisnya bergeser saat daftar muncul. Klik kedua di titik yang sama tetap
    /// milik file pertama, bukan baris, judul bagian, atau tombol yang kini ada
    /// di sana.
    #[gpui_kit::test]
    fn double_click_opens_the_file_that_was_clicked_first(cx: &mut TestAppContext) {
        let names = ["a.txt", "b.txt", "c.txt", "d.txt", "e.txt"];
        let (root, vcx, _tmp) = project_window(cx, &names);
        for (ix, name) in names.iter().enumerate() {
            for x in [px(1.), px(60.), px(228.), px(252.), px(264.)] {
                let position = point(x, row(vcx, "tree-row", ix).center().y);
                click(vcx, position, 1);
                assert_eq!(listed(&root, vcx), [format!("*~{name}")]);
                assert_ne!(row(vcx, "tree-row", ix).center().y, position.y);
                click(vcx, position, 2);
                assert_eq!(listed(&root, vcx), [format!("*{name}")], "x = {x}");
                assert!(!vcx.update(|window, cx| window.has_active_dialog(cx)));
                vcx.simulate_keystrokes("cmd-w");
                vcx.run_until_parked();
            }
        }

        search(vcx, "needle");
        for ix in 0..2 * names.len() {
            let position = row(vcx, "search-row", ix).center();
            click(vcx, position, 1);
            let opened = listed(&root, vcx);
            assert_eq!(opened.len(), 1);
            assert_ne!(row(vcx, "search-row", ix).center(), position);
            click(vcx, position, 2);
            assert_eq!(listed(&root, vcx), opened);
            vcx.simulate_keystrokes("cmd-w");
            vcx.run_until_parked();
        }
    }

    /// Klik berulang di tombol tutup menutup file berikutnya yang naik ke sana,
    /// dan berhenti saat daftarnya habis: tidak mengenai tree atau tombolnya.
    #[gpui_kit::test]
    fn repeated_clicks_on_close_stay_inside_the_open_list(cx: &mut TestAppContext) {
        let names = ["a.txt", "b.txt", "c.txt"];
        let (root, vcx, _tmp) = project_window(cx, &names);
        for from in 0..names.len() {
            open_in_order(&root, vcx, &names);
            let row = row(vcx, "open-row", from).center();
            vcx.simulate_mouse_move(row, None, Modifiers::none());
            let close = self::row(vcx, "open-close", from).center();
            for click_count in 1..=5 {
                click(vcx, close, click_count);
                let left = (names.len() - from).saturating_sub(click_count);
                assert_eq!(listed(&root, vcx).len(), from + left);
                assert!(!vcx.update(|window, cx| window.has_active_dialog(cx)));
            }
        }
    }

    /// Hasil pencarian ada di bawah daftar yang sama: membukanya satu per satu
    /// tidak menggeser hasil lain, dan pencarian berikutnya tetap mulai dari
    /// hasil pertama.
    #[gpui_kit::test]
    fn search_results_stay_put_while_files_open(cx: &mut TestAppContext) {
        let names: Vec<_> = (0..40).map(|ix| format!("f{ix:02}.txt")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let (root, vcx, _tmp) = project_window(cx, &names);
        search(vcx, "needle");
        let top = row(vcx, "search-row", 0).top();
        for ix in 10..16 {
            let place = row(vcx, "search-row", ix);
            click(vcx, place.center(), 1);
            assert_eq!(row(vcx, "search-row", ix), place);
            let opened = listed(&root, vcx);
            click(vcx, place.center(), 2);
            assert_eq!(listed(&root, vcx), opened);
        }
        assert_eq!(listed(&root, vcx).len(), 3, "dua baris hasil per file");
        search(vcx, "need");
        // Di atasnya kini ada judul bagian dan tiga baris.
        let top = top + px(12. + 28. + 3. * 28.);
        assert_eq!(row(vcx, "search-row", 0).top(), top);
    }
}
