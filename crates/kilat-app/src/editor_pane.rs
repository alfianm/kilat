//! Area editor: dokumen yang terbuka dan editor untuk dokumen aktif.

mod empty_page;
mod notices;
mod open_files;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};

use gpui_kit::component::{ActiveTheme as _, v_flex};
use gpui_kit::*;
use kilat_config::DraftStore;
use kilat_editor::{
    CodeEditorBackend, CursorPosition, Decoration, DecorationLayer, EditorBackend, EditorOptions,
    LoadedFile, SaveError, disk_mtime, load_file, save_file,
};
use kilat_syntax::Brackets;

use crate::{
    DuplicateLine, MoveLineDown, MoveLineUp, SelectNextOccurrence, ToggleLineComment,
    ToggleSoftWrap,
    find_bar::{FindBar, FindBarEvent},
    theme::{KilatTheme, hsla},
};
use kilat_syntax::LanguageId;
use open_files::Clicked;
pub use open_files::{ListTop, hold_rows};

/// Satu file yang terbuka.
pub struct Document {
    /// ID stabil selama dokumen terbuka (path bisa berubah karena rename).
    id: u64,
    pub path: PathBuf,
    pub language: LanguageId,
    pub backend: CodeEditorBackend,
    /// File > `max_highlight_bytes`: read-only tanpa highlighting.
    pub large: bool,
    /// Tab preview (klik tunggal di tree): italic, diganti preview berikutnya.
    pub preview: bool,
    /// Ada perubahan yang belum disimpan.
    pub dirty: bool,
    /// mtime file di disk saat dibuka/disimpan terakhir (deteksi konflik).
    pub disk_mtime: Option<SystemTime>,
    /// Naik setiap kali isi berubah; save hanya membersihkan `dirty` kalau
    /// tidak ada perubahan baru selama file ditulis.
    version: u64,
    /// Isi dipulihkan dari draft sesi sebelumnya.
    pub restored_draft: bool,
    /// File di disk berubah (atau dihapus) saat buffer dirty: tampilkan
    /// pemberitahuan Muat ulang / Pertahankan.
    pub disk_conflict: Option<DiskChange>,
    /// Sedang ditulis oleh Kilat; event watcher untuk file ini diabaikan.
    saving: bool,
    draft_task: Option<Task<()>>,
    /// Pasangan kurung terakhir yang dihitung (untuk warna dan kursor).
    brackets: Option<Arc<Brackets>>,
    bracket_task: Option<Task<()>>,
    /// Kurung yang sedang di-highlight karena kursor, untuk menghindari
    /// update dekorasi yang tidak perlu.
    matched_at: Option<usize>,
    /// Seleksi yang ditambahkan Cmd+D berturut-turut (backend tidak
    /// mengekspos daftar seleksi).
    occurrences: Vec<std::ops::Range<usize>>,
    soft_wrap: bool,
    _change: Subscription,
    _state: Subscription,
}

impl Document {
    pub fn backend_read_only(&self, cx: &App) -> bool {
        self.backend.is_read_only(cx)
    }

    pub fn title(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.path.display().to_string())
    }
}

/// Jeda setelah ketikan terakhir sebelum kurung dihitung ulang.
const BRACKET_DEBOUNCE: Duration = Duration::from_millis(120);
/// Jumlah tab tertutup yang diingat untuk Cmd+Shift+T.
const MAX_CLOSED: usize = 20;

pub enum EditorPaneEvent {
    /// Dokumen aktif berganti (atau ditutup semua).
    ActiveChanged(Option<PathBuf>),
    /// User membuka atau berpindah ke file ini; isinya bisa masih dimuat.
    FileRequested(PathBuf),
    /// File ini gagal dibuka; pesannya tampil di halaman file.
    LoadFailed(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskChange {
    Modified,
    Deleted,
}

/// Konfigurasi pane: isi `settings.toml` dan keadaan window-nya.
pub struct PaneConfig {
    pub options: EditorOptions,
    pub max_highlight_bytes: u64,
    /// `None` kalau folder config tidak tersedia (draft dinonaktifkan).
    pub drafts: Option<DraftStore>,
    pub draft_delay: Duration,
    /// Window-nya membuka folder, bukan hanya file.
    pub has_folder: bool,
}

pub struct EditorPane {
    documents: Vec<Document>,
    active: Option<usize>,
    /// Path tab yang ditutup, terbaru di akhir.
    closed: Vec<PathBuf>,
    /// Ada yang filenya masih di disk. Tidak diperiksa saat menggambar: disk
    /// jaringan yang putus bisa menahan setiap frame.
    can_reopen: bool,
    /// Posisi kursor yang diterapkan setelah file selesai dimuat (`open_at`).
    pending_cursor: Option<(PathBuf, CursorPosition)>,
    /// Jumlah file yang sedang dibaca di background.
    loading: usize,
    options: EditorOptions,
    max_highlight_bytes: u64,
    drafts: Option<DraftStore>,
    draft_delay: Duration,
    has_folder: bool,
    next_id: u64,
    /// Find in file; dibuat saat pertama kali Cmd+F.
    find_bar: Option<Entity<FindBar>>,
    find_visible: bool,
    _find_subscription: Option<Subscription>,
    /// Pesan error terakhir (file tidak bisa dibuka), tampil di bawah kode.
    error: Option<SharedString>,
    scroll_bench: Option<ScrollBench>,
    /// Posisi gulir daftar Terbuka di sidebar.
    open_scroll: UniformListScrollHandle,
    /// ID dokumen dan tinggi window saat baris aktif terakhir digulirkan ke
    /// dalam daftar Terbuka.
    revealed: Option<(u64, Pixels)>,
    clicked: Option<Clicked>,
}

impl EventEmitter<EditorPaneEvent> for EditorPane {}

/// Lanjutan setelah save berhasil.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SaveThen {
    Nothing,
    /// Tutup tab (dari prompt "Simpan" saat menutup tab dirty).
    Close,
    /// Simpan ulang tanpa cek konflik mtime (user memilih "Timpa").
    Overwrite,
}

/// Benchmark scroll otomatis (`KILAT_SCROLL_BENCH=1`): gulir dokumen aktif
/// sampai akhir, `KILAT_SCROLL_BENCH_STEP` baris (default 40 ≈ satu layar)
/// per frame. Durasi frame dicetak GPUI ke stderr
/// kalau `ZED_MEASUREMENTS=1`.
struct ScrollBench {
    line: usize,
    total: usize,
    step: usize,
    started: Instant,
    frames: usize,
}

impl EditorPane {
    pub fn new(config: PaneConfig) -> Self {
        Self {
            documents: Vec::new(),
            active: None,
            closed: Vec::new(),
            can_reopen: false,
            pending_cursor: None,
            loading: 0,
            options: config.options,
            max_highlight_bytes: config.max_highlight_bytes,
            drafts: config.drafts,
            draft_delay: config.draft_delay,
            has_folder: config.has_folder,
            next_id: 0,
            find_bar: None,
            find_visible: false,
            _find_subscription: None,
            error: None,
            scroll_bench: None,
            open_scroll: UniformListScrollHandle::new(),
            revealed: None,
            clicked: None,
        }
    }

    #[cfg(test)]
    pub fn find_bar(&self) -> Option<Entity<FindBar>> {
        self.find_bar.clone()
    }

    #[cfg(test)]
    pub fn find_visible(&self) -> bool {
        self.find_visible
    }

    #[cfg(test)]
    pub fn active_soft_wrap(&self) -> Option<bool> {
        self.active_document().map(|doc| doc.soft_wrap)
    }

    #[cfg(test)]
    pub fn tab_count(&self) -> usize {
        self.documents.len()
    }

    #[cfg(test)]
    pub fn documents(&self) -> &[Document] {
        &self.documents
    }

    /// Tidak ada tab dan tidak ada file yang sedang dimuat.
    pub fn is_empty(&self) -> bool {
        self.documents.is_empty() && !self.is_loading()
    }

    pub fn is_loading(&self) -> bool {
        self.loading > 0
    }

    pub fn active_document(&self) -> Option<&Document> {
        self.active.and_then(|ix| self.documents.get(ix))
    }

    /// Buka `path` (atau aktifkan kalau sudah terbuka). `permanent = false`
    /// membuka tab preview yang menggantikan preview sebelumnya. File dibaca
    /// di background; editor dibuat di UI thread setelah isi siap.
    pub fn open(
        &mut self,
        path: PathBuf,
        permanent: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.emit(EditorPaneEvent::FileRequested(path.clone()));
        if !permanent {
            self.clicked = Some(Clicked::File(path.clone()));
        }
        if let Some(ix) = self.index_of(&path) {
            if permanent {
                self.make_permanent(ix, cx);
            }
            // Barisnya ditampilkan lagi walaupun file ini sudah aktif.
            self.revealed = None;
            self.activate(ix, window, cx);
            return;
        }
        let requested = Instant::now();
        let max_bytes = self.max_highlight_bytes;
        let drafts = self.drafts.clone();
        let task_path = path.clone();
        let load = cx.background_executor().spawn(async move {
            let file = load_file(&task_path, max_bytes)?;
            // Query dikompilasi di sini (background), bukan saat parse pertama.
            if let Err(err) = kilat_syntax::prepare(file.language) {
                tracing::warn!("query {}: {err}", file.language.name());
            }
            let draft = drafts
                .and_then(|drafts| drafts.load(&task_path))
                .filter(|draft| *draft != file.text && !file.large);
            Ok::<_, kilat_editor::LoadError>((file, draft))
        });
        self.loading += 1;
        cx.spawn_in(window, async move |this, cx| {
            let result = load.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.loading = this.loading.saturating_sub(1);
                match result {
                    Ok((file, draft)) => {
                        this.insert_loaded(file, draft, permanent, requested, window, cx)
                    }
                    Err(err) => {
                        tracing::warn!("{err}");
                        this.error = Some(err.to_string().into());
                        cx.emit(EditorPaneEvent::LoadFailed(path));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    /// Buka `path` sebagai tab permanen dan taruh kursor di `position`
    /// (hasil find in project).
    pub fn open_at(
        &mut self,
        path: PathBuf,
        position: CursorPosition,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.clicked = Some(Clicked::File(path.clone()));
        if let Some(ix) = self.index_of(&path) {
            self.open(path, true, window, cx);
            self.documents[ix].backend.set_cursor(position, window, cx);
            return;
        }
        self.pending_cursor = Some((path.clone(), position));
        self.open(path, true, window, cx);
    }

    fn index_of(&self, path: &Path) -> Option<usize> {
        self.documents.iter().position(|doc| doc.path == path)
    }

    fn insert_loaded(
        &mut self,
        file: LoadedFile,
        draft: Option<String>,
        permanent: bool,
        requested: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Bisa sudah dibuka oleh permintaan lain selama file dibaca.
        if let Some(ix) = self.index_of(&file.path) {
            if permanent {
                self.documents[ix].preview = false;
            }
            self.activate(ix, window, cx);
            return;
        }
        let bench_lines = std::env::var_os("KILAT_SCROLL_BENCH")
            .is_some()
            .then(|| file.text.lines().count());
        let backend = CodeEditorBackend::new(&self.options, window, cx);
        let restored_draft = draft.is_some();
        backend.set_text(
            draft.as_deref().unwrap_or(&file.text),
            file.language,
            window,
            cx,
        );
        backend.set_read_only(file.large, cx);
        if restored_draft {
            tracing::info!(path = %file.path.display(), "draft dipulihkan");
        }
        let pane = cx.weak_entity();
        self.next_id += 1;
        let id = self.next_id;
        let change = backend.on_change(
            Box::new(move |cx| {
                let _ = pane.update(cx, |pane, cx| pane.mark_changed(id, cx));
            }),
            cx,
        );
        let pane = cx.weak_entity();
        let state = backend.on_state_change(
            Box::new(move |cx| {
                let _ = pane.update(cx, |pane, cx| pane.update_bracket_match(id, cx));
            }),
            cx,
        );
        tracing::info!(
            path = %file.path.display(),
            language = file.language.name(),
            bytes = file.text.len(),
            large = file.large,
            open_ms = requested.elapsed().as_millis(),
            "file dibuka"
        );
        let document = Document {
            id,
            path: file.path,
            language: file.language,
            backend,
            large: file.large,
            preview: !permanent && !restored_draft,
            dirty: restored_draft,
            disk_mtime: file.disk_mtime,
            version: 0,
            restored_draft,
            disk_conflict: None,
            saving: false,
            draft_task: None,
            brackets: None,
            bracket_task: None,
            matched_at: None,
            occurrences: Vec::new(),
            soft_wrap: self.options.soft_wrap,
            _change: change,
            _state: state,
        };
        self.error = None;
        let ix = self.insert_document(document);
        self.schedule_brackets(id, Duration::ZERO, cx);
        self.activate(ix, window, cx);
        if let Some((path, position)) = self.pending_cursor.take() {
            if path == self.documents[ix].path {
                self.documents[ix].backend.set_cursor(position, window, cx);
            } else {
                self.pending_cursor = Some((path, position));
            }
        }

        if let Some(total) = bench_lines
            && self.scroll_bench.is_none()
        {
            self.start_scroll_bench(total, window, cx);
        }
    }

    /// Preview baru menggantikan tab preview yang bersih; dokumen lain
    /// disisipkan setelah tab aktif.
    fn insert_document(&mut self, document: Document) -> usize {
        if document.preview
            && let Some(ix) = self
                .documents
                .iter()
                .position(|doc| doc.preview && !doc.dirty)
        {
            self.documents[ix] = document;
            return ix;
        }
        let ix = self
            .active
            .map_or(self.documents.len(), |active| active + 1);
        let ix = ix.min(self.documents.len());
        self.documents.insert(ix, document);
        ix
    }

    /// Jadikan tab permanen (klik ganda di daftar Terbuka atau tree).
    pub fn make_permanent(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(doc) = self.documents.get_mut(ix) {
            doc.preview = false;
            cx.notify();
        }
    }

    /// Tutup tab aktif (Cmd+W).
    pub fn close_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ix) = self.active {
            self.close(ix, window, cx);
        }
    }

    /// Tutup tab `ix`. Tab dirty meminta konfirmasi (Simpan / Jangan Simpan /
    /// Batal). Path diingat untuk dibuka kembali.
    pub fn close(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.documents.get(ix) else {
            return;
        };
        if !doc.dirty {
            self.close_now(ix, window, cx);
            return;
        }
        let path = doc.path.clone();
        let answer = window.prompt(
            PromptLevel::Warning,
            &format!("Simpan perubahan di {}?", doc.title()),
            Some("Perubahan akan hilang kalau tidak disimpan."),
            &["Simpan", "Jangan Simpan", "Batal"],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let Ok(choice) = answer.await else {
                return;
            };
            let _ = this.update_in(cx, |this, window, cx| {
                let Some(ix) = this.index_of(&path) else {
                    return;
                };
                match choice {
                    0 => this.save(ix, SaveThen::Close, window, cx),
                    1 => {
                        this.discard_draft(&path, cx);
                        this.close_now(ix, window, cx);
                    }
                    _ => {}
                }
            });
        })
        .detach();
    }

    fn close_now(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if ix >= self.documents.len() {
            return;
        }
        let doc = self.documents.remove(ix);
        self.closed.retain(|path| path != &doc.path);
        self.closed.push(doc.path);
        if self.closed.len() > MAX_CLOSED {
            self.closed.remove(0);
        }

        if self.documents.is_empty() {
            self.active = None;
            cx.emit(EditorPaneEvent::ActiveChanged(None));
            self.check_closed(cx);
            return;
        }
        let next = match self.active {
            Some(active) if active > ix => active - 1,
            Some(active) if active == ix => ix.min(self.documents.len() - 1),
            Some(active) => active,
            None => 0,
        };
        self.activate(next, window, cx);
    }

    /// Buka kembali tab yang terakhir ditutup (Cmd+Shift+T), sebagai tab
    /// permanen. Path yang sudah tidak ada dilewati.
    pub fn reopen_closed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        while let Some(path) = self.closed.pop() {
            if self.index_of(&path).is_none() && path.is_file() {
                self.open(path, true, window, cx);
                break;
            }
        }
        self.check_closed(cx);
    }

    fn check_closed(&mut self, cx: &mut Context<Self>) {
        self.can_reopen = self.closed.iter().any(|path| path.is_file());
        cx.notify();
    }

    /// Pindah ke tab berikut (`delta = 1`) atau sebelumnya (`-1`), memutar.
    pub fn activate_relative(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let len = self.documents.len();
        let Some(active) = self.active.filter(|_| len > 0) else {
            return;
        };
        let next = (active as isize + delta).rem_euclid(len as isize) as usize;
        let path = self.documents[next].path.clone();
        cx.emit(EditorPaneEvent::FileRequested(path));
        self.activate(next, window, cx);
    }

    fn index_of_id(&self, id: u64) -> Option<usize> {
        self.documents.iter().position(|doc| doc.id == id)
    }

    /// Dipanggil saat user mengubah isi dokumen `id`.
    fn mark_changed(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(ix) = self.index_of_id(id) else {
            return;
        };
        let delay = self.draft_delay;
        let has_drafts = self.drafts.is_some();
        let doc = &mut self.documents[ix];
        doc.version += 1;
        doc.preview = false;
        let became_dirty = !doc.dirty;
        doc.dirty = true;
        if has_drafts {
            doc.draft_task = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(delay).await;
                let _ = this.update(cx, |this, cx| this.write_draft(id, cx));
            }));
        }
        self.schedule_brackets(id, BRACKET_DEBOUNCE, cx);
        if self.find_visible
            && self.active == Some(ix)
            && let Some(find_bar) = &self.find_bar
        {
            find_bar.update(cx, |bar, cx| bar.refresh(cx));
        }
        if became_dirty {
            cx.notify();
        }
    }

    /// Hitung ulang pasangan kurung dokumen `id` di background setelah
    /// `delay` (debounce saat mengetik).
    fn schedule_brackets(&mut self, id: u64, delay: Duration, cx: &mut Context<Self>) {
        let Some(ix) = self.index_of_id(id) else {
            return;
        };
        let doc = &mut self.documents[ix];
        if doc.large || !doc.language.language().has_grammar() {
            return;
        }
        let language = doc.language;
        let backend = doc.backend.clone();
        doc.bracket_task = Some(cx.spawn(async move |this, cx| {
            if !delay.is_zero() {
                cx.background_executor().timer(delay).await;
            }
            let Ok((text, version)) = this.update(cx, |this, cx| {
                let version = this
                    .index_of_id(id)
                    .map(|ix| this.documents[ix].version)
                    .unwrap_or_default();
                (backend.text(cx), version)
            }) else {
                return;
            };
            let result = cx
                .background_executor()
                .spawn(async move { kilat_syntax::brackets(language, &text) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let Some(ix) = this.index_of_id(id) else {
                    return;
                };
                if this.documents[ix].version != version {
                    return;
                }
                match result {
                    Ok(brackets) => {
                        this.documents[ix].brackets = Some(Arc::new(brackets));
                        this.documents[ix].matched_at = None;
                        this.apply_bracket_colors(ix, cx);
                        this.update_bracket_match(id, cx);
                    }
                    Err(err) => tracing::debug!("bracket: {err}"),
                }
            });
        }));
    }

    /// Warnai semua kurung dokumen `ix` sesuai tema aktif.
    fn apply_bracket_colors(&self, ix: usize, cx: &mut App) {
        let doc = &self.documents[ix];
        let Some(brackets) = doc.brackets.clone() else {
            return;
        };
        let theme = cx.try_global::<KilatTheme>().map(|theme| theme.0.clone());
        let Some(theme) = theme else {
            return;
        };
        let decorations = bracket_decorations(&brackets, &theme);
        doc.backend
            .set_decorations(DecorationLayer::Brackets, &decorations, cx);
    }

    /// Background tipis pada pasangan kurung di posisi kursor.
    fn update_bracket_match(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(ix) = self.index_of_id(id) else {
            return;
        };
        let cursor = self.documents[ix].backend.cursor_offset(cx);
        let doc = &self.documents[ix];
        let pair = doc
            .brackets
            .as_ref()
            .and_then(|brackets| brackets.pair_at(cursor))
            .map(|pair| (pair.open.clone(), pair.close.clone()));
        let key = pair.as_ref().map(|(open, _)| open.start);
        if key == doc.matched_at {
            return;
        }
        let theme = cx.try_global::<KilatTheme>().map(|theme| theme.0.clone());
        let decorations: Vec<Decoration> = match (pair, theme) {
            (Some((open, close)), Some(theme)) => {
                let background = Some(hsla(theme.colors.selection));
                [open, close]
                    .into_iter()
                    .map(|range| Decoration {
                        range,
                        color: None,
                        background,
                        underline: None,
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        let backend = doc.backend.clone();
        self.documents[ix].matched_at = key;
        backend.set_decorations(DecorationLayer::BracketMatch, &decorations, cx);
    }

    /// File di disk berubah (dari watcher). Buffer bersih dimuat ulang;
    /// buffer dirty mendapat pemberitahuan.
    pub fn on_disk_change(
        &mut self,
        paths: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for ix in 0..self.documents.len() {
            let doc = &self.documents[ix];
            if doc.saving || !paths.contains(&doc.path) {
                continue;
            }
            let current = disk_mtime(&doc.path);
            if current.is_some() && current == doc.disk_mtime {
                continue;
            }
            let change = if current.is_none() {
                DiskChange::Deleted
            } else {
                DiskChange::Modified
            };
            if doc.dirty || change == DiskChange::Deleted {
                tracing::info!(path = %doc.path.display(), ?change, "file berubah di disk, buffer dirty");
                self.documents[ix].disk_conflict = Some(change);
                cx.notify();
            } else {
                let id = doc.id;
                self.reload_from_disk(id, window, cx);
            }
        }
        if self.documents.is_empty() {
            self.check_closed(cx);
        }
    }

    /// Jawaban pemberitahuan perubahan di disk: `reload = true` membuang perubahan lokal.
    pub fn resolve_disk_conflict(
        &mut self,
        reload: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ix) = self.active else {
            return;
        };
        let Some(change) = self.documents[ix].disk_conflict.take() else {
            return;
        };
        if reload && change == DiskChange::Modified {
            let id = self.documents[ix].id;
            let path = self.documents[ix].path.clone();
            self.discard_draft(&path, cx);
            self.reload_from_disk(id, window, cx);
        }
        cx.notify();
    }

    /// Baca ulang isi dokumen `id` dari disk (background), pertahankan posisi
    /// kursor sebisanya.
    fn reload_from_disk(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ix) = self.index_of_id(id) else {
            return;
        };
        let path = self.documents[ix].path.clone();
        let max_bytes = self.max_highlight_bytes;
        let started = Instant::now();
        let load = cx
            .background_executor()
            .spawn(async move { load_file(&path, max_bytes) });
        cx.spawn_in(window, async move |this, cx| {
            let result = load.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let Some(ix) = this.index_of_id(id) else {
                    return;
                };
                match result {
                    Ok(file) => {
                        let doc = &mut this.documents[ix];
                        let cursor = doc.backend.cursor(cx);
                        doc.backend.set_text(&file.text, doc.language, window, cx);
                        doc.backend.set_cursor(
                            CursorPosition {
                                line: cursor.line,
                                column: cursor.column,
                            },
                            window,
                            cx,
                        );
                        doc.disk_mtime = file.disk_mtime;
                        doc.dirty = false;
                        doc.restored_draft = false;
                        doc.disk_conflict = None;
                        doc.version += 1;
                        doc.draft_task = None;
                        tracing::info!(
                            path = %file.path.display(),
                            reload_ms = started.elapsed().as_millis(),
                            "dimuat ulang dari disk"
                        );
                        this.schedule_brackets(id, Duration::ZERO, cx);
                        if this.active == Some(ix) && this.find_visible {
                            this.sync_find_bar(window, cx);
                        }
                        cx.notify();
                    }
                    Err(err) => tracing::warn!("gagal memuat ulang: {err}"),
                }
            });
        })
        .detach();
    }

    /// Cmd+D: seleksi kosong → pilih kata di kursor; selain itu tambah
    /// kursor di kemunculan berikut teks terpilih.
    fn select_next_occurrence(
        &mut self,
        _: &SelectNextOccurrence,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ix) = self.active else {
            return;
        };
        let backend = self.documents[ix].backend.clone();
        let text = backend.text(cx);
        let selection = backend.selection(cx);
        if selection.is_empty() {
            if let Some(word) = kilat_editor::ops::word_at(&text, selection.start) {
                backend.select_range(word.clone(), window, cx);
                self.documents[ix].occurrences = vec![word];
            }
            return;
        }
        let doc = &mut self.documents[ix];
        if !doc.occurrences.contains(&selection) {
            doc.occurrences = vec![selection.clone()];
        }
        let needle = &text[selection.clone()];
        if let Some(next) =
            kilat_editor::ops::next_occurrence(&text, needle, selection.end, &doc.occurrences)
        {
            doc.occurrences.push(next.clone());
            backend.add_selection(next, cx);
        }
    }

    fn apply_line_op(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        op: impl FnOnce(
            &str,
            std::ops::Range<usize>,
            &kilat_syntax::Language,
        ) -> Option<kilat_editor::ops::TextEdit>,
    ) {
        let Some(doc) = self.active_document() else {
            return;
        };
        if doc.large {
            return;
        }
        let backend = doc.backend.clone();
        let text = backend.text(cx);
        let selection = backend.selection(cx);
        if let Some(edit) = op(&text, selection, doc.language.language()) {
            backend.apply_edit(&edit, window, cx);
        }
    }

    fn toggle_line_comment(
        &mut self,
        _: &ToggleLineComment,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_line_op(window, cx, |text, selection, language| {
            kilat_editor::ops::toggle_line_comment(
                text,
                selection,
                language.line_comment,
                language.block_comment,
            )
        });
    }

    fn duplicate_line(&mut self, _: &DuplicateLine, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_line_op(window, cx, |text, selection, _| {
            Some(kilat_editor::ops::duplicate_lines(text, selection))
        });
    }

    fn move_line_up(&mut self, _: &MoveLineUp, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_line_op(window, cx, |text, selection, _| {
            kilat_editor::ops::move_lines(text, selection, true)
        });
    }

    fn move_line_down(&mut self, _: &MoveLineDown, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_line_op(window, cx, |text, selection, _| {
            kilat_editor::ops::move_lines(text, selection, false)
        });
    }

    fn toggle_soft_wrap(
        &mut self,
        _: &ToggleSoftWrap,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ix) = self.active else {
            return;
        };
        let doc = &mut self.documents[ix];
        doc.soft_wrap = !doc.soft_wrap;
        doc.backend.set_soft_wrap(doc.soft_wrap, window, cx);
    }

    /// Tema berganti: warnai ulang kurung semua dokumen dan hasil pencarian.
    pub fn refresh_theme(&mut self, cx: &mut Context<Self>) {
        for ix in 0..self.documents.len() {
            self.documents[ix].matched_at = None;
            self.apply_bracket_colors(ix, cx);
            let id = self.documents[ix].id;
            self.update_bracket_match(id, cx);
        }
        if let Some(find_bar) = &self.find_bar {
            find_bar.update(cx, |bar, cx| bar.repaint(cx));
        }
        cx.notify();
    }

    /// Tulis draft dokumen `id` di background.
    fn write_draft(&mut self, id: u64, cx: &mut Context<Self>) {
        let (Some(drafts), Some(ix)) = (self.drafts.clone(), self.index_of_id(id)) else {
            return;
        };
        if !self.documents[ix].dirty {
            return;
        }
        let text = self.documents[ix].backend.text(cx);
        let path = self.documents[ix].path.clone();
        cx.background_executor()
            .spawn(async move {
                match drafts.save(&path, &text) {
                    Ok(()) => tracing::debug!(path = %path.display(), "draft ditulis"),
                    Err(err) => {
                        tracing::warn!(path = %path.display(), "gagal menulis draft: {err}")
                    }
                }
            })
            .detach();
    }

    fn discard_draft(&self, path: &Path, cx: &mut Context<Self>) {
        let Some(drafts) = self.drafts.clone() else {
            return;
        };
        let path = path.to_path_buf();
        cx.background_executor()
            .spawn(async move {
                if let Err(err) = drafts.remove(&path) {
                    tracing::warn!(path = %path.display(), "gagal menghapus draft: {err}");
                }
            })
            .detach();
    }

    /// File/folder `from` diganti nama menjadi `to`: path tab yang terbuka
    /// (termasuk yang ada di dalam folder) ikut diperbarui.
    pub fn rename_path(&mut self, from: &Path, to: &Path, cx: &mut Context<Self>) {
        for ix in 0..self.documents.len() {
            let Ok(rest) = self.documents[ix].path.strip_prefix(from) else {
                continue;
            };
            let new_path = if rest.as_os_str().is_empty() {
                to.to_path_buf()
            } else {
                to.join(rest)
            };
            let old_path = std::mem::replace(&mut self.documents[ix].path, new_path);
            if self.documents[ix].dirty {
                self.discard_draft(&old_path, cx);
                let id = self.documents[ix].id;
                self.write_draft(id, cx);
            }
        }
        if let Some(doc) = self.active_document() {
            cx.emit(EditorPaneEvent::ActiveChanged(Some(doc.path.clone())));
        }
        cx.notify();
    }

    /// `path` dipindah ke Trash: tutup tab di dalamnya tanpa konfirmasi.
    pub fn close_under(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        while let Some(ix) = self
            .documents
            .iter()
            .position(|doc| doc.path.starts_with(path))
        {
            let doc_path = self.documents[ix].path.clone();
            self.discard_draft(&doc_path, cx);
            self.close_now(ix, window, cx);
        }
        // Baris di atas file aktif bisa hilang banyak sekaligus.
        self.revealed = None;
    }

    /// Tulis draft semua dokumen dirty secara sinkron (dipanggil saat quit),
    /// supaya perubahan dipulihkan saat file dibuka lagi.
    pub fn flush_drafts(&self, cx: &App) {
        let Some(drafts) = &self.drafts else {
            return;
        };
        for doc in self.documents.iter().filter(|doc| doc.dirty) {
            if let Err(err) = drafts.save(&doc.path, &doc.backend.text(cx)) {
                tracing::warn!(path = %doc.path.display(), "gagal menulis draft: {err}");
            }
        }
    }

    /// Simpan tab aktif (Cmd+S).
    pub fn save_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ix) = self.active {
            self.save(ix, SaveThen::Nothing, window, cx);
        }
    }

    /// Simpan semua tab dirty (Cmd+Alt+S).
    pub fn save_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for ix in 0..self.documents.len() {
            if self.documents[ix].dirty {
                self.save(ix, SaveThen::Nothing, window, cx);
            }
        }
    }

    fn save(&mut self, ix: usize, then: SaveThen, window: &mut Window, cx: &mut Context<Self>) {
        let force = then == SaveThen::Overwrite;
        let Some(doc) = self.documents.get(ix) else {
            return;
        };
        if doc.large || doc.backend_read_only(cx) {
            return;
        }
        let path = doc.path.clone();
        let text = doc.backend.text(cx);
        let version = doc.version;
        let expected = if force { None } else { doc.disk_mtime };
        self.documents[ix].saving = true;
        let task_path = path.clone();
        let write = cx
            .background_executor()
            .spawn(async move { save_file(&task_path, &text, expected) });
        cx.spawn_in(window, async move |this, cx| {
            let result = write.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.finish_save(&path, version, result, then, window, cx)
            });
        })
        .detach();
    }

    fn finish_save(
        &mut self,
        path: &Path,
        version: u64,
        result: Result<Option<SystemTime>, SaveError>,
        then: SaveThen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ix) = self.index_of(path) else {
            return;
        };
        self.documents[ix].saving = false;
        match result {
            Ok(mtime) => {
                let doc = &mut self.documents[ix];
                doc.disk_mtime = mtime;
                doc.restored_draft = false;
                doc.disk_conflict = None;
                if doc.version == version {
                    doc.dirty = false;
                    doc.draft_task = None;
                    self.discard_draft(path, cx);
                }
                self.error = None;
                tracing::info!(path = %path.display(), "disimpan");
                if then == SaveThen::Close {
                    self.close_now(ix, window, cx);
                }
                cx.notify();
            }
            Err(SaveError::Conflict { .. }) => {
                let answer = window.prompt(
                    PromptLevel::Warning,
                    &format!(
                        "{} berubah di disk sejak dibuka.",
                        self.documents[ix].title()
                    ),
                    Some("Timpa file di disk dengan isi editor?"),
                    &["Timpa", "Batal"],
                    cx,
                );
                let path = path.to_path_buf();
                cx.spawn_in(window, async move |this, cx| {
                    if answer.await == Ok(0) {
                        let _ = this.update_in(cx, |this, window, cx| {
                            if let Some(ix) = this.index_of(&path) {
                                this.save(ix, SaveThen::Overwrite, window, cx);
                            }
                        });
                    }
                })
                .detach();
            }
            Err(err) => {
                tracing::error!("{err}");
                self.error = Some(err.to_string().into());
                cx.notify();
            }
        }
    }

    /// Pindahkan kursor tab aktif (Ke baris).
    pub fn go_to(&mut self, position: CursorPosition, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(doc) = self.active_document() {
            doc.backend.set_cursor(position, window, cx);
        }
    }

    /// Fokus ke editor tab aktif.
    pub fn focus_active(&self, window: &mut Window, cx: &mut App) {
        if let Some(doc) = self.active_document() {
            doc.backend.focus(window, cx);
        }
    }

    /// Buka find bar untuk tab aktif (Cmd+F, atau Cmd+Alt+F dengan kolom ganti).
    pub fn open_find(&mut self, replace: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(backend) = self.active_document().map(|doc| doc.backend.clone()) else {
            return;
        };
        let find_bar = match &self.find_bar {
            Some(find_bar) => find_bar.clone(),
            None => {
                let find_bar = cx.new(|cx| FindBar::new(window, cx));
                self._find_subscription =
                    Some(cx.subscribe_in(&find_bar, window, Self::on_find_bar_event));
                self.find_bar = Some(find_bar.clone());
                find_bar
            }
        };
        self.find_visible = true;
        find_bar.update(cx, |bar, cx| bar.show(backend, replace, window, cx));
        cx.notify();
    }

    fn on_find_bar_event(
        &mut self,
        _: &Entity<FindBar>,
        event: &FindBarEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            FindBarEvent::Closed => {
                self.find_visible = false;
                if let Some(doc) = self.active_document() {
                    doc.backend.focus(window, cx);
                }
                cx.notify();
            }
        }
    }

    /// Kolom cari untuk baris atas, kalau sedang dibuka.
    pub fn render_find(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        self.active_document()?;
        let find_bar = self.find_bar.clone().filter(|_| self.find_visible)?;
        let bar = find_bar.update(cx, |bar, cx| bar.render_bar(window, cx));
        // Perintah di menu tetap berlaku untuk file aktif.
        Some(Self::with_actions(bar, cx))
    }

    fn with_actions<E: InteractiveElement>(element: E, cx: &mut Context<Self>) -> E {
        element
            .on_action(cx.listener(Self::select_next_occurrence))
            .on_action(cx.listener(Self::toggle_line_comment))
            .on_action(cx.listener(Self::duplicate_line))
            .on_action(cx.listener(Self::move_line_up))
            .on_action(cx.listener(Self::move_line_down))
            .on_action(cx.listener(Self::toggle_soft_wrap))
    }

    /// Find bar mengikuti tab aktif dan isi dokumen.
    fn sync_find_bar(&self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(find_bar), true) = (&self.find_bar, self.find_visible) else {
            return;
        };
        let backend = self.active_document().map(|doc| doc.backend.clone());
        find_bar.update(cx, |bar, cx| {
            match backend {
                Some(backend) => bar.set_target(backend, window, cx),
                None => bar.clear_target(cx),
            }
            bar.refresh(cx);
        });
    }

    fn activate(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if ix >= self.documents.len() {
            return;
        }
        self.active = Some(ix);
        self.sync_find_bar(window, cx);
        if !self.find_visible {
            self.documents[ix].backend.focus(window, cx);
        }
        cx.emit(EditorPaneEvent::ActiveChanged(Some(
            self.documents[ix].path.clone(),
        )));
        cx.notify();
    }

    fn start_scroll_bench(&mut self, total: usize, window: &mut Window, cx: &mut Context<Self>) {
        tracing::info!(lines = total, "scroll bench mulai");
        self.scroll_bench = Some(ScrollBench {
            line: 0,
            total,
            step: std::env::var("KILAT_SCROLL_BENCH_STEP")
                .ok()
                .and_then(|value| value.parse().ok())
                .filter(|step| *step > 0)
                .unwrap_or(40),
            started: Instant::now(),
            frames: 0,
        });
        cx.on_next_frame(window, Self::scroll_bench_tick);
    }

    fn scroll_bench_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(bench) = self.scroll_bench.as_mut() else {
            return;
        };
        let Some(doc) = self.active.and_then(|ix| self.documents.get(ix)) else {
            return;
        };
        bench.line += bench.step;
        bench.frames += 1;
        doc.backend.scroll_to_line(bench.line, cx);
        if bench.line < bench.total {
            cx.on_next_frame(window, Self::scroll_bench_tick);
        } else {
            tracing::info!(
                frames = bench.frames,
                elapsed_ms = bench.started.elapsed().as_millis(),
                "scroll bench selesai"
            );
            if std::env::var_os("KILAT_SCROLL_BENCH_QUIT").is_some() {
                cx.quit();
            }
        }
    }
}

impl Render for EditorPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notices = self.render_notices(window, cx);
        let pane = Self::with_actions(v_flex().id("editor-pane"), cx);
        let theme = cx.theme();
        let font_family = theme.mono_font_family.clone();
        let font_size = theme.mono_font_size;
        let doc = self.active.and_then(|ix| self.documents.get(ix));

        pane.size_full()
            .bg(theme.background)
            .child(match doc {
                Some(doc) => div()
                    .debug_selector(|| "code".into())
                    .flex_1()
                    .min_h_0()
                    .child(doc.backend.element(font_family, font_size, cx))
                    .into_any_element(),
                None => self.render_empty(window, cx).into_any_element(),
            })
            .children(notices)
    }
}

/// Dekorasi warna kurung: `bracket_color(depth)` per pasangan; kurung tanpa
/// pasangan memakai warna error + underline.
pub fn bracket_decorations(brackets: &Brackets, theme: &kilat_theme::Theme) -> Vec<Decoration> {
    let mut decorations = Vec::with_capacity(brackets.pairs.len() * 2 + brackets.unmatched.len());
    for pair in &brackets.pairs {
        let color = Some(hsla(theme.bracket_color(pair.depth)));
        for range in [&pair.open, &pair.close] {
            decorations.push(Decoration {
                range: range.clone(),
                color,
                background: None,
                underline: None,
            });
        }
    }
    let error = hsla(theme.unmatched_bracket);
    for range in &brackets.unmatched {
        decorations.push(Decoration {
            range: range.clone(),
            color: Some(error),
            background: None,
            underline: Some(error),
        });
    }
    decorations
}

/// Path dokumen untuk ditampilkan (relatif ke `root` kalau bisa).
pub fn display_path<'a>(path: &'a Path, root: Option<&Path>) -> &'a Path {
    root.and_then(|root| path.strip_prefix(root).ok())
        .unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use gpui_kit::TestAppContext;
    use kilat_editor::{EditorBackend as _, EditorOptions};
    use kilat_syntax::LanguageId;

    use super::{EditorPane, PaneConfig};

    fn test_config(drafts: Option<kilat_config::DraftStore>) -> PaneConfig {
        PaneConfig {
            options: EditorOptions::default(),
            max_highlight_bytes: 5_000_000,
            drafts,
            draft_delay: std::time::Duration::from_secs(5),
            has_folder: true,
        }
    }

    #[gpui_kit::test]
    fn opens_file_with_detected_language(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let rs = tmp.path().join("lib.rs");
        let bad = tmp.path().join("latin1.txt");
        fs::write(&rs, "pub fn x() -> u8 { 1 }\n").unwrap();
        fs::write(&bad, [0x63, 0xE9]).unwrap();

        let (pane, cx) = cx.add_window_view(|_, _| EditorPane::new(test_config(None)));
        pane.update_in(cx, |pane, window, cx| {
            pane.open(rs.clone(), true, window, cx)
        });
        cx.run_until_parked();
        pane.read_with(cx, |pane, cx| {
            let doc = pane.active_document().expect("dokumen aktif");
            assert_eq!(doc.path, rs);
            assert_eq!(doc.language, LanguageId::Rust);
            assert_eq!(doc.backend.text(cx), "pub fn x() -> u8 { 1 }\n");
            assert!(!doc.backend_read_only(cx), "T7: file biasa bisa diedit");
            assert!(pane.error.is_none());
        });

        // Membuka file yang sama tidak menduplikasi dokumen.
        pane.update_in(cx, |pane, window, cx| {
            pane.open(rs.clone(), true, window, cx)
        });
        cx.run_until_parked();
        pane.read_with(cx, |pane, _| assert_eq!(pane.documents.len(), 1));

        pane.update_in(cx, |pane, window, cx| {
            pane.open(bad.clone(), true, window, cx)
        });
        cx.run_until_parked();
        pane.read_with(cx, |pane, _| {
            assert_eq!(pane.documents.len(), 1);
            let error = pane.error.as_ref().expect("pesan error");
            assert!(error.contains("UTF-8"), "{error}");
        });
    }

    fn tabs(pane: &EditorPane) -> Vec<(String, bool)> {
        pane.documents
            .iter()
            .map(|doc| (doc.title(), doc.preview))
            .collect()
    }

    #[gpui_kit::test]
    fn preview_tabs_replace_each_other_and_close_reopen(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let [a, b, c] = ["a.rs", "b.rs", "c.rs"].map(|name| {
            let path = tmp.path().join(name);
            fs::write(&path, "fn x() {}\n").unwrap();
            path
        });

        let (pane, cx) = cx.add_window_view(|_, _| EditorPane::new(test_config(None)));
        let open = |cx: &mut gpui_kit::VisualTestContext, path: &std::path::Path, permanent| {
            let path = path.to_path_buf();
            pane.update_in(cx, |pane, window, cx| {
                pane.open(path, permanent, window, cx)
            });
            cx.run_until_parked();
        };

        // Klik tunggal: preview menggantikan preview.
        open(cx, &a, false);
        open(cx, &b, false);
        pane.read_with(cx, |pane, _| {
            assert_eq!(tabs(pane), vec![("b.rs".into(), true)]);
        });
        // Klik ganda pada file yang sama: jadi permanen.
        open(cx, &b, true);
        open(cx, &c, false);
        pane.read_with(cx, |pane, _| {
            assert_eq!(
                tabs(pane),
                vec![("b.rs".into(), false), ("c.rs".into(), true)]
            );
            assert_eq!(pane.active, Some(1));
        });
        // Klik ganda di daftar Terbuka: permanen.
        pane.update(cx, |pane, cx| pane.make_permanent(1, cx));
        open(cx, &a, false);
        pane.read_with(cx, |pane, _| {
            assert_eq!(
                tabs(pane),
                vec![
                    ("b.rs".into(), false),
                    ("c.rs".into(), false),
                    ("a.rs".into(), true)
                ]
            );
        });

        // Tutup tab aktif lalu buka kembali.
        pane.update_in(cx, |pane, window, cx| pane.close_active(window, cx));
        pane.update_in(cx, |pane, window, cx| pane.close(0, window, cx));
        pane.read_with(cx, |pane, _| {
            assert_eq!(tabs(pane), vec![("c.rs".into(), false)]);
            assert_eq!(pane.active, Some(0));
        });
        pane.update_in(cx, |pane, window, cx| pane.reopen_closed(window, cx));
        cx.run_until_parked();
        pane.read_with(cx, |pane, _| {
            assert_eq!(
                tabs(pane),
                vec![("c.rs".into(), false), ("b.rs".into(), false)]
            );
        });
        pane.update_in(cx, |pane, window, cx| pane.reopen_closed(window, cx));
        cx.run_until_parked();
        pane.read_with(cx, |pane, _| {
            assert_eq!(pane.documents.len(), 3);
            assert!(pane.documents.iter().all(|doc| !doc.preview));
        });

        // Navigasi memutar.
        pane.update_in(cx, |pane, window, cx| pane.activate_relative(1, window, cx));
        let first = pane.read_with(cx, |pane, _| pane.active);
        pane.update_in(cx, |pane, window, cx| {
            pane.activate_relative(-1, window, cx)
        });
        pane.update_in(cx, |pane, window, cx| {
            pane.activate_relative(-1, window, cx)
        });
        pane.update_in(cx, |pane, window, cx| pane.activate_relative(1, window, cx));
        let second = pane.read_with(cx, |pane, _| pane.active);
        assert_eq!(first.map(|_| ()), second.map(|_| ()));
    }

    /// AC T7: `kill -9` saat ada perubahan → draft dipulihkan saat file
    /// dibuka lagi. "Crash" = window dibuang tanpa save dan tanpa flush.
    #[gpui_kit::test]
    fn draft_survives_crash_and_is_restored(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("notes.rs");
        fs::write(&file, "fn asli() {}\n").unwrap();
        let drafts = kilat_config::DraftStore::new(tmp.path().join("drafts"));

        {
            let (pane, vcx) =
                cx.add_window_view(|_, _| EditorPane::new(test_config(Some(drafts.clone()))));
            let path = file.clone();
            pane.update_in(vcx, |pane, window, cx| pane.open(path, false, window, cx));
            vcx.run_until_parked();
            vcx.simulate_input("// belum disimpan\n");
            vcx.run_until_parked();
            pane.read_with(vcx, |pane, _| {
                let doc = pane.active_document().unwrap();
                assert!(doc.dirty);
                assert!(!doc.preview, "edit menjadikan tab permanen");
            });
            assert_eq!(drafts.load(&file), None, "draft baru ditulis setelah jeda");
            vcx.executor()
                .advance_clock(std::time::Duration::from_secs(5));
            vcx.run_until_parked();
            let draft = drafts.load(&file).expect("draft ditulis setelah 5 detik");
            assert!(draft.contains("belum disimpan"), "{draft}");
            assert_eq!(fs::read_to_string(&file).unwrap(), "fn asli() {}\n");
        }

        // Sesi baru (proses baru setelah kill -9): file dibuka, draft dipulihkan.
        let (pane, vcx) =
            cx.add_window_view(|_, _| EditorPane::new(test_config(Some(drafts.clone()))));
        let path = file.clone();
        pane.update_in(vcx, |pane, window, cx| pane.open(path, true, window, cx));
        vcx.run_until_parked();
        pane.read_with(vcx, |pane, cx| {
            let doc = pane.active_document().unwrap();
            assert!(doc.restored_draft);
            assert!(doc.dirty);
            assert!(doc.backend.text(cx).contains("belum disimpan"));
        });

        // Simpan: file ditulis, draft dihapus, mtime tersimpan.
        pane.update_in(vcx, |pane, window, cx| pane.save_active(window, cx));
        vcx.run_until_parked();
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .contains("belum disimpan")
        );
        assert_eq!(drafts.load(&file), None);
        pane.read_with(vcx, |pane, _| {
            let doc = pane.active_document().unwrap();
            assert!(!doc.dirty);
            assert_eq!(doc.disk_mtime, fs::metadata(&file).unwrap().modified().ok());
        });
    }

    /// AC T7: undo/redo 100 langkah konsisten.
    #[gpui_kit::test]
    fn undo_redo_100_steps(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("u.txt");
        fs::write(&file, "awal\n").unwrap();
        let (pane, vcx) = cx.add_window_view(|_, _| EditorPane::new(test_config(None)));
        let path = file.clone();
        pane.update_in(vcx, |pane, window, cx| pane.open(path, true, window, cx));
        vcx.run_until_parked();
        let state = pane.read_with(vcx, |pane, _| {
            pane.active_document().unwrap().backend.state().clone()
        });

        let mut snapshots = vec![state.read_with(vcx, |s, _| s.text().to_string())];
        for i in 0..100 {
            state.update_in(vcx, |s, window, cx| s.insert(format!("{i};"), window, cx));
            snapshots.push(state.read_with(vcx, |s, _| s.text().to_string()));
        }
        assert_eq!(snapshots.len(), 101);

        for step in (0..100).rev() {
            vcx.simulate_keystrokes("cmd-z");
            let text = state.read_with(vcx, |s, _| s.text().to_string());
            assert_eq!(text, snapshots[step], "undo ke langkah {step}");
        }
        for (step, expected) in snapshots.iter().enumerate().skip(1) {
            vcx.simulate_keystrokes("cmd-shift-z");
            let text = state.read_with(vcx, |s, _| s.text().to_string());
            assert_eq!(&text, expected, "redo ke langkah {step}");
        }
    }

    /// AC T9: 3 warna bergilir per kedalaman; kurung tanpa pasangan merah +
    /// underline; dihitung otomatis setelah file dibuka.
    #[gpui_kit::test]
    fn brackets_are_colored_by_depth(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let theme = kilat_theme::Theme::builtin("kilat-dark").unwrap();
        cx.update(|cx| crate::theme::apply(&theme, cx));
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("b.rs");
        fs::write(
            &file,
            "fn a() { let x = [(1)]; let s = \"(\"; }\nfn b( {}\n",
        )
        .unwrap();
        let (pane, vcx) = cx.add_window_view(|_, _| EditorPane::new(test_config(None)));
        let path = file.clone();
        pane.update_in(vcx, |pane, window, cx| pane.open(path, true, window, cx));
        vcx.run_until_parked();

        let brackets = pane.read_with(vcx, |pane, _| {
            pane.active_document()
                .unwrap()
                .brackets
                .clone()
                .expect("kurung dihitung")
        });
        let decorations = super::bracket_decorations(&brackets, &theme);
        let source = fs::read_to_string(&file).unwrap();
        let color_at = |needle: &str| {
            let start = source.find(needle).unwrap();
            decorations
                .iter()
                .find(|d| d.range.start == start)
                .map(|d| (d.color, d.underline.is_some()))
        };
        let depth = |n| Some((Some(crate::theme::hsla(theme.bracket_color(n))), false));
        assert_eq!(color_at("{ let"), depth(0));
        assert_eq!(color_at("[(1"), depth(1));
        assert_eq!(color_at("(1)"), depth(2));
        // Kurung di dalam string tidak diwarnai.
        assert_eq!(color_at("(\";"), None);
        // `fn b( {}`: kurung buka tanpa pasangan → merah + underline.
        let error = Some((Some(crate::theme::hsla(theme.unmatched_bracket)), true));
        assert_eq!(color_at("( {}"), error);
        assert_ne!(depth(0), depth(1));
        assert_eq!(depth(0), depth(3), "3 warna bergilir");
    }

    /// AC T11: buffer bersih dimuat ulang; buffer dirty mendapat
    /// pemberitahuan dengan pilihan muat ulang / pertahankan.
    #[gpui_kit::test]
    fn disk_changes_reload_or_conflict(cx: &mut TestAppContext) {
        use super::DiskChange;

        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("w.txt");
        fs::write(&file, "satu\n").unwrap();
        let (pane, vcx) = cx.add_window_view(|_, _| EditorPane::new(test_config(None)));
        let path = file.clone();
        pane.update_in(vcx, |pane, window, cx| pane.open(path, true, window, cx));
        vcx.run_until_parked();
        let text = |vcx: &mut gpui_kit::VisualTestContext| {
            pane.read_with(vcx, |pane, cx| {
                pane.active_document().unwrap().backend.text(cx)
            })
        };
        let doc_state = |vcx: &mut gpui_kit::VisualTestContext| {
            pane.read_with(vcx, |pane, _| {
                let doc = pane.active_document().unwrap();
                (doc.dirty, doc.disk_conflict)
            })
        };
        let changed = |vcx: &mut gpui_kit::VisualTestContext| {
            let paths = vec![file.clone()];
            pane.update_in(vcx, |pane, window, cx| {
                pane.on_disk_change(&paths, window, cx)
            });
            vcx.run_until_parked();
        };
        let write = |content: &str| {
            std::thread::sleep(std::time::Duration::from_millis(5));
            fs::write(&file, content).unwrap();
        };

        // Bersih → reload otomatis.
        write("dua\n");
        changed(vcx);
        assert_eq!(text(vcx), "dua\n");
        assert_eq!(doc_state(vcx), (false, None));

        // Dirty → pemberitahuan, isi lokal tidak disentuh.
        vcx.simulate_input("lokal ");
        vcx.run_until_parked();
        write("tiga\n");
        changed(vcx);
        assert_eq!(text(vcx), "lokal dua\n");
        assert_eq!(doc_state(vcx), (true, Some(DiskChange::Modified)));
        // Pertahankan.
        pane.update_in(vcx, |pane, window, cx| {
            pane.resolve_disk_conflict(false, window, cx)
        });
        assert_eq!(doc_state(vcx), (true, None));
        assert_eq!(text(vcx), "lokal dua\n");
        // Berubah lagi → Muat ulang membuang perubahan lokal.
        write("empat\n");
        changed(vcx);
        pane.update_in(vcx, |pane, window, cx| {
            pane.resolve_disk_conflict(true, window, cx)
        });
        vcx.run_until_parked();
        assert_eq!(text(vcx), "empat\n");
        assert_eq!(doc_state(vcx), (false, None));

        // Save milik Kilat sendiri tidak dianggap perubahan luar.
        vcx.simulate_input("x");
        vcx.run_until_parked();
        pane.update_in(vcx, |pane, window, cx| pane.save_active(window, cx));
        vcx.run_until_parked();
        changed(vcx);
        assert_eq!(doc_state(vcx), (false, None));
        // Kursor dipertahankan (di-clamp ke akhir baris) setelah reload.
        assert_eq!(fs::read_to_string(&file).unwrap(), "empatx\n");

        // Dihapus → pemberitahuan.
        fs::remove_file(&file).unwrap();
        changed(vcx);
        assert_eq!(doc_state(vcx).1, Some(DiskChange::Deleted));
        assert!(vcx.debug_bounds("notice-disk").is_some());
        assert!(vcx.debug_bounds("disk-reload").is_none());
    }

    /// AC T29: pemberitahuan ada di bawah kode, tidak menutupinya, dan paling
    /// tinggi separuh halaman walaupun pesannya panjang.
    #[gpui_kit::test]
    fn notices_stay_below_the_code(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.txt");
        fs::write(&file, "satu\n".repeat(200)).unwrap();
        let (pane, vcx) = cx.add_window_view(|_, _| EditorPane::new(test_config(None)));
        pane.update_in(vcx, |pane, window, cx| pane.open(file, true, window, cx));
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("notices").is_none());
        for (width, height, error) in [
            (1280., 800., None),
            (368., 356., None),
            (368., 356., Some("pesan panjang ".repeat(60))),
        ] {
            vcx.simulate_resize(gpui_kit::size(gpui_kit::px(width), gpui_kit::px(height)));
            let long = error.is_some();
            pane.update(vcx, |pane, cx| pane.show_notices(error, cx));
            vcx.run_until_parked();
            let code = vcx.debug_bounds("code").unwrap();
            let notices = vcx.debug_bounds("notices").unwrap();
            assert_eq!(code.bottom(), notices.top());
            assert_eq!(notices.bottom(), gpui_kit::px(height));
            assert!(
                notices.size.height <= gpui_kit::px(height / 2.),
                "{notices:?}"
            );
            assert_eq!(vcx.debug_bounds("notice-error").is_some(), long);
            for id in ["notice-disk", "notice-draft"] {
                let notice = vcx.debug_bounds(id).unwrap();
                assert!(notice.left() >= notices.left() && notice.right() <= notices.right());
                // Di window kecil dengan huruf uji yang lebar, sisanya digulir.
                if width > 1000. {
                    assert!(notice.bottom() <= notices.bottom(), "{id} {notice:?}");
                }
            }
            // Yang terakhir selalu terjangkau.
            vcx.simulate_event(gpui_kit::ScrollEvent {
                position: notices.center(),
                delta: gpui_kit::ScrollDelta::Pixels(gpui_kit::point(
                    gpui_kit::px(0.),
                    gpui_kit::px(-5000.),
                )),
                ..Default::default()
            });
            vcx.run_until_parked();
            let last = vcx.debug_bounds("notice-draft").unwrap();
            assert_eq!(last.bottom(), notices.bottom() - gpui_kit::px(16.));
        }
        // Jarak kiri 50 px, dan menyusut sampai 20 px di halaman sempit.
        for (width, left) in [(560., 20.), (595., 35.), (610., 50.), (800., 50.)] {
            vcx.simulate_resize(gpui_kit::size(gpui_kit::px(width), gpui_kit::px(800.)));
            vcx.run_until_parked();
            let notice = vcx.debug_bounds("notice-disk").unwrap();
            for (edge, expected) in [(notice.left(), left), (notice.right(), width - 20.)] {
                let off = (edge - gpui_kit::px(expected)).abs();
                assert!(off < gpui_kit::px(0.5), "{width} {notice:?}");
            }
        }
    }

    /// AC T29: file yang gagal dibuka dan file besar diberitahukan, juga saat
    /// belum ada file yang terbuka.
    #[gpui_kit::test]
    fn failed_and_large_files_are_announced(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("besar.txt");
        fs::write(&file, "lebih dari tiga byte").unwrap();
        let mut config = test_config(None);
        config.max_highlight_bytes = 3;
        let (pane, vcx) = cx.add_window_view(|_, _| EditorPane::new(config));
        let missing = tmp.path().join("tidak-ada.txt");
        for (path, shown, hidden) in [
            (missing, "notice-error", "notice-large"),
            (file, "notice-large", "notice-error"),
        ] {
            pane.update_in(vcx, |pane, window, cx| pane.open(path, true, window, cx));
            vcx.run_until_parked();
            assert!(vcx.debug_bounds(shown).is_some(), "{shown}");
            assert!(vcx.debug_bounds(hidden).is_none(), "{hidden}");
        }
    }

    /// AC T29: tombol di pemberitahuan bekerja, dan draft yang dibuang oleh
    /// Muat ulang tidak lagi disebut dipulihkan.
    #[gpui_kit::test]
    fn notice_buttons_save_reload_and_keep(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.txt");
        let drafts = kilat_config::DraftStore::new(tmp.path().join("drafts"));
        for (button, saved, shown) in [
            ("draft-save", "draft", "draft"),
            ("disk-reload", "luar", "luar"),
            ("disk-keep", "luar", "draft"),
        ] {
            fs::write(&file, "asli").unwrap();
            drafts.save(&file, "draft").unwrap();
            let (pane, vcx) =
                cx.add_window_view(|_, _| EditorPane::new(test_config(Some(drafts.clone()))));
            let path = file.clone();
            pane.update_in(vcx, |pane, window, cx| pane.open(path, true, window, cx));
            vcx.run_until_parked();
            assert!(vcx.debug_bounds("notice-draft").is_some());
            if button != "draft-save" {
                std::thread::sleep(std::time::Duration::from_millis(5));
                fs::write(&file, "luar").unwrap();
                let paths = [file.clone()];
                pane.update_in(vcx, |pane, window, cx| {
                    pane.on_disk_change(&paths, window, cx)
                });
                vcx.run_until_parked();
            }
            let button_bounds = vcx.debug_bounds(button).unwrap();
            vcx.simulate_click(button_bounds.center(), gpui_kit::Modifiers::none());
            vcx.run_until_parked();
            assert_eq!(fs::read_to_string(&file).unwrap(), saved, "{button}");
            pane.read_with(vcx, |pane, cx| {
                let doc = pane.active_document().unwrap();
                assert_eq!(doc.backend.text(cx), shown, "{button}");
                assert_eq!(doc.disk_conflict, None, "{button}");
                assert_eq!(doc.restored_draft, button == "disk-keep", "{button}");
            });
            assert!(vcx.debug_bounds("notice-disk").is_none(), "{button}");
        }
    }
}
