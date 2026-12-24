//! Window utama: sidebar di kiri dan area editor di kanan, masing-masing dengan
//! bagian baris atasnya.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, Theme, TitleBar, button::Button, h_flex, h_resizable,
    kbd::Kbd, resizable_panel, v_flex,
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
    project_search::{self, ProjectSearch, ProjectSearchEvent},
    quick_open::{self, QuickOpen, QuickOpenEvent},
    theme::{self, hsla},
    top_bar::{self, Page},
};

const SIDEBAR_WIDTH: f32 = 272.;
/// Sisa minimum untuk kode: sidebar yang lebar mengalah saat window sempit.
const MIN_PAGE_WIDTH: f32 = 360.;
/// Riwayat file untuk palet Cari file. Lebih dari yang ditampilkan, karena yang
/// sudah dihapus dari disk dilewati.
const MAX_REMEMBERED: usize = 4 * quick_open::MAX_RECENT;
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

pub struct KilatWindow {
    workspace: Option<Workspace>,
    pub(crate) file_tree: Entity<FileTreeView>,
    pub(crate) project_search: Entity<ProjectSearch>,
    /// Halaman Cari di project tampil menggantikan halaman file.
    search_open: bool,
    /// File terakhir yang diminta user sejak halaman pencarian dibuka.
    requested: Option<PathBuf>,
    /// Kolom find bar yang dipakai saat halaman pencarian dibuka.
    find_focus: Option<FocusHandle>,
    pub(crate) editor_pane: Entity<EditorPane>,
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
    /// File yang pernah aktif di window ini, yang terbaru di akhir.
    recent: Vec<PathBuf>,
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
        let files = &init.settings.files;
        let project_search = cx.new(|cx| {
            ProjectSearch::new(
                init.workspace.clone(),
                files.respect_gitignore,
                files.max_highlight_bytes,
                window,
                cx,
            )
        });
        let editor_pane = cx.new(|_| {
            EditorPane::new(PaneConfig {
                options: editor_options(&init.settings),
                max_highlight_bytes: init.settings.files.max_highlight_bytes,
                drafts: init.drafts.clone(),
                draft_delay: Duration::from_secs(init.settings.files.autosave_draft_secs),
                has_folder: init.workspace.is_some(),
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
        let focus_handle = cx.focus_handle();
        let tree_focus = file_tree.focus_handle(cx);
        let subscriptions = vec![
            cx.subscribe_in(&file_tree, window, Self::on_file_tree_event),
            cx.subscribe_in(&editor_pane, window, Self::on_editor_pane_event),
            cx.subscribe_in(&project_search, window, Self::on_project_search_event),
            cx.on_focus(&tree_focus, window, Self::keep_search_focused),
            cx.on_focus(&focus_handle, window, Self::keep_search_focused),
            // Fokus yang hilang bersama elemennya, misalnya saat sidebar
            // disembunyikan. Tanpa ini semua pintasan mati.
            cx.on_focus_lost(window, |this, window, cx| this.focus_page(window, cx)),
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
            search_open: false,
            requested: None,
            find_focus: None,
            editor_pane,
            sidebar_open: true,
            focus_handle,
            _watcher: watcher,
            file_index: None,
            index_stale: false,
            index_task: None,
            quick_open: None,
            quick_open_visible: false,
            recent: Vec::new(),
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
                if let Some(quick_open) = &this.quick_open
                    && this.quick_open_visible
                {
                    quick_open.update(cx, |quick_open, cx| quick_open.set_index(index, cx));
                }
            });
        }));
    }

    fn go_to_line(&mut self, _: &GoToLine, window: &mut Window, cx: &mut Context<Self>) {
        if self.show_file(window, cx) {
            self.show_quick_open(":", window, cx);
        }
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
        if !self.search_open {
            let focused = window.focused(cx);
            self.find_focus = focused.filter(|_| focus_is_in("FindBar", window));
        }
        self.search_open = true;
        self.requested = None;
        self.hide_quick_open(cx);
        self.project_search
            .update(cx, |search, cx| search.focus_and_select(window, cx));
        cx.notify();
    }

    /// Kembali dari halaman pencarian ke file semula. Kursornya tidak pernah
    /// berubah; fokusnya kembali ke find bar kalau tadi di sana.
    fn close_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_open = false;
        match self.find_focus.take() {
            Some(focus) => window.focus(&focus, cx),
            None => self.focus_page(window, cx),
        }
        cx.notify();
    }

    /// Tinggalkan halaman pencarian kalau `path` diminta user dari sana.
    /// Dipanggil setelah file itu tampil atau gagal dibuka, supaya file
    /// sebelumnya tidak sempat terlihat.
    fn show_requested(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_open && self.requested.as_deref() == Some(path) {
            self.find_focus = None;
            self.close_search(window, cx);
        }
    }

    /// Di halaman pencarian, fokus yang jatuh ke tree atau area kosong kembali
    /// ke kolom isiannya.
    fn keep_search_focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_open {
            self.focus_page(window, cx);
        }
    }

    /// Fokus ke halaman yang tampil: kolom pencarian atau file aktif.
    fn focus_page(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_open {
            self.project_search
                .update(cx, |search, cx| search.focus(window, cx));
        } else if self.editor_pane.read(cx).active_document().is_some() {
            self.editor_pane
                .update(cx, |pane, cx| pane.focus_active(window, cx));
        } else {
            window.focus(&self.focus_handle, cx);
        }
    }

    /// Tampilkan file aktif untuk perintah yang bekerja di dalamnya. `false`
    /// kalau tidak ada file yang terbuka.
    fn show_file(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let has_document = self.editor_pane.read(cx).active_document().is_some();
        if has_document && self.search_open {
            self.close_search(window, cx);
        }
        has_document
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
            ProjectSearchEvent::Dismissed => self.close_search(window, cx),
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
        // Tanpa folder tidak ada yang bisa dicari.
        let search_rows = root.is_some().then(|| {
            let find_file = search_row("find-file", IconName::Search, "Cari file", false, cx)
                .children(shortcut(&QuickOpenFile, window, cx))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.quick_open_file(&QuickOpenFile, window, cx)
                }));
            let find_in_project = search_row(
                "find-in-project",
                IconName::TextSearch,
                "Cari di project",
                self.search_open,
                cx,
            )
            .children(shortcut(&FindInProject, window, cx))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.find_in_project(&FindInProject, window, cx)
            }));
            [find_file, find_in_project]
        });
        let page_shown = !self.search_open;
        let open_files = self.editor_pane.update(cx, |pane, cx| {
            pane.render_open_files(root, page_shown, window, cx)
        });
        // File yang dibuka bersama foldernya selesai dimuat sesudah tree tampil.
        // Selama itu tree tidak ditahan, supaya tetap mulai dari baris pertama.
        if !self.editor_pane.read(cx).is_loading() {
            self.file_tree
                .update(cx, |tree, _| tree.start_holding_rows());
        }
        v_flex()
            .size_full()
            .bg(cx.theme().sidebar)
            .child(bar)
            .children(search_rows.into_iter().flatten())
            .children(open_files.into_iter().flatten())
            .child(div().flex_1().min_h_0().child(self.file_tree.clone()))
    }

    fn quick_open_file(&mut self, _: &QuickOpenFile, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = self.workspace.as_ref().map(|ws| ws.root().to_path_buf()) else {
            return;
        };
        if self.index_stale {
            self.rebuild_index(root, cx);
        }
        self.show_quick_open("", window, cx);
    }

    /// Tampilkan palet Cari file yang kolomnya berisi `query`.
    fn show_quick_open(
        &mut self,
        query: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
        let context = self.quick_open_context(cx);
        let index = self.file_index.clone();
        quick_open.update(cx, |quick_open, cx| {
            quick_open.show(query, context, index, window, cx);
        });
        self.quick_open_visible = true;
        cx.notify();
    }

    fn quick_open_context(&self, cx: &App) -> quick_open::Context {
        let workspace = self.workspace.as_ref();
        let active = self.editor_pane.read(cx).active_document();
        let is_active = |path: &PathBuf| active.is_some_and(|doc| doc.path == *path);
        let recent = self.recent.iter().rev();
        let recent = recent
            .filter(|path| !is_active(path) && path.is_file())
            .take(quick_open::MAX_RECENT);
        quick_open::Context {
            folder: workspace.map(|ws| (ws.root().to_path_buf(), ws.name())),
            recent: recent
                .map(|path| workspace.map_or(path.as_path(), |ws| ws.relative(path)))
                .map(|path| path.to_string_lossy().into_owned())
                .collect(),
            document: active.map(|doc| doc.backend.clone()),
        }
    }

    fn hide_quick_open(&mut self, cx: &mut Context<Self>) {
        self.quick_open_visible = false;
        if let Some(quick_open) = &self.quick_open {
            quick_open.update(cx, |quick_open, _| quick_open.hide());
        }
        cx.notify();
    }

    fn on_quick_open_event(
        &mut self,
        _: &Entity<QuickOpen>,
        event: &QuickOpenEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hide_quick_open(cx);
        match event {
            QuickOpenEvent::Open(path) => {
                let path = path.clone();
                self.editor_pane.update(cx, |pane, cx| {
                    pane.open(path, true, window, cx);
                    pane.closed_by_click();
                });
            }
            QuickOpenEvent::GoTo(position) => {
                self.show_file(window, cx);
                self.editor_pane.update(cx, |pane, cx| {
                    pane.go_to(*position, window, cx);
                    pane.focus_active(window, cx);
                    pane.closed_by_click();
                });
            }
            QuickOpenEvent::Dismissed => self.focus_page(window, cx),
            QuickOpenEvent::ClickedOutside => {
                self.focus_page(window, cx);
                self.editor_pane
                    .update(cx, |pane, _| pane.closed_by_click());
            }
        }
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
                for path in &mut self.recent {
                    match path.strip_prefix(from) {
                        Ok(rest) if rest.as_os_str().is_empty() => *path = to.clone(),
                        Ok(rest) => *path = to.join(rest),
                        Err(_) => {}
                    }
                }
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
            EditorPaneEvent::FileRequested(path) => self.requested = Some(path.clone()),
            EditorPaneEvent::LoadFailed(path) => self.show_requested(path, window, cx),
            EditorPaneEvent::ActiveChanged(path) => {
                if let Some(path) = path {
                    self.recent.retain(|recent| recent != path);
                    self.recent.push(path.clone());
                    if self.recent.len() > MAX_REMEMBERED {
                        self.recent.remove(0);
                    }
                    self.show_requested(path, window, cx);
                }
                // Menutup file tidak meninggalkan halaman pencarian, tetapi
                // editor berikutnya sudah mengambil fokus.
                if self.search_open || path.is_none() {
                    self.find_focus = None;
                    self.focus_page(window, cx);
                }
                self.file_tree
                    .update(cx, |tree, cx| tree.select(path.clone(), cx));
                if let Some(quick_open) = &self.quick_open
                    && self.quick_open_visible
                {
                    let context = self.quick_open_context(cx);
                    quick_open.update(cx, |quick_open, cx| {
                        quick_open.refresh(context, window, cx);
                    });
                }
                cx.notify();
            }
        }
    }

    fn toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        if self.is_pristine(cx) {
            return;
        }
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
        if self.workspace.is_some() {
            self.hide_quick_open(cx);
        }
        self.file_tree
            .update(cx, |tree, cx| tree.new_file(action, window, cx));
    }

    fn find(&mut self, _: &Find, window: &mut Window, cx: &mut Context<Self>) {
        if self.show_file(window, cx) {
            self.hide_quick_open(cx);
        }
        self.editor_pane
            .update(cx, |pane, cx| pane.open_find(false, window, cx));
    }

    fn find_replace(&mut self, _: &FindReplace, window: &mut Window, cx: &mut Context<Self>) {
        if self.show_file(window, cx) {
            self.hide_quick_open(cx);
        }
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

/// Apakah fokus ada di dalam elemen dengan key context `context`.
fn focus_is_in(context: &str, window: &Window) -> bool {
    let stack = window.context_stack();
    stack.iter().any(|entry| entry.contains(context))
}

/// Baris pencarian di atas daftar Terbuka; `active` kalau halamannya tampil.
fn search_row(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    active: bool,
    cx: &App,
) -> Stateful<Div> {
    let theme = theme::active(cx);
    let colors = &theme.colors;
    let icon = Icon::new(icon).with_size(px(15.));
    let icon_box = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(20.))
        .rounded(px(5.))
        .map(|el| {
            if active {
                el.bg(hsla(colors.accent))
                    .text_color(hsla(theme.on_accent()))
            } else {
                el.text_color(hsla(colors.muted))
            }
        })
        .child(icon);
    let hover = if active {
        colors.background
    } else {
        colors.row_hover
    };
    h_flex()
        .id(id)
        .debug_selector(|| id.into())
        .flex_none()
        .h(px(28.))
        .ml_2()
        .pl(px(7.))
        .pr_4()
        .gap(px(7.))
        .rounded_l_md()
        .text_sm()
        .when(active, |el| {
            el.bg(hsla(colors.background))
                .text_color(hsla(colors.strong))
                .font_weight(FontWeight::SEMIBOLD)
        })
        .hover(|style| style.bg(hsla(hover)))
        // Fokus tetap di tempatnya sampai yang diklik terbuka.
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .child(icon_box)
        .child(div().flex_1().min_w_0().truncate().child(label))
}

/// Tombol untuk `action` di keymap, kalau ada.
fn shortcut(action: &dyn Action, window: &Window, cx: &App) -> Option<Div> {
    let keys = Kbd::binding_for_action(action, None, window)?;
    let shortcut = div()
        .flex_none()
        .text_xs()
        .font_weight(FontWeight::NORMAL)
        .text_color(cx.theme().muted_foreground)
        .child(keys.appearance(false));
    Some(shortcut)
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
        // Belum ada folder atau file untuk ditampilkan di sidebar.
        let pristine = self.is_pristine(cx);
        let (sidebar, page_toggle) = if pristine {
            (None, None)
        } else if self.sidebar_open {
            let sidebar = self.render_sidebar(toggle, window, cx).into_any_element();
            (Some(sidebar), None)
        } else {
            (None, Some(toggle))
        };
        let (page_bar, page) = if self.search_open {
            let bar = self
                .project_search
                .update(cx, |search, cx| search.render_bar(page_toggle, window, cx));
            (bar, self.project_search.clone().into_any_element())
        } else {
            let go_to_line = cx.listener(|this, _: &ClickEvent, window, cx| {
                this.go_to_line(&GoToLine, window, cx)
            });
            let page = self.active_page(cx);
            let find = self
                .editor_pane
                .update(cx, |pane, cx| pane.render_find(window, cx));
            let bar = top_bar::page_bar(page, find, page_toggle, go_to_line, window, cx);
            (bar, self.editor_pane.clone().into_any_element())
        };
        let watch_clicks = self
            .editor_pane
            .update(cx, |pane, cx| pane.watch_clicks(cx));
        let max_sidebar_width = window.viewport_size().width - px(MIN_PAGE_WIDTH);
        let theme = cx.theme();
        let page = v_flex()
            .size_full()
            .child(page_bar)
            .child(div().flex_1().min_h_0().child(page));
        // Halaman awal menutupi panel sidebar dan pembatasnya. Keduanya tetap
        // ada di belakangnya: pustaka mencatat lebarnya hanya saat pertama
        // digambar, dan tarikan yang sedang berjalan harus bisa selesai.
        let (page, start_page) = if pristine {
            let cover = page.absolute().top_0().left_0();
            (None, Some(cover.occlude().bg(theme.background)))
        } else {
            (Some(page), None)
        };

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
            .when(self.search_open && !self.quick_open_visible, |root| {
                root.on_action(
                    cx.listener(|this, _: &project_search::Dismiss, window, cx| {
                        this.close_search(window, cx)
                    }),
                )
            })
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
                    .child(resizable_panel().children(page)),
            )
            .children(start_page)
            .child(watch_clicks)
            .children(self.quick_open.clone().filter(|_| self.quick_open_visible))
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

    use std::{
        fs,
        path::{Path, PathBuf},
        time::Instant,
    };

    use gpui_kit::{
        AppContext as _, Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
        Pixels, Point, TestAppContext, VisualTestContext, component::WindowExt as _, point, px,
        size,
    };
    use kilat_config::{ConfigDir, Keymap, Settings};
    use kilat_editor::EditorBackend as _;

    use super::{FileTreeEvent, KilatWindow, MainWindowInit, Page};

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
        // Perpindahan fokus hanya dikabarkan ke window yang aktif.
        vcx.update(|window, _| window.activate_window());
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

    /// AC T13 dan T25: Cmd+Shift+F, hasil mengalir, `.gitignore` dihormati, lalu
    /// klik dan Enter membuka file di baris dan kolom yang tepat.
    #[gpui_kit::test]
    fn find_in_project_opens_result_at_line_and_column(cx: &mut TestAppContext) {
        let (root, vcx, tmp) = project_window(cx, &["build/out.js", "src/a.rs"]);
        fs::write(tmp.path().join(".gitignore"), "build/\n").unwrap();
        fs::write(
            tmp.path().join("src/a.rs"),
            "fn a() {}\n\n    let x = needle();\n\tneedle();\n",
        )
        .unwrap();
        let cursor = |vcx: &mut VisualTestContext| {
            root.read_with(vcx, |root, cx| {
                let doc = root.editor_pane.read(cx).active_document().unwrap();
                (doc.title(), doc.backend.cursor(cx))
            })
        };
        let at = |line, column| ("a.rs".into(), kilat_editor::CursorPosition { line, column });

        search(vcx, "needle");
        assert!(
            vcx.debug_bounds("2 hasil di 1 file").is_some(),
            "build/ di-ignore"
        );
        // Baris 0 = judul file, baris 1 = hasil pertama.
        let result = row(vcx, "search-row", 1).center();
        click(vcx, result, 1);
        assert_eq!(cursor(vcx), at(2, 12));

        // Judul file membuka hasil pertamanya.
        let backend = backend_of(&root, vcx);
        place(vcx, &backend, 0..0);
        vcx.simulate_keystrokes("cmd-shift-f");
        let heading = row(vcx, "search-row", 0).center();
        click(vcx, heading, 1);
        assert_eq!(cursor(vcx), at(2, 12));
        vcx.simulate_keystrokes("cmd-shift-f down enter");
        assert_eq!(cursor(vcx), at(3, 1));
        assert_eq!(search_page(&root, vcx), None);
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
        cx.update(|cx| crate::bind_global_keys(&Keymap::default(), cx));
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
        let backend = backend_of(&root, vcx);
        (root, vcx, backend, tmp)
    }

    /// Editor file yang aktif.
    fn backend_of(
        root: &Entity<KilatWindow>,
        vcx: &mut VisualTestContext,
    ) -> kilat_editor::CodeEditorBackend {
        root.read_with(vcx, |root, cx| {
            let doc = root.editor_pane.read(cx).active_document().unwrap();
            doc.backend.clone()
        })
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

        let position = vcx.debug_bounds("Baris 3, kolom 4").unwrap();
        vcx.simulate_click(position.center(), Modifiers::none());
        vcx.simulate_input("2");
        vcx.simulate_keystrokes("enter");
        finish_closing(vcx);
        vcx.simulate_input("Y");
        assert_eq!(text_of(vcx, &backend), "a\nYb\ncdXef\n");

        // Dari halaman pencarian: setelah animasi tutup dialog, fokusnya tidak
        // kembali ke kolom isiannya.
        vcx.simulate_keystrokes("cmd-shift-f cmd-g");
        vcx.simulate_input("1");
        vcx.simulate_keystrokes("enter");
        finish_closing(vcx);
        vcx.simulate_input("Z");
        assert_eq!(text_of(vcx, &backend), "Za\nYb\ncdXef\n");
    }

    /// Isi palet Cari file.
    fn palette_rows(root: &Entity<KilatWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
        let quick_open = root.read_with(vcx, |root, _| root.quick_open.clone().unwrap());
        quick_open.read_with(vcx, |quick_open, _| {
            let rows = quick_open.results().iter();
            rows.map(|row| row.path.clone()).collect()
        })
    }

    fn palette_open(root: &Entity<KilatWindow>, vcx: &mut VisualTestContext) -> bool {
        root.read_with(vcx, |root, _| root.quick_open_visible)
    }

    /// AC T28: kolom kosong berisi file yang terakhir dibuka di window ini,
    /// termasuk yang sudah ditutup; tanpa itu, daftar file.
    #[gpui_kit::test]
    fn palette_lists_recent_files(cx: &mut TestAppContext) {
        let names: Vec<String> = (0..11).map(|ix| format!("src/f{ix}.rs")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let (root, vcx, _tmp) = project_window(cx, &names);
        vcx.simulate_keystrokes("cmd-p");
        vcx.run_until_parked();
        assert_eq!(palette_rows(&root, vcx).len(), names.len());
        assert!(vcx.debug_bounds("Terakhir dibuka").is_none());
        vcx.simulate_keystrokes("escape");

        // Satu file aktif saja belum menjadi riwayat.
        open_in_order(&root, vcx, &names[..1]);
        vcx.simulate_keystrokes("cmd-p");
        vcx.run_until_parked();
        assert_eq!(palette_rows(&root, vcx).len(), names.len());
        vcx.simulate_keystrokes("escape");

        open_in_order(&root, vcx, &names[1..]);
        open_in_order(&root, vcx, &names[5..6]);
        let deleted = root.read_with(vcx, |root, _| {
            root.workspace.as_ref().unwrap().root().join(names[8])
        });
        fs::remove_file(deleted).unwrap();
        // `f5` ditutup, jadi tetangganya, `f6`, yang aktif.
        vcx.simulate_keystrokes("cmd-w cmd-p");
        let expected = [5, 10, 9, 7, 4, 3, 2, 1].map(|ix| names[ix]);
        assert_eq!(palette_rows(&root, vcx), expected);
        assert!(vcx.debug_bounds("Terakhir dibuka").is_some());
        vcx.simulate_keystrokes("escape");
        root.update(vcx, |root, cx| {
            let folder = root.workspace.as_ref().unwrap().root().join("src");
            let (from, to) = (folder.join("f3.rs"), folder.join("g3.rs"));
            fs::rename(&from, &to).unwrap();
            root.file_tree
                .update(cx, |_, cx| cx.emit(FileTreeEvent::Renamed { from, to }));
        });
        vcx.simulate_keystrokes("cmd-p");
        assert_eq!(palette_rows(&root, vcx)[5], "src/g3.rs");
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        assert!(!palette_open(&root, vcx));
        assert!(listed(&root, vcx).contains(&"*f5.rs".to_string()));
    }

    /// AC T28: `:baris:kolom` di Cmd+P dan Cmd+G; di luar isi file menuju yang
    /// terdekat.
    #[gpui_kit::test]
    fn palette_goes_to_a_line(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "a\nb\n  cdef");
        for (keys, typed, line, column) in [
            ("cmd-p", ":2", 1, 0),
            ("cmd-g", "3:5", 2, 4),
            ("cmd-g", "2:", 1, 0),
            ("cmd-g", "99:99", 2, 6),
            ("cmd-g", "99:2", 2, 1),
            ("cmd-p", ":1:9", 0, 1),
        ] {
            vcx.simulate_keystrokes(keys);
            vcx.simulate_input(typed);
            assert!(vcx.debug_bounds("palette-row-0").is_some(), "{typed}");
            vcx.simulate_keystrokes("enter");
            assert!(!palette_open(&root, vcx));
            let cursor = vcx.update(|_, cx| backend.cursor(cx));
            assert_eq!((cursor.line, cursor.column), (line, column), "{typed}");
        }
        // Belum berupa nomor baris: Enter tidak memindahkan apa pun.
        for typed in ["", "0", "x"] {
            vcx.simulate_keystrokes("cmd-g");
            vcx.simulate_input(typed);
            assert!(vcx.debug_bounds("palette-row-0").is_none(), "{typed}");
            let hint = "Ketik nomor baris, 1 sampai 3. Kolom boleh ditambahkan, misalnya :16:25";
            assert!(vcx.debug_bounds(hint).is_some(), "{typed}");
            vcx.simulate_keystrokes("enter");
            assert!(palette_open(&root, vcx), "{typed}");
            vcx.simulate_keystrokes("escape");
        }
        let cursor = vcx.update(|_, cx| backend.cursor(cx));
        assert_eq!((cursor.line, cursor.column), (0, 1));
    }

    /// AC T28: klik di luar menutup palet dan mengembalikan ketikan ke editor;
    /// klik di dalamnya, klik ganda yang membukanya, dan Tab tidak.
    #[gpui_kit::test]
    fn palette_closes_by_clicking_outside(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "ab");
        let position = vcx.debug_bounds("Baris 1, kolom 1").unwrap().center();
        drag(vcx, position, 0., 1);
        drag(vcx, position, 0., 2);
        assert!(palette_open(&root, vcx));
        vcx.simulate_keystrokes("escape");
        let search = vcx.debug_bounds("find-file").unwrap().center();
        drag(vcx, search, 0., 1);
        drag(vcx, search, 0., 2);
        assert!(palette_open(&root, vcx));
        vcx.simulate_keystrokes("escape cmd-g");
        let palette = vcx.debug_bounds("palette").unwrap();
        vcx.simulate_click(
            palette.bottom_left() + point(px(40.), px(-8.)),
            Modifiers::none(),
        );
        vcx.simulate_keystrokes("tab");
        assert!(palette_open(&root, vcx));
        vcx.simulate_input("1:2");
        assert!(vcx.debug_bounds("palette-row-0").is_some());
        assert_eq!(text_of(vcx, &backend), "ab");

        let outside = palette.bottom_left() + point(px(40.), px(60.));
        vcx.simulate_click(outside, Modifiers::none());
        assert!(!palette_open(&root, vcx));
        let cursor = vcx.update(|_, cx| backend.cursor(cx));
        assert_eq!((cursor.line, cursor.column), (0, 0));
        vcx.simulate_input("X");
        assert_eq!(text_of(vcx, &backend), "Xab");
    }

    /// AC T28: di window terkecil palet muat walaupun hasilnya banyak, dan
    /// pilihan terakhir tetap terlihat.
    #[gpui_kit::test]
    fn palette_fits_the_smallest_window(cx: &mut TestAppContext) {
        let names: Vec<String> = (0..60).map(|ix| format!("src/f{ix}.rs")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let (_root, vcx, _tmp) = project_window(cx, &names);
        for (width, height) in [(1280., 800.), (640., 400.)] {
            vcx.simulate_resize(size(px(width), px(height)));
            vcx.simulate_keystrokes("cmd-p");
            vcx.run_until_parked();
            vcx.simulate_keystrokes("up");
            vcx.run_until_parked();
            let palette = vcx.debug_bounds("palette").unwrap();
            assert_eq!(palette.top(), px(56.));
            assert_eq!(palette.size.width, px(640.).min(px(width - 24.)));
            assert!(palette.bottom() <= px(height - 20.), "{palette:?}");
            let hints = vcx.debug_bounds("palette-hints").unwrap();
            assert!(hints.bottom() <= palette.bottom(), "{hints:?} {palette:?}");
            let last = vcx.debug_bounds("palette-row-49").unwrap();
            assert_eq!(last.size.height, px(32.));
            assert!(last.bottom() <= hints.top(), "{last:?} {hints:?}");
            vcx.simulate_keystrokes("escape");
        }
    }

    /// Enter sebelum pencarian selesai membuka hasil ketikan terakhir, bukan
    /// baris yang masih tampil dari ketikan sebelumnya.
    #[gpui_kit::test]
    fn enter_waits_for_the_search(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["a.rs", "b.rs", "order.rs"]);
        open_in_order(&root, vcx, &["a.rs", "b.rs"]);
        vcx.simulate_keystrokes("cmd-p");
        let quick_open = root.read_with(vcx, |root, _| root.quick_open.clone().unwrap());
        quick_open.update_in(vcx, |quick_open, window, cx| {
            quick_open.type_and_confirm("order", window, cx);
        });
        vcx.run_until_parked();
        assert!(!palette_open(&root, vcx));
        assert!(listed(&root, vcx).contains(&"*order.rs".to_string()));

        // Klik membuka baris yang terlihat, walaupun pencarian belum selesai.
        vcx.simulate_keystrokes("cmd-p");
        assert_eq!(palette_rows(&root, vcx), ["b.rs", "a.rs"]);
        quick_open.update_in(vcx, |quick_open, window, cx| {
            quick_open.type_and_click("order", 1, window, cx);
        });
        vcx.run_until_parked();
        assert!(listed(&root, vcx).contains(&"*a.rs".to_string()));
    }

    /// Index yang selesai dibangun ulang tidak menggeser pilihan dan tidak
    /// membatalkan Enter.
    #[gpui_kit::test]
    fn new_index_keeps_the_choice(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["a.rs", "b.rs", "c.rs", "order.rs"]);
        open_in_order(&root, vcx, &["a.rs", "b.rs", "c.rs"]);
        let index = root.read_with(vcx, |root, _| root.file_index.clone().unwrap());
        let quick_open = |vcx: &mut VisualTestContext| {
            root.read_with(vcx, |root, _| root.quick_open.clone().unwrap())
        };
        for (typed, expected) in [("", "*a.rs"), ("rs", "")] {
            vcx.simulate_keystrokes("cmd-p");
            vcx.simulate_input(typed);
            vcx.run_until_parked();
            vcx.simulate_keystrokes("down");
            let second = palette_rows(&root, vcx)[1].clone();
            let new_index = index.clone();
            quick_open(vcx).update(vcx, |quick_open, cx| quick_open.set_index(new_index, cx));
            vcx.run_until_parked();
            vcx.simulate_keystrokes("enter");
            vcx.run_until_parked();
            let second = format!("*{second}");
            assert!(expected.is_empty() || expected == second);
            assert!(listed(&root, vcx).contains(&second), "{typed}");
        }

        vcx.simulate_keystrokes("cmd-p");
        quick_open(vcx).update_in(vcx, |quick_open, window, cx| {
            quick_open.type_and_confirm("order", window, cx);
            quick_open.set_index(index.clone(), cx);
        });
        vcx.run_until_parked();
        assert!(listed(&root, vcx).contains(&"*order.rs".to_string()));
    }

    /// Index baru di tengah pencarian: yang dibuka hasil teratas, bukan pilihan
    /// dari ketikan sebelumnya yang kebetulan juga cocok.
    #[gpui_kit::test]
    fn new_index_forgets_an_older_choice(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["a.rs", "b.rs", "c.rs"]);
        open_in_order(&root, vcx, &["b.rs", "c.rs"]);
        let index = root.read_with(vcx, |root, _| root.file_index.clone().unwrap());
        vcx.simulate_keystrokes("cmd-p");
        assert_eq!(palette_rows(&root, vcx), ["b.rs"]);
        let quick_open = root.read_with(vcx, |root, _| root.quick_open.clone().unwrap());
        quick_open.update_in(vcx, |quick_open, window, cx| {
            quick_open.type_and_confirm("rs", window, cx);
            quick_open.set_index(index, cx);
        });
        vcx.run_until_parked();
        assert!(listed(&root, vcx).contains(&"*a.rs".to_string()));
    }

    /// File terakhir yang menjadi aktif lagi tidak tertinggal di daftarnya.
    #[gpui_kit::test]
    fn reopened_file_leaves_the_recent_list(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["a.rs", "b.rs"]);
        open_in_order(&root, vcx, &["b.rs"]);
        vcx.simulate_keystrokes("cmd-w cmd-p");
        assert_eq!(palette_rows(&root, vcx), ["b.rs"]);
        vcx.simulate_keystrokes("cmd-shift-t");
        vcx.run_until_parked();
        assert_eq!(palette_rows(&root, vcx).len(), 2);
        assert!(vcx.debug_bounds("Terakhir dibuka").is_none());
    }

    /// File aktif yang berganti selama palet terbuka tidak merebut ketikannya,
    /// dan baris tujuannya milik file yang baru.
    #[gpui_kit::test]
    fn palette_keeps_typing_when_the_file_changes(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["a.rs", "b.rs"]);
        open_in_order(&root, vcx, &["a.rs", "b.rs"]);
        let texts = |vcx: &mut VisualTestContext| {
            root.read_with(vcx, |root, cx| {
                let documents = root.editor_pane.read(cx).documents();
                let texts = documents.iter().map(|doc| doc.backend.text(cx));
                texts.collect::<Vec<_>>()
            })
        };
        let before = texts(vcx);
        for keys in ["cmd-alt-right", "cmd-w"] {
            vcx.simulate_keystrokes("cmd-g");
            vcx.simulate_keystrokes(keys);
            vcx.run_until_parked();
            vcx.simulate_input("1");
            assert!(vcx.debug_bounds("palette-row-0").is_some(), "{keys}");
            assert_eq!(texts(vcx), before[..texts(vcx).len()], "{keys}");
            vcx.simulate_keystrokes("escape");
            assert!(!palette_open(&root, vcx), "{keys}");
        }
        vcx.simulate_keystrokes("cmd-g cmd-f");
        assert!(!palette_open(&root, vcx));
    }

    /// Klik kedua dari klik ganda di palet tidak sampai ke kode di belakangnya.
    #[gpui_kit::test]
    fn second_click_does_not_reach_the_code(cx: &mut TestAppContext) {
        let line = "kata ".repeat(40);
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", &format!("{line}\n").repeat(9));
        vcx.simulate_keystrokes("cmd-g");
        vcx.simulate_input("2");
        let row = vcx.debug_bounds("palette-row-0").unwrap().center();
        drag(vcx, row, 0., 1);
        assert!(!palette_open(&root, vcx));
        drag(vcx, row, 0., 2);
        let cursor = vcx.update(|_, cx| backend.cursor(cx));
        assert_eq!((cursor.line, cursor.column), (1, 0));

        vcx.simulate_keystrokes("cmd-g");
        let palette = vcx.debug_bounds("palette").unwrap();
        let outside = palette.bottom_left() + point(px(40.), px(20.));
        drag(vcx, outside, 0., 1);
        assert!(!palette_open(&root, vcx));
        drag(vcx, outside, 0., 2);
        let cursor = vcx.update(|_, cx| backend.cursor(cx));
        assert_eq!((cursor.line, cursor.column), (1, 0));
    }

    /// Klik kedua dari klik ganda di pemberitahuan tidak mengenai tombol atau
    /// kode yang bergeser ke sana.
    #[gpui_kit::test]
    fn second_click_on_a_notice_does_nothing(cx: &mut TestAppContext) {
        let text = "satu dua tiga\n".repeat(80);
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", &text);
        for button in ["disk-keep", "disk-reload", "draft-save"] {
            root.update(vcx, |root, cx| {
                root.editor_pane
                    .update(cx, |pane, cx| pane.show_notices(None, cx));
            });
            vcx.run_until_parked();
            let before = vcx.update(|_, cx| backend.cursor(cx));
            let place = vcx.debug_bounds(button).unwrap().center();
            drag(vcx, place, 0., 1);
            vcx.run_until_parked();
            assert!(vcx.debug_bounds("notice-disk").is_none(), "{button}");
            assert!(
                vcx.debug_bounds("code").unwrap().contains(&place),
                "{button}"
            );
            drag(vcx, place, 0., 2);
            vcx.run_until_parked();
            let after = vcx.update(|_, cx| (backend.cursor(cx), backend.selection(cx)));
            let after = (after.0.line, after.0.column, after.1.is_empty());
            assert_eq!(after, (before.line, before.column, true), "{button}");
        }
    }

    /// Klik di tulisan pemberitahuan atau di sekitarnya tidak mengambil ketikan
    /// dari kode.
    #[gpui_kit::test]
    fn clicking_a_notice_keeps_typing_in_the_code(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "satu\n");
        root.update(vcx, |root, cx| {
            root.editor_pane
                .update(cx, |pane, cx| pane.show_notices(None, cx));
        });
        vcx.run_until_parked();
        let notice = vcx.debug_bounds("notice-draft").unwrap();
        let text = notice.origin + point(px(40.), px(22.));
        let around = notice.bottom_left() + point(px(-6.), px(6.));
        for (place, button, expected) in [
            (text, MouseButton::Left, "xsatu\n"),
            (around, MouseButton::Left, "xxsatu\n"),
            (text, MouseButton::Right, "xxxsatu\n"),
        ] {
            vcx.simulate_mouse_down(place, button, Modifiers::none());
            vcx.simulate_mouse_up(place, button, Modifiers::none());
            vcx.simulate_input("x");
            assert_eq!(text_of(vcx, &backend), expected, "{button:?}");
        }
    }

    const NO_FOLDER: &str = "Buka folder untuk mulai";
    const NO_FILE: &str = "Belum ada file yang terbuka";

    /// Window tanpa folder; `files` ditulis di command line.
    fn without_folder(
        cx: &mut TestAppContext,
        files: Vec<PathBuf>,
    ) -> (Entity<KilatWindow>, &mut VisualTestContext) {
        cx.update(gpui_kit::init);
        cx.update(|cx| crate::bind_global_keys(&Keymap::default(), cx));
        open_kilat(
            cx,
            MainWindowInit {
                workspace: None,
                files,
                settings: Settings::default(),
                drafts: None,
                config_dir: None,
                watch_files: false,
                started: Instant::now(),
            },
        )
    }

    fn open(root: &Entity<KilatWindow>, vcx: &mut VisualTestContext, file: &Path) {
        root.update_in(vcx, |root, window, cx| {
            root.open_files(vec![file.to_path_buf()], window, cx)
        });
        vcx.run_until_parked();
    }

    /// AC T30: halaman tanpa folder menawarkan yang sama dengan Cmd+O, dan
    /// sidebar tidak tampil.
    #[gpui_kit::test]
    fn page_without_a_folder_opens_one_like_cmd_o(cx: &mut TestAppContext) {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.txt");
        fs::write(&file, "satu\n").unwrap();
        let (root, vcx) = without_folder(cx, Vec::new());
        vcx.run_until_parked();
        for shown in [
            "kilat-bolt",
            NO_FOLDER,
            "open -a Kilat ~/projects/nama-folder",
            concat!("Kilat ", env!("CARGO_PKG_VERSION")),
        ] {
            assert!(vcx.debug_bounds(shown).is_some(), "{shown}");
        }
        // Tanpa sidebar Cmd+B tidak berpengaruh; file yang dibuka sesudahnya
        // tetap tampil bersama sidebar.
        vcx.simulate_keystrokes("cmd-b");
        vcx.run_until_parked();
        for hidden in ["sidebar-toggle", NO_FILE] {
            assert!(vcx.debug_bounds(hidden).is_none(), "{hidden}");
        }

        let button = vcx.debug_bounds("open-folder").unwrap().center();
        click(vcx, button, 1);
        click(vcx, button, 2);
        vcx.run_until_parked();
        assert!(vcx.did_prompt_for_paths());
        vcx.simulate_path_prompt_response(|options| {
            assert!(options.files && options.directories);
            None
        });
        assert!(
            !vcx.did_prompt_for_paths(),
            "klik ganda membuka satu dialog"
        );
        vcx.simulate_keystrokes("cmd-o");
        vcx.run_until_parked();
        assert!(vcx.did_prompt_for_paths());

        // Sidebar yang baru tampil langsung mengikuti tarikan pembatasnya.
        open(&root, vcx, &file);
        assert!(vcx.debug_bounds(NO_FOLDER).is_none());
        for right in [264., 324.] {
            let toggle = vcx.debug_bounds("sidebar-toggle").unwrap();
            assert_eq!(toggle.right(), px(right));
            drag(vcx, point(px(right + 8.), px(400.)), 60., 1);
            vcx.run_until_parked();
        }
    }

    /// Sidebar kembali seperti semula sesudah halaman tanpa folder tampil.
    #[gpui_kit::test]
    fn sidebar_survives_the_page_without_a_folder(cx: &mut TestAppContext) {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.txt");
        fs::write(&file, "satu\n").unwrap();
        let (root, vcx) = without_folder(cx, vec![file.clone()]);
        vcx.run_until_parked();
        let toggle = |vcx: &mut VisualTestContext| {
            vcx.run_until_parked();
            let toggle = vcx.debug_bounds("sidebar-toggle");
            toggle.map(|toggle| f32::from(toggle.right()))
        };
        let at = |x| point(px(x), px(400.));
        let none = Modifiers::none();

        // File ditutup selagi pembatas sidebar ditarik; tarikannya selesai
        // bersama tombol mouse-nya.
        assert_eq!(toggle(vcx), Some(264.));
        vcx.simulate_mouse_down(at(272.), MouseButton::Left, none);
        for x in [300., 332.] {
            vcx.simulate_mouse_move(at(x), MouseButton::Left, none);
        }
        vcx.simulate_keystrokes("cmd-w");
        assert_eq!(toggle(vcx), None);
        assert!(vcx.debug_bounds(NO_FOLDER).is_some());
        vcx.simulate_mouse_up(at(332.), MouseButton::Left, none);
        // Dari halaman itu pembatasnya tidak bisa ditarik.
        drag(vcx, at(332.), 60., 1);
        open(&root, vcx, &file);
        assert_eq!(toggle(vcx), Some(324.));
        vcx.simulate_mouse_move(at(500.), None, none);
        assert_eq!(toggle(vcx), Some(324.));

        // Tombol sidebar tidak ikut tampil kalau sidebarnya sedang disembunyikan.
        vcx.simulate_keystrokes("cmd-b");
        assert!(toggle(vcx).is_some());
        vcx.simulate_keystrokes("cmd-w");
        assert_eq!(toggle(vcx), None);
        drag(vcx, at(2.), 400., 1);
        open(&root, vcx, &file);
        vcx.simulate_keystrokes("cmd-b");
        assert_eq!(toggle(vcx), Some(324.));
    }

    /// AC T30: di folder tanpa file terbuka, file yang ditutup bisa dibuka lagi
    /// selama masih ada di disk.
    #[gpui_kit::test]
    fn page_without_a_file_reopens_the_closed_one(cx: &mut TestAppContext) {
        let (root, vcx, tmp) = project_window(cx, &["a.txt"]);
        let file = tmp.path().canonicalize().unwrap().join("a.txt");
        let text = "satu dua tiga\n".repeat(80);
        vcx.run_until_parked();
        let hint = "Tekan ⌘P untuk mencari file, atau pilih dari daftar file.";
        for shown in [NO_FILE, hint, "folder-name"] {
            assert!(vcx.debug_bounds(shown).is_some(), "{shown}");
        }
        assert!(vcx.debug_bounds(NO_FOLDER).is_none());
        assert!(vcx.debug_bounds("reopen-closed").is_none());

        // Kabar dari pemantau file tidak selalu ada, misalnya untuk file di
        // luar folder.
        for told in [true, false] {
            fs::write(&file, &text).unwrap();
            open(&root, vcx, &file);
            assert!(vcx.debug_bounds(NO_FILE).is_none());
            vcx.simulate_keystrokes("cmd-w");
            vcx.run_until_parked();

            // Klik kedua dari klik ganda jatuh di kode yang baru tampil.
            let button = vcx.debug_bounds("reopen-closed").unwrap().center();
            click(vcx, button, 1);
            vcx.run_until_parked();
            assert!(vcx.debug_bounds("code").unwrap().contains(&button));
            click(vcx, button, 2);
            vcx.run_until_parked();
            let backend = backend_of(&root, vcx);
            let (cursor, selection) =
                vcx.update(|_, cx| (backend.cursor(cx), backend.selection(cx)));
            assert_eq!((cursor.line, cursor.column), (0, 0));
            assert!(selection.is_empty());
            assert!(typing_in_code(vcx));

            vcx.simulate_keystrokes("cmd-w");
            vcx.run_until_parked();
            fs::remove_file(&file).unwrap();
            if told {
                root.update_in(vcx, |root, window, cx| {
                    root.on_disk_change(std::slice::from_ref(&file), window, cx)
                });
            } else {
                vcx.simulate_keystrokes("cmd-shift-t");
            }
            vcx.run_until_parked();
            assert!(vcx.debug_bounds("reopen-closed").is_none(), "{told}");
            assert!(vcx.debug_bounds(NO_FILE).is_some());
        }

        // Yang gagal dibuka lagi tidak ditawarkan lagi.
        fs::write(&file, &text).unwrap();
        open(&root, vcx, &file);
        vcx.simulate_keystrokes("cmd-w");
        vcx.run_until_parked();
        fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
        let button = vcx.debug_bounds("reopen-closed").unwrap().center();
        click(vcx, button, 1);
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("notice-error").is_some());
        assert!(vcx.debug_bounds("reopen-closed").is_none());
    }

    /// Petunjuknya mengikuti `keymap.toml`: pintasan bertingkat tampil lengkap,
    /// dan yang dihapus tidak disebut.
    #[gpui_kit::test]
    fn search_hint_on_the_page_follows_the_keymap(cx: &mut TestAppContext) {
        let (_root, vcx, tmp) = project_window(cx, &[]);
        let dir = ConfigDir::new(tmp.path());
        for (keys, hint) in [
            (
                "cmd-k cmd-p",
                "Tekan ⌘K ⌘P untuk mencari file, atau pilih dari daftar file.",
            ),
            ("", "Pilih dari daftar file."),
        ] {
            let keymap = format!("[bindings]\nquick_open = \"{keys}\"\n");
            fs::write(dir.keymap_path(), keymap).unwrap();
            vcx.update(|window, cx| {
                cx.clear_key_bindings();
                crate::keymap::bind(&Keymap::load(&dir).value, cx);
                window.refresh();
            });
            vcx.run_until_parked();
            assert!(vcx.debug_bounds(hint).is_some(), "{hint}");
        }
    }

    /// File yang dibuka bersama Kilat tidak didahului teks halaman kosong. Kalau
    /// gagal dibuka, sebabnya tampil di halaman itu.
    #[gpui_kit::test]
    fn empty_page_does_not_flash_while_a_file_loads(cx: &mut TestAppContext) {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.txt");
        fs::write(&file, "satu\n").unwrap();
        let (root, vcx) = without_folder(cx, vec![file]);
        // Frame pertama digambar sebelum filenya selesai dibaca.
        assert!(vcx.debug_bounds("empty-page").is_some());
        for text in [NO_FOLDER, NO_FILE] {
            assert!(vcx.debug_bounds(text).is_none(), "{text}");
        }
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("code").is_some());

        let image = tmp.path().join("gambar.png");
        fs::write(&image, [0xff, 0xfe, 0x00]).unwrap();
        vcx.simulate_keystrokes("cmd-w");
        open(&root, vcx, &image);
        for shown in [NO_FOLDER, "notice-error"] {
            assert!(vcx.debug_bounds(shown).is_some(), "{shown}");
        }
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
    #[should_panic(expected = "not implemented")]
    fn dragging_the_bar_without_a_folder_moves_the_window(cx: &mut TestAppContext) {
        let (_root, vcx) = without_folder(cx, Vec::new());
        vcx.run_until_parked();
        drag(vcx, point(px(640.), px(20.)), 6., 1);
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
        cx.update(|cx| crate::bind_global_keys(&Keymap::default(), cx));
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

    /// Cari `text` di project lewat halaman pencarian.
    fn search(vcx: &mut VisualTestContext, text: &str) {
        vcx.simulate_keystrokes("cmd-shift-f");
        vcx.simulate_input(text);
        settle(vcx);
    }

    /// Lewati jeda sebelum pencarian mulai, atau animasi tutup dialog.
    fn settle(vcx: &mut VisualTestContext) {
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        vcx.run_until_parked();
    }

    /// Isi kolom pencarian, atau `None` kalau halaman file yang tampil.
    fn search_page(root: &Entity<KilatWindow>, vcx: &mut VisualTestContext) -> Option<String> {
        let shown = vcx.debug_bounds("search-field").is_some();
        shown.then(|| root.read_with(vcx, |root, cx| root.project_search.read(cx).query_text(cx)))
    }

    /// Apakah ketikan masuk ke kode.
    fn typing_in_code(vcx: &mut VisualTestContext) -> bool {
        vcx.update(|window, _| {
            let stack = window.context_stack();
            stack
                .iter()
                .any(|entry| entry.get("mode").is_some_and(|mode| mode == "editor"))
        })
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

    /// AC T24: daftar berubah saat sidebar disembunyikan. Baris tree tetap di
    /// tempatnya saat tampil lagi.
    #[gpui_kit::test]
    fn rows_stay_put_while_their_list_is_hidden(cx: &mut TestAppContext) {
        let names: Vec<_> = (0..60).map(|ix| format!("f{ix:02}.txt")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let (root, vcx, _tmp) = project_window(cx, &names);
        let places = [0, 9].map(|ix| row(vcx, "tree-row", ix));
        // Bertambah saat terlihat, berkurang saat tersembunyi.
        open_in_order(&root, vcx, &names[..5]);
        assert_eq!(row(vcx, "tree-row", 9), places[1]);
        vcx.simulate_keystrokes("cmd-b cmd-w cmd-w cmd-w cmd-w cmd-w cmd-b");
        assert_eq!([0, 9].map(|ix| row(vcx, "tree-row", ix)), places);
        // Bertambah saat tersembunyi, berkurang saat terlihat.
        vcx.simulate_keystrokes("cmd-b");
        open_in_order(&root, vcx, &names[..5]);
        vcx.simulate_keystrokes("cmd-b");
        assert_eq!(row(vcx, "tree-row", 9), places[1]);
        vcx.simulate_keystrokes("cmd-w cmd-w cmd-w cmd-w cmd-w");
        assert_eq!([0, 9].map(|ix| row(vcx, "tree-row", ix)), places);
        assert!(listed(&root, vcx).is_empty());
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

    /// AC T24: tree yang pendek tidak bisa digulir, jadi barisnya bergeser saat
    /// daftar muncul. Klik kedua di titik yang sama tetap milik file pertama,
    /// bukan baris, judul bagian, atau tombol yang kini ada di sana.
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
    }

    /// Klik berulang di tombol tutup menutup file berikutnya yang naik ke sana,
    /// dan berhenti saat daftarnya habis: tidak mengenai tree atau tombolnya.
    /// Sama saja di halaman file dan halaman pencarian.
    #[gpui_kit::test]
    fn repeated_clicks_on_close_stay_inside_the_open_list(cx: &mut TestAppContext) {
        let names = ["a.txt", "b.txt", "c.txt"];
        let (root, vcx, _tmp) = project_window(cx, &names);
        for (from, page) in (0..names.len()).flat_map(|from| [(from, ""), (from, "cmd-shift-f")]) {
            open_in_order(&root, vcx, &names);
            vcx.simulate_keystrokes(page);
            let row = row(vcx, "open-row", from).center();
            vcx.simulate_mouse_move(row, None, Modifiers::none());
            let close = self::row(vcx, "open-close", from).center();
            for click_count in 1..=5 {
                click(vcx, close, click_count);
                let left = (names.len() - from).saturating_sub(click_count);
                assert_eq!(listed(&root, vcx).len(), from + left);
                assert!(!vcx.update(|window, cx| window.has_active_dialog(cx)));
                assert_eq!(search_page(&root, vcx).is_some(), !page.is_empty());
            }
        }
    }

    /// AC T25: baris di atas daftar Terbuka sama dengan Cmd+P dan Cmd+Shift+F,
    /// dan menekannya tidak memindahkan fokus dari kode.
    #[gpui_kit::test]
    fn sidebar_rows_work_like_their_shortcuts(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "");
        let list = vcx.debug_bounds("open-files").unwrap();
        for (ix, (row, shortcut)) in [("find-file", "cmd-p"), ("find-in-project", "cmd-shift-f")]
            .into_iter()
            .enumerate()
        {
            let bounds = vcx.debug_bounds(row).unwrap();
            assert_eq!(bounds.origin, point(px(8.), px(44. + 28. * ix as f32)));
            assert_eq!(bounds.size, size(px(264.), px(28.)));
            assert!(bounds.bottom() < list.top());
            for by_mouse in [true, false] {
                if by_mouse {
                    click(vcx, bounds.center(), 1);
                } else {
                    vcx.simulate_keystrokes(shortcut);
                }
                let shown =
                    root.read_with(vcx, |root, _| [root.quick_open_visible, root.search_open]);
                assert_eq!(shown, [ix == 0, ix == 1], "{row}");
                vcx.simulate_keystrokes("escape");
                vcx.simulate_input("x");
            }
        }
        assert_eq!(text_of(vcx, &backend), "xxxx");

        // Halaman pencarian menggantikan palet Cari file, tetapi tidak
        // sebaliknya: paletnya tampil di atas halaman itu.
        for (keys, shown) in [
            ("cmd-p cmd-shift-f", [false, true]),
            ("cmd-p", [true, true]),
            ("escape", [false, true]),
            ("escape", [false, false]),
        ] {
            vcx.simulate_keystrokes(keys);
            let now = root.read_with(vcx, |root, _| [root.quick_open_visible, root.search_open]);
            assert_eq!(now, shown, "{keys}");
        }
    }

    /// Tanpa folder tidak ada yang bisa dicari.
    #[gpui_kit::test]
    fn search_rows_need_a_folder(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (_root, vcx) = open_kilat(
            cx,
            MainWindowInit {
                workspace: None,
                files: Vec::new(),
                settings: Settings::default(),
                drafts: None,
                config_dir: None,
                watch_files: false,
                started: Instant::now(),
            },
        );
        for row in ["find-file", "find-in-project"] {
            assert!(vcx.debug_bounds(row).is_none(), "{row}");
        }
    }

    /// AC T25: halaman pencarian tidak mengubah sidebar, juga saat sidebar
    /// disembunyikan. Esc dan tombol tutup kembali ke file semula beserta
    /// seleksi dan fokusnya.
    #[gpui_kit::test]
    fn closing_the_search_page_returns_to_the_file(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "");
        let sidebar = |vcx: &mut VisualTestContext| {
            [
                "sidebar-toggle",
                "folder-name",
                "find-in-project",
                "open-row-0",
                "tree-row-0",
            ]
            .map(|id| vcx.debug_bounds(id))
        };
        for toggle_sidebar in ["", "cmd-b"] {
            vcx.simulate_keystrokes(toggle_sidebar);
            let before = sidebar(vcx);
            for by_mouse in [false, true] {
                vcx.update(|window, cx| {
                    let language = kilat_syntax::LanguageId::PlainText;
                    backend.set_text("satu dua\n", language, window, cx);
                });
                place(vcx, &backend, 5..8);
                search(vcx, "satu");
                assert_eq!(search_page(&root, vcx).as_deref(), Some("satu"));
                assert!(vcx.debug_bounds("page-name").is_none());
                assert_eq!(sidebar(vcx), before);
                if by_mouse {
                    let close = vcx.debug_bounds("search-close").unwrap().center();
                    click(vcx, close, 1);
                } else {
                    vcx.simulate_keystrokes("escape");
                }
                assert_eq!(search_page(&root, vcx), None);
                assert!(vcx.debug_bounds("page-name").is_some());
                vcx.simulate_input("tiga");
                assert_eq!(text_of(vcx, &backend), "satu tiga\n");
            }
        }
    }

    /// AC T25: Esc bekerja di mana pun fokusnya, misalnya setelah Tab
    /// memindahkannya ke tombol di sidebar.
    #[gpui_kit::test]
    fn escape_closes_the_search_page_from_the_sidebar(cx: &mut TestAppContext) {
        let (root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        vcx.simulate_keystrokes("cmd-shift-f shift-tab");
        assert!(!vcx.update(|window, _| super::focus_is_in("ProjectSearch", window)));
        vcx.simulate_keystrokes("escape");
        assert_eq!(search_page(&root, vcx), None);
        assert!(typing_in_code(vcx));
        // Halaman di bawah palet tidak ikut tertutup.
        vcx.simulate_keystrokes("cmd-shift-f cmd-p tab escape");
        assert!(search_page(&root, vcx).is_some());
    }

    /// AC T25: kalau tadi mengetik di find bar, fokusnya kembali ke sana. File
    /// yang dibuka dari hasil tetap mendapat fokusnya sendiri.
    #[gpui_kit::test]
    fn search_page_remembers_the_find_bar(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "satu dua\n");
        vcx.simulate_keystrokes("cmd-f");
        for by_mouse in [false, true] {
            if by_mouse {
                let row = vcx.debug_bounds("find-in-project").unwrap().center();
                click(vcx, row, 1);
            }
            search(vcx, "dua");
            vcx.simulate_keystrokes("escape");
            assert!(vcx.update(|window, _| super::focus_is_in("FindBar", window)));
            vcx.simulate_input("x");
            assert_eq!(text_of(vcx, &backend), "satu dua\n");
        }
        // Tombol find bar tidak bisa menerima fokusnya lagi.
        vcx.simulate_keystrokes("cmd-f tab cmd-shift-f escape");
        assert!(typing_in_code(vcx));

        vcx.simulate_keystrokes("cmd-shift-f enter");
        assert_eq!(search_page(&root, vcx), None);
        vcx.simulate_input("x");
        assert_eq!(text_of(vcx, &backend), "satu xdua\n");
    }

    /// AC T25: fokus yang hilang bersama elemennya pindah ke halaman yang
    /// tampil. Tanpa itu semua pintasan mati.
    #[gpui_kit::test]
    fn focus_moves_to_the_page_when_its_element_disappears(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["isi/c.txt", "a.txt", "b.txt"]);
        open_in_order(&root, vcx, &["a.txt", "b.txt"]);
        let folder = row(vcx, "tree-row", 0).center();
        click(vcx, folder, 1);
        assert!(!typing_in_code(vcx));
        vcx.simulate_keystrokes("cmd-b");
        assert!(typing_in_code(vcx));
        vcx.simulate_keystrokes("cmd-b cmd-shift-f shift-tab cmd-b");
        assert!(vcx.update(|window, _| super::focus_is_in("ProjectSearch", window)));

        // Selama find bar tampil, file yang diaktifkan tidak mengambil fokus.
        vcx.simulate_keystrokes("escape cmd-f");
        let code = point(px(800.), px(500.));
        click(vcx, code, 1);
        for (keys, active) in [
            ("cmd-alt-right", "*a.txt"),
            ("cmd-w", "*b.txt"),
            ("cmd-shift-t", "*a.txt"),
        ] {
            vcx.simulate_keystrokes(keys);
            vcx.run_until_parked();
            assert!(listed(&root, vcx).contains(&active.into()), "{keys}");
            assert!(typing_in_code(vcx), "{keys}");
        }
    }

    /// AC T25: selama halamannya tampil, ketikan selalu masuk ke kolom isian,
    /// juga setelah file ditutup, sidebar disembunyikan, atau area lain diklik.
    #[gpui_kit::test]
    fn typing_stays_in_the_search_field(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["a.txt", "b.txt", "c.txt"]);
        open_in_order(&root, vcx, &["a.txt", "b.txt", "c.txt"]);
        search(vcx, "n");
        let mut typed = String::from("n");
        let mut check = |vcx: &mut VisualTestContext, step: &str| {
            vcx.simulate_input("e");
            typed.push('e');
            assert_eq!(search_page(&root, vcx).as_ref(), Some(&typed), "{step}");
        };
        for keys in [
            "cmd-w",
            "cmd-b",
            "cmd-b",
            "cmd-s",
            "cmd-p escape",
            // Isiannya terpilih semua; `right` memindahkan kursor ke akhir.
            "cmd-p cmd-shift-f right",
            "cmd-w cmd-w",
        ] {
            vcx.simulate_keystrokes(keys);
            vcx.run_until_parked();
            check(vcx, keys);
        }
        assert!(listed(&root, vcx).is_empty());
        for (position, area) in [
            (point(px(1100.), px(22.)), "baris atas"),
            (point(px(800.), px(700.)), "halaman"),
            (point(px(100.), px(700.)), "tree"),
        ] {
            click(vcx, position, 1);
            check(vcx, area);
        }
        for button in ["project-case", "project-regex"] {
            let button = vcx.debug_bounds(button).unwrap().center();
            click(vcx, button, 1);
            check(vcx, "pilihan");
        }
        // "File Baru…" di menu tree dibatalkan: dialognya mengembalikan fokus ke
        // tree.
        let file = row(vcx, "tree-row", 1).center();
        vcx.simulate_mouse_down(file, MouseButton::Right, Modifiers::none());
        vcx.simulate_mouse_up(file, MouseButton::Right, Modifiers::none());
        vcx.simulate_keystrokes("down enter");
        assert!(vcx.update(|window, cx| window.has_active_dialog(cx)));
        vcx.simulate_keystrokes("escape");
        settle(vcx);
        check(vcx, "menu tree");
        vcx.simulate_keystrokes("escape");
        assert_eq!(search_page(&root, vcx), None);
    }

    /// AC T25: setiap cara membuka atau berpindah file meninggalkan halaman
    /// pencarian, dan ketikan berikutnya masuk ke file itu.
    #[gpui_kit::test]
    fn opening_a_file_leaves_the_search_page(cx: &mut TestAppContext) {
        let names = ["a.txt", "b.txt", "c.txt", "d.txt", "e.txt"];
        let (root, vcx, _tmp) = project_window(cx, &names);
        open_in_order(&root, vcx, &names[..3]);
        for (clicked, keys, active) in [
            (Some(("open-row", 1)), vec![], "b.txt"),
            (Some(("open-row", 1)), vec![], "b.txt"),
            (Some(("tree-row", 3)), vec![], "d.txt"),
            (None, vec!["cmd-alt-right"], "c.txt"),
            (None, vec!["cmd-alt-left"], "d.txt"),
            (None, vec!["cmd-w", "cmd-shift-t"], "d.txt"),
            (None, vec!["cmd-p", "c . t x t", "enter"], "c.txt"),
        ] {
            let step = format!("{clicked:?} {keys:?}");
            search(vcx, "needle");
            if let Some((kind, ix)) = clicked {
                let position = row(vcx, kind, ix).center();
                click(vcx, position, 1);
            }
            for keys in keys {
                vcx.simulate_keystrokes(keys);
                vcx.run_until_parked();
            }
            assert_eq!(search_page(&root, vcx), None, "{step}");
            assert!(typing_in_code(vcx), "{step}");
            let listed = listed(&root, vcx);
            let shown = listed.iter().find(|name| name.starts_with('*')).unwrap();
            assert!(shown.ends_with(active), "{step}: {listed:?}");
        }
        for keys in ["cmd-f", "cmd-alt-f"] {
            vcx.simulate_keystrokes("cmd-shift-f");
            vcx.simulate_keystrokes(keys);
            assert_eq!(search_page(&root, vcx), None, "{keys}");
            assert!(vcx.update(|window, _| super::focus_is_in("FindBar", window)));
        }

        // File yang diminta sebelum halaman ini dibuka tidak menutupnya saat
        // selesai dimuat. File yang gagal dibuka menampilkan pesannya di
        // halaman file.
        let request = |vcx: &mut VisualTestContext, name: &str| {
            root.update_in(vcx, |root, window, cx| {
                let file = root.workspace.as_ref().unwrap().root().join(name);
                root.editor_pane
                    .update(cx, |pane, cx| pane.open(file, true, window, cx));
            });
        };
        request(vcx, "e.txt");
        vcx.simulate_keystrokes("cmd-shift-f");
        assert!(listed(&root, vcx).contains(&"*e.txt".into()));
        vcx.simulate_input("x");
        assert_eq!(search_page(&root, vcx).as_deref(), Some("x"));
        request(vcx, "tidak-ada.txt");
        vcx.run_until_parked();
        assert_eq!(search_page(&root, vcx), None);
        assert!(typing_in_code(vcx));
    }

    /// AC T25: teks jumlah untuk setiap keadaan. Kedua pilihan langsung
    /// mengulang pencarian.
    #[gpui_kit::test]
    fn search_status_describes_the_results(cx: &mut TestAppContext) {
        let (_root, vcx, tmp) = project_window(cx, &["a.txt", "b.txt"]);
        fs::write(tmp.path().join("a.txt"), "needle\nNeedle needle\n(\n").unwrap();
        let shows = |vcx: &mut VisualTestContext, status: &'static str| {
            assert!(
                vcx.debug_bounds(status).is_some(),
                "{status:?} tidak tampil"
            );
        };
        vcx.simulate_keystrokes("cmd-shift-f");
        shows(vcx, "");
        vcx.simulate_input("needle");
        shows(vcx, "Mencari…");
        settle(vcx);
        shows(vcx, "3 hasil di 2 file");
        search(vcx, "tidak ada");
        shows(vcx, "Tidak ada hasil");

        let toggle = |vcx: &mut VisualTestContext, button: &'static str| {
            let button = vcx.debug_bounds(button).unwrap().center();
            click(vcx, button, 1);
            settle(vcx);
        };
        search(vcx, "Needle");
        toggle(vcx, "project-case");
        shows(vcx, "1 hasil di 1 file");
        search(vcx, "(");
        shows(vcx, "1 hasil di 1 file");
        toggle(vcx, "project-regex");
        shows(vcx, "Regex tidak valid");
        vcx.simulate_keystrokes("cmd-a backspace");
        shows(vcx, "");

        // Lebih banyak dari batas hasil.
        fs::write(tmp.path().join("a.txt"), "x\n".repeat(10_001)).unwrap();
        search(vcx, "x");
        shows(vcx, "10000+ hasil di 1 file");
    }

    /// AC T25: hasil dikelompokkan per file, dan nomor serta kodenya sejajar
    /// dengan halaman file, juga setelah ukuran hurufnya diubah.
    #[gpui_kit::test]
    fn results_line_up_with_the_code(cx: &mut TestAppContext) {
        let text = "x\n".repeat(98) + "    needle\nneedle\n";
        let (root, vcx, backend, _tmp) = editor_window(cx, "src/a.rs", &text);
        place(vcx, &backend, 0..0);
        for zoom in [0., 6.] {
            root.update(vcx, |root, cx| root.set_zoom(zoom, cx));
            vcx.run_until_parked();
            let (code_left, line_height) = vcx.update(|_, cx| {
                let state = backend.state().read(cx);
                let first = state.range_to_bounds(&(0..1)).unwrap();
                (first.left(), state.line_height().unwrap())
            });
            // Tata letak dibulatkan ke setengah piksel, kode di editor tidak.
            let aligned = |left: Pixels| (left - code_left).abs() < px(0.5);

            search(vcx, "needle");
            let heading = row(vcx, "search-row", 0);
            assert_eq!(heading.top(), px(44.));
            assert_eq!(heading.size.height, px(40.));
            assert!(aligned(row(vcx, "search-name", 0).left()));
            for ix in 1..=2 {
                let line = row(vcx, "search-row", ix);
                assert_eq!(line.top(), heading.bottom() + line_height * (ix - 1) as f32);
                assert_eq!(line.size, size(heading.size.width, line_height));
                assert!(aligned(row(vcx, "search-text", ix).left()));
            }
            vcx.simulate_keystrokes("escape");
        }
    }

    /// AC T25: panah melewati judul file dan memutar di kedua ujung. Hasil yang
    /// terpilih selalu terlihat, bersama judulnya kalau ia yang pertama.
    #[gpui_kit::test]
    fn arrows_move_between_results(cx: &mut TestAppContext) {
        let names: Vec<_> = (0..40).map(|ix| format!("f{ix:02}.txt")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let (root, vcx, _tmp) = project_window(cx, &names);
        search(vcx, "needle");
        let page = Bounds::from_corners(point(px(272.), px(44.)), point(px(1280.), px(800.)));
        let selected = |vcx: &mut VisualTestContext| {
            let ix = root.read_with(vcx, |root, cx| root.project_search.read(cx).selected());
            let result = row(vcx, "search-row", ix);
            assert!(page.top() <= result.top() && result.bottom() <= page.bottom());
            ix
        };
        assert_eq!(selected(vcx), 1);
        for ix in (3..80).step_by(2).chain([1]) {
            vcx.simulate_keystrokes("down");
            assert_eq!(selected(vcx), ix);
        }
        assert_eq!(row(vcx, "search-row", 0).top(), page.top());
        for ix in (1..80).step_by(2).rev() {
            vcx.simulate_keystrokes("up");
            assert_eq!(selected(vcx), ix);
            if ix < 79 {
                assert!(
                    row(vcx, "search-row", ix - 1).top() >= page.top(),
                    "judul {ix}"
                );
            }
        }
    }

    /// AC T25: hasil, gulirannya, dan pilihannya tetap ada saat halamannya
    /// dibuka lagi. Klik kedua di hasil yang sama tidak mengenai kode, dan
    /// pencarian berikutnya mulai lagi dari hasil pertama.
    #[gpui_kit::test]
    fn results_stay_put_while_files_open(cx: &mut TestAppContext) {
        let names: Vec<_> = (0..40).map(|ix| format!("f{ix:02}.txt")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let (root, vcx, _tmp) = project_window(cx, &names);
        search(vcx, "needle");
        let first = row(vcx, "search-row", 0);
        vcx.simulate_keystrokes("up");
        for ix in [79, 77, 75] {
            let place = row(vcx, "search-row", ix);
            for click_count in [1, 2] {
                click(vcx, place.center(), click_count);
                assert_eq!(search_page(&root, vcx), None);
                let position = vcx.debug_bounds("Baris 1, kolom 1");
                assert!(position.is_some(), "klik ke-{click_count}");
            }
            vcx.simulate_keystrokes("cmd-shift-f");
            assert_eq!(row(vcx, "search-row", ix), place);
            let selected = root.read_with(vcx, |root, cx| root.project_search.read(cx).selected());
            assert_eq!(selected, ix);
        }
        assert_eq!(listed(&root, vcx).len(), 3);
        search(vcx, "need");
        assert_eq!(row(vcx, "search-row", 0), first);
        let selected = root.read_with(vcx, |root, cx| root.project_search.read(cx).selected());
        assert_eq!(selected, 1);
    }

    /// Jalankan tugas satu per satu sampai hasil pertama tergambar.
    /// `advance_clock` tidak dipakai karena menjalankan semua tugas yang siap.
    fn first_result(vcx: &mut VisualTestContext) {
        let dispatcher = vcx.executor().dispatcher().clone();
        let scheduler = dispatcher.as_test().unwrap().scheduler();
        while vcx.debug_bounds("search-row-1").is_none() {
            assert!(vcx.executor().tick() || scheduler.advance_clock_to_next_timer());
        }
    }

    /// Warna kode di baris hasil `ix`.
    fn result_styles(
        root: &Entity<KilatWindow>,
        vcx: &mut VisualTestContext,
        ix: usize,
    ) -> Vec<(std::ops::Range<usize>, Option<gpui_kit::Hsla>)> {
        root.read_with(vcx, |root, cx| {
            let styles = root.project_search.read(cx).styles(ix).into_iter();
            styles.map(|(range, style)| (range, style.color)).collect()
        })
    }

    /// AC T26: teks hasil tampil dulu tanpa warna, lalu hanya file yang terlihat
    /// yang diwarnai.
    #[gpui_kit::test]
    fn visible_results_are_colored_after_they_appear(cx: &mut TestAppContext) {
        let names: Vec<_> = (0..200).map(|ix| format!("f{ix:03}.rs")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let (root, vcx, tmp) = project_window(cx, &names);
        for name in &names {
            fs::write(tmp.path().join(name), "fn needle() {}\n").unwrap();
        }
        // Setiap file: satu judul, lalu satu hasil.
        let results = || (1..400).step_by(2);
        let colored = |vcx: &mut VisualTestContext| {
            let colored = results().filter(|ix| !result_styles(&root, vcx, *ix).is_empty());
            colored.collect::<Vec<_>>()
        };
        let shown = |vcx: &mut VisualTestContext| {
            let shown = results().filter(|ix| {
                vcx.debug_bounds(format!("search-row-{ix}").leak())
                    .is_some()
            });
            shown.collect::<Vec<_>>()
        };
        vcx.simulate_keystrokes("cmd-shift-f");
        vcx.simulate_input("needle");
        first_result(vcx);
        assert!(colored(vcx).is_empty());
        // Paling banyak dua file dihitung bersamaan, juga kalau pencariannya
        // diganti sebelum selesai.
        let dispatcher = vcx.executor().dispatcher().clone();
        let scheduler = dispatcher.as_test().unwrap().scheduler();
        let mut most = 0;
        for _ in 0..5 {
            root.update(vcx, |root, cx| {
                let search = &root.project_search;
                search.update(cx, |search, cx| search.start_search(Default::default(), cx));
            });
            first_result(vcx);
            for _ in 0..10 {
                scheduler.tick();
                most = most.max(scheduler.pending_task_counts().1);
            }
        }
        assert!((1..=2).contains(&most), "{most} file dihitung bersamaan");
        settle(vcx);
        let top = shown(vcx);
        assert!((5..20).contains(&top.len()));
        assert_eq!(colored(vcx), top);

        // Lompat ke hasil terakhir: yang di antaranya tidak ikut dihitung.
        vcx.simulate_keystrokes("up");
        settle(vcx);
        let bottom = shown(vcx);
        assert_eq!(bottom.last(), Some(&399));
        assert_eq!(colored(vcx), [top, bottom].concat());
    }

    /// AC T26: warna pencarian atau tema sebelumnya tidak dipakai lagi, juga
    /// yang masih dihitung saat penggantinya datang.
    #[gpui_kit::test]
    fn new_searches_and_themes_drop_the_old_colors(cx: &mut TestAppContext) {
        // Lebih banyak dari yang dihitung bersamaan.
        let names = ["a.rs", "b.rs", "c.rs"];
        let (root, vcx, tmp) = project_window(cx, &names);
        for name in names {
            fs::write(tmp.path().join(name), "// satu\nfn dua() {}\n").unwrap();
        }
        let mut settings = Settings::default();
        let mut brackets = |vcx: &mut VisualTestContext, color: &str| {
            settings.theme.bracket_colors = vec![color.into()];
            let theme = crate::theme::load(&settings, None);
            vcx.update(|_, cx| crate::theme::apply(&theme, cx));
            Some(crate::theme::hsla(theme.bracket_color(0)))
        };
        for finished in [true, false] {
            let first = brackets(vcx, "#111111");
            let wait = |vcx: &mut VisualTestContext| match finished {
                true => settle(vcx),
                false => first_result(vcx),
            };
            vcx.simulate_keystrokes("cmd-shift-f");
            vcx.simulate_input("satu");
            wait(vcx);
            vcx.simulate_keystrokes("cmd-a");
            vcx.simulate_input("dua");
            settle(vcx);
            // Warna `(` di hasil setiap file.
            let colors = |vcx: &mut VisualTestContext| {
                [1, 3, 5].map(|row| {
                    let mut styles = result_styles(&root, vcx, row).into_iter();
                    styles.find(|(range, _)| *range == (6..7))?.1
                })
            };
            assert_eq!(colors(vcx), [first; 3], "selesai: {finished}");

            vcx.simulate_keystrokes("cmd-a");
            vcx.simulate_input("fn");
            wait(vcx);
            // Dua kali: yang pertama masih dihitung saat yang kedua datang.
            brackets(vcx, "#222222");
            let last = brackets(vcx, "#333333");
            settle(vcx);
            assert_eq!(colors(vcx), [last; 3], "selesai: {finished}");
            vcx.simulate_keystrokes("escape");
        }
    }

    /// AC T26: file di atas `max_highlight_bytes` tampil tanpa warna.
    #[gpui_kit::test]
    fn large_files_have_plain_results(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(|cx| crate::bind_global_keys(&Keymap::default(), cx));
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("a.rs"), "fn needle() {}\n").unwrap();
        for (limit, colored) in [(15, true), (14, false)] {
            let mut settings = Settings::default();
            settings.files.max_highlight_bytes = limit;
            let (root, vcx) = open_kilat(
                cx,
                MainWindowInit {
                    workspace: Some(Workspace::open(tmp.path(), true).unwrap()),
                    files: Vec::new(),
                    settings,
                    drafts: None,
                    config_dir: None,
                    watch_files: false,
                    started: Instant::now(),
                },
            );
            vcx.run_until_parked();
            search(vcx, "needle");
            assert!(vcx.debug_bounds("search-text-1").is_some());
            assert_eq!(!result_styles(&root, vcx, 1).is_empty(), colored);
        }
    }

    /// AC T25: klik ganda di tombol tutup dihitung sekali. Klik keduanya tidak
    /// mengenai baris atas file yang kini ada di sana.
    #[gpui_kit::test]
    fn double_click_on_close_only_closes_the_search_page(cx: &mut TestAppContext) {
        let (root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "");
        vcx.simulate_keystrokes("cmd-shift-f");
        let close = vcx.debug_bounds("search-close").unwrap().center();
        click(vcx, close, 1);
        drag(vcx, close, 6., 2);
        assert_eq!(search_page(&root, vcx), None);
    }

    /// AC T25: di window sempit jumlahnya turun ke bawah kolom isian, dan semua
    /// tombol tetap di dalam window. Tombol window tidak pernah tertutup.
    #[gpui_kit::test]
    fn search_bar_fits_the_window(cx: &mut TestAppContext) {
        let (_root, vcx, _tmp) = project_window(cx, &["a.txt"]);
        search(vcx, "needle");
        let status = "1 hasil di 1 file";
        let left = |vcx: &mut VisualTestContext, id| vcx.debug_bounds(id).unwrap().left();
        for (keys, width, field_left, bar_height) in [
            ("", 1280., 272. + 53., 44.),
            ("", 640., 272. + 53., 68.),
            ("cmd-b", 1280., 90. + 28. + 29., 44.),
            ("", 640., 90. + 28. + 29., 68.),
        ] {
            vcx.simulate_keystrokes(keys);
            vcx.simulate_resize(size(px(width), px(400.)));
            let field = vcx.debug_bounds("search-field").unwrap();
            let close = vcx.debug_bounds("search-close").unwrap();
            assert_eq!(field.origin, point(px(field_left), px(6.)));
            assert_eq!(close.right(), px(width - 12.));
            assert!(field.right() < close.left() && field.size.width <= px(520.));
            let top = row(vcx, "search-row", 0).top();
            assert!(
                (top - px(bar_height)).abs() < px(2.),
                "lebar {width}: {top}"
            );
            let below = vcx.debug_bounds(status).unwrap().top() > field.bottom();
            assert_eq!(below, bar_height > 44.);
        }

        // Di layar penuh tempat tombol window tidak disisakan.
        vcx.update(|window, _| window.toggle_fullscreen());
        vcx.simulate_resize(size(px(1920.), px(1080.)));
        assert_eq!(left(vcx, "sidebar-toggle"), px(8.));
        assert_eq!(left(vcx, "search-field"), px(8. + 28. + 29.));
        vcx.simulate_keystrokes("cmd-b");
        assert_eq!(left(vcx, "search-field"), px(272. + 53.));
    }

    /// AC T25: menggeser mouse di kolom isian memilih teksnya. Hanya area kosong
    /// di baris atas yang memindahkan window.
    #[gpui_kit::test]
    fn pressing_the_search_field_does_not_move_the_window(cx: &mut TestAppContext) {
        let (_root, vcx, _tmp) = project_window(cx, &["a.txt"]);
        search(vcx, "needle");
        for id in ["search-field", "project-case", "project-regex"] {
            let position = vcx.debug_bounds(id).unwrap().center();
            for click_count in [1, 2] {
                drag(vcx, position, 6., click_count);
            }
        }
    }

    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    fn dragging_the_search_bar_moves_the_window(cx: &mut TestAppContext) {
        let (_root, vcx, _tmp) = project_window(cx, &["a.txt"]);
        vcx.simulate_keystrokes("cmd-shift-f");
        let close = vcx.debug_bounds("search-close").unwrap();
        drag(vcx, close.center() - point(px(60.), px(0.)), 6., 1);
    }

    /// Letak huruf pertama di kode.
    fn code_origin(
        vcx: &mut VisualTestContext,
        backend: &kilat_editor::CodeEditorBackend,
    ) -> Point<Pixels> {
        vcx.run_until_parked();
        vcx.update(|_, cx| {
            let state = backend.state().read(cx);
            state.range_to_bounds(&(0..1)).unwrap().origin
        })
    }

    /// Tombol atau kolom isian `id` diklik sebagai klik ke-`click_count`.
    fn press(vcx: &mut VisualTestContext, id: &'static str, click_count: usize) {
        let position = vcx.debug_bounds(id).unwrap().center();
        click(vcx, position, click_count);
    }

    fn assert_status(vcx: &mut VisualTestContext, status: &'static str) {
        vcx.run_until_parked();
        let shown = vcx.debug_bounds(status).is_some();
        assert!(shown, "{status:?} tidak tampil");
    }

    /// AC T27: kolom cari menggantikan keterangan file tanpa menggeser kode. Di
    /// window sempit kolom gantinya turun ke baris kedua.
    #[gpui_kit::test]
    fn find_bar_fits_the_top_bar(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "x\n");
        for (keys, width, left, replace_row) in [
            ("", 1280., 272. + 53., 0),
            ("", 640., 272. + 53., 1),
            ("cmd-b", 1280., 90. + 28. + 29., 0),
            ("", 640., 90. + 28. + 29., 1),
        ] {
            vcx.simulate_keystrokes(keys);
            vcx.simulate_resize(size(px(width), px(400.)));
            let step = format!("lebar {width}, kiri {left}");
            let code = code_origin(vcx, &backend);
            assert!(vcx.debug_bounds("page-name").is_some());
            let toggle = vcx.debug_bounds("sidebar-toggle").unwrap();

            vcx.simulate_keystrokes("cmd-f");
            assert!(vcx.debug_bounds("page-name").is_none());
            let show = vcx.debug_bounds("find-show-replace").unwrap();
            if width == 1280. {
                assert_eq!(code_origin(vcx, &backend), code, "{step}");
                assert_eq!(show.top(), px(6.));
            }

            vcx.simulate_keystrokes("cmd-alt-f");
            assert!(vcx.debug_bounds("find-show-replace").is_none());
            let bounds = |id: &'static str| vcx.debug_bounds(id).unwrap();
            let [find, replace, all] = ["find-field", "replace-field", "replace-all"].map(bounds);
            let close = vcx.debug_bounds("find-close").unwrap();
            let row = 38. * replace_row as f32;
            assert_eq!(find.origin, point(px(left), px(6.)), "{step}");
            assert_eq!(find.size.height, px(32.));
            assert_eq!(replace.top(), px(6. + row), "{step}");
            assert_eq!(replace.left() == find.left(), replace_row == 1, "{step}");
            assert_eq!(close.top_right(), point(px(width - 12.), px(8.)), "{step}");
            assert!(all.right() < close.left(), "{step}");
            assert_eq!(vcx.debug_bounds("sidebar-toggle"), Some(toggle), "{step}");
            let shifted = code_origin(vcx, &backend) - code;
            assert_eq!(shifted, point(px(0.), px(row)), "{step}");
            vcx.simulate_keystrokes("escape");
            assert_eq!(code_origin(vcx, &backend), code, "{step}");
        }
    }

    /// AC T27: keterangan hasil untuk setiap keadaan. Sepanjang apa pun teksnya,
    /// kode tidak bergeser.
    #[gpui_kit::test]
    fn find_status_describes_the_results(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "satu Satu satu (\n");
        vcx.simulate_resize(size(px(640.), px(400.)));
        place(vcx, &backend, 0..0);
        vcx.simulate_keystrokes("cmd-f");
        let code = code_origin(vcx, &backend);
        let assert_status = |vcx: &mut VisualTestContext, status: &'static str| {
            assert_status(vcx, status);
            assert_eq!(code_origin(vcx, &backend), code, "{status:?}");
        };
        assert_status(vcx, "");
        vcx.simulate_input("satu");
        assert_status(vcx, "3 hasil");
        for (key, status) in [
            ("enter", "1 dari 3"),
            ("enter", "2 dari 3"),
            ("shift-enter", "1 dari 3"),
            ("shift-enter", "3 dari 3"),
            ("enter", "1 dari 3"),
        ] {
            vcx.simulate_keystrokes(key);
            assert_status(vcx, status);
        }
        press(vcx, "find-case", 1);
        assert_status(vcx, "1 dari 2");
        vcx.simulate_keystrokes("cmd-a");
        vcx.simulate_input("(");
        assert_status(vcx, "1 hasil");
        press(vcx, "find-regex", 1);
        assert_status(vcx, "Regex tidak valid");
        vcx.simulate_input("tiga)");
        assert_status(vcx, "Tidak ada hasil");
        vcx.simulate_keystrokes("cmd-a backspace");
        assert_status(vcx, "");
    }

    /// Seleksi di kode menutupi latar hasil, jadi hasil aktif hanya ada selama
    /// fokusnya bukan di kode. Pencarian dilanjutkan dari kursor, dan yang
    /// diganti adalah hasil yang terpilih di kode.
    #[gpui_kit::test]
    fn searching_continues_from_the_cursor(cx: &mut TestAppContext) {
        let (root, vcx, backend, _tmp) = editor_window(cx, "a.txt", &"x\n".repeat(5));
        place(vcx, &backend, 0..0);
        vcx.simulate_keystrokes("cmd-f x");
        assert_status(vcx, "5 hasil");
        vcx.simulate_keystrokes("enter");
        assert_status(vcx, "1 dari 5");
        let third_line = vcx.update(|_, cx| {
            let state = backend.state().read(cx);
            state.range_to_bounds(&(4..5)).unwrap().center()
        });
        // Klik keduanya memilih `x` di baris ketiga.
        let select = |vcx: &mut VisualTestContext| {
            for click_count in [1, 2] {
                click(vcx, third_line, click_count);
                assert!(typing_in_code(vcx));
                assert_status(vcx, "5 hasil");
            }
        };
        select(vcx);
        vcx.simulate_keystrokes("cmd-alt-f");
        assert_status(vcx, "3 dari 5");
        select(vcx);
        // Seleksinya tetap tergambar selama app lain yang aktif.
        vcx.deactivate_window();
        assert_status(vcx, "5 hasil");
        vcx.update(|window, _| window.activate_window());
        assert_status(vcx, "5 hasil");
        // Klik yang mengaktifkan window lagi langsung mengenai kolom cari.
        vcx.deactivate_window();
        press(vcx, "find-field", 1);
        vcx.update(|window, _| window.activate_window());
        assert_status(vcx, "3 dari 5");
        select(vcx);
        // Membuka lagi file yang sudah tampil tidak mengubah apa pun.
        open_in_order(&root, vcx, &["a.txt"]);
        assert!(typing_in_code(vcx));
        assert_status(vcx, "5 hasil");
        press(vcx, "replace-one", 1);
        assert_eq!(text_of(vcx, &backend), "x\nx\n\nx\nx\n");
        assert_status(vcx, "3 dari 4");
        press(vcx, "find-next", 1);
        assert_status(vcx, "4 dari 4");
        click(vcx, third_line, 1);
        assert_status(vcx, "4 hasil");
        press(vcx, "find-next", 1);
        assert_status(vcx, "3 dari 4");
    }

    /// AC T27: tombol di kolom cari. Klik cepat berturut-turut di panah dan
    /// "Ganti" dihitung semua, di tombol lain sekali.
    #[gpui_kit::test]
    fn find_buttons_react_to_the_mouse(cx: &mut TestAppContext) {
        let (_root, vcx, backend, _tmp) = editor_window(cx, "a.txt", "a a a a a a\n");
        place(vcx, &backend, 0..0);
        vcx.simulate_keystrokes("cmd-f a");
        assert_status(vcx, "6 hasil");
        for (button, status) in [("find-next", "3 dari 6"), ("find-previous", "6 dari 6")] {
            for click_count in 1..=3 {
                press(vcx, button, click_count);
            }
            assert_status(vcx, status);
        }
        press(vcx, "find-show-replace", 1);
        vcx.simulate_input("a");
        // Tepi kolom isian juga bagian dari kolomnya.
        for (field, status) in [
            ("find-field", "Tidak ada hasil"),
            ("replace-field", "6 dari 6"),
        ] {
            let edge = vcx.debug_bounds(field).unwrap().origin + point(px(3.), px(3.));
            click(vcx, edge, 1);
            vcx.simulate_input("a");
            assert_status(vcx, status);
            if field == "find-field" {
                vcx.simulate_keystrokes("backspace");
            }
        }
        assert_eq!(text_of(vcx, &backend), "a a a a a a\n");
        press(vcx, "find-next", 1);
        for click_count in [1, 2] {
            press(vcx, "replace-one", click_count);
        }
        assert_eq!(text_of(vcx, &backend), "aa aa a a a a\n");
        for click_count in [1, 2] {
            press(vcx, "replace-all", click_count);
        }
        assert_eq!(text_of(vcx, &backend), "aaaa aaaa aa aa aa aa\n");

        // Klik kedua tidak mengenai baris atas file yang kini ada di sana.
        let close = vcx.debug_bounds("find-close").unwrap().center();
        click(vcx, close, 1);
        drag(vcx, close, 6., 2);
        assert!(vcx.debug_bounds("page-name").is_some());
        assert!(typing_in_code(vcx));
    }

    /// Perintah editor di menu berlaku untuk file aktif, juga selama mengetik di
    /// kolom cari.
    #[gpui_kit::test]
    fn menu_commands_work_while_searching(cx: &mut TestAppContext) {
        let (root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "x\n");
        let soft_wrap = |vcx: &mut VisualTestContext| {
            root.read_with(vcx, |root, cx| root.editor_pane.read(cx).active_soft_wrap())
        };
        let before = soft_wrap(vcx).unwrap();
        vcx.simulate_keystrokes("cmd-f");
        vcx.dispatch_action(crate::ToggleSoftWrap);
        assert_eq!(soft_wrap(vcx), Some(!before));
    }

    /// AC T27: menggeser mouse di kolom isian memilih teksnya. Hanya area kosong
    /// di baris atas yang memindahkan window.
    #[gpui_kit::test]
    fn pressing_the_find_bar_does_not_move_the_window(cx: &mut TestAppContext) {
        let (_root, vcx, _backend, _tmp) = editor_window(cx, "a.txt", "x\n");
        vcx.simulate_keystrokes("cmd-alt-f");
        for id in [
            "find-field",
            "find-case",
            "find-previous",
            "find-next",
            "replace-field",
            "replace-one",
            "replace-all",
        ] {
            let position = vcx.debug_bounds(id).unwrap().center();
            for click_count in [1, 2] {
                drag(vcx, position, 6., click_count);
            }
        }
    }

    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    fn dragging_the_find_bar_moves_the_window(cx: &mut TestAppContext) {
        let (root, vcx, _tmp) = project_window(cx, &["a.txt"]);
        open_in_order(&root, vcx, &["a.txt"]);
        vcx.simulate_keystrokes("cmd-f");
        let close = vcx.debug_bounds("find-close").unwrap();
        drag(vcx, close.center() - point(px(60.), px(0.)), 6., 1);
    }
}
