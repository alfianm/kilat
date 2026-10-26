//! Area editor: dokumen yang terbuka dan editor untuk dokumen aktif.

use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_editor::{CodeEditorBackend, EditorBackend, EditorOptions, LoadedFile, load_file};
use kilat_syntax::LanguageId;

/// Satu file yang terbuka.
pub struct Document {
    pub path: PathBuf,
    pub language: LanguageId,
    pub backend: CodeEditorBackend,
    /// File > `max_highlight_bytes`: read-only tanpa highlighting.
    pub large: bool,
    /// Tab preview (klik tunggal di tree): italic, diganti preview berikutnya.
    pub preview: bool,
    /// Ada perubahan yang belum disimpan.
    pub dirty: bool,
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

/// Jumlah tab tertutup yang diingat untuk Cmd+Shift+T.
const MAX_CLOSED: usize = 20;
const TAB_HEIGHT: f32 = 32.;

pub enum EditorPaneEvent {
    /// Dokumen aktif berganti (atau ditutup semua).
    ActiveChanged(Option<PathBuf>),
}

pub struct EditorPane {
    documents: Vec<Document>,
    active: Option<usize>,
    /// Path tab yang ditutup, terbaru di akhir.
    closed: Vec<PathBuf>,
    options: EditorOptions,
    max_highlight_bytes: u64,
    /// Pesan error terakhir (file tidak bisa dibuka), tampil di atas editor.
    error: Option<SharedString>,
    scroll_bench: Option<ScrollBench>,
}

impl EventEmitter<EditorPaneEvent> for EditorPane {}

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
    pub fn new(options: EditorOptions, max_highlight_bytes: u64) -> Self {
        Self {
            documents: Vec::new(),
            active: None,
            closed: Vec::new(),
            options,
            max_highlight_bytes,
            error: None,
            scroll_bench: None,
        }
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
        if let Some(ix) = self.index_of(&path) {
            if permanent {
                self.documents[ix].preview = false;
            }
            self.activate(ix, window, cx);
            return;
        }
        let requested = Instant::now();
        let max_bytes = self.max_highlight_bytes;
        let task_path = path.clone();
        let load = cx
            .background_executor()
            .spawn(async move { load_file(&task_path, max_bytes) });
        cx.spawn_in(window, async move |this, cx| {
            let result = load.await;
            let _ = this.update_in(cx, |this, window, cx| match result {
                Ok(file) => this.insert_loaded(file, permanent, requested, window, cx),
                Err(err) => {
                    tracing::warn!("{err}");
                    this.error = Some(err.to_string().into());
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn index_of(&self, path: &Path) -> Option<usize> {
        self.documents.iter().position(|doc| doc.path == path)
    }

    fn insert_loaded(
        &mut self,
        file: LoadedFile,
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
        backend.set_text(&file.text, file.language, window, cx);
        // T5: mode read-only. Editing diaktifkan di T7.
        backend.set_read_only(true, cx);
        tracing::info!(
            path = %file.path.display(),
            language = file.language.name(),
            bytes = file.text.len(),
            large = file.large,
            open_ms = requested.elapsed().as_millis(),
            "file dibuka"
        );
        let document = Document {
            path: file.path,
            language: file.language,
            backend,
            large: file.large,
            preview: !permanent,
            dirty: false,
        };
        self.error = None;
        let ix = self.insert_document(document);
        self.activate(ix, window, cx);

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

    /// Jadikan tab permanen (klik ganda di tab atau tree).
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

    /// Tutup tab `ix`. Path diingat untuk dibuka kembali.
    pub fn close(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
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
            cx.notify();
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
                return;
            }
        }
    }

    /// Pindah ke tab berikut (`delta = 1`) atau sebelumnya (`-1`), memutar.
    pub fn activate_relative(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let len = self.documents.len();
        let Some(active) = self.active.filter(|_| len > 0) else {
            return;
        };
        let next = (active as isize + delta).rem_euclid(len as isize) as usize;
        self.activate(next, window, cx);
    }

    fn activate(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if ix >= self.documents.len() {
            return;
        }
        self.active = Some(ix);
        self.documents[ix].backend.focus(window, cx);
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = (!self.documents.is_empty()).then(|| self.render_tabs(cx));
        let theme = cx.theme();
        let font_family = theme.mono_font_family.clone();
        let font_size = theme.mono_font_size;
        let doc = self.active.and_then(|ix| self.documents.get(ix));

        v_flex()
            .id("editor-pane")
            .size_full()
            .bg(theme.background)
            .children(tabs)
            .when_some(self.error.clone(), |pane, error| {
                pane.child(banner(error, theme.danger, theme.danger_foreground))
            })
            .when(doc.is_some_and(|doc| doc.large), |pane| {
                pane.child(banner(
                    "File lebih besar dari batas highlighting: dibuka read-only tanpa warna."
                        .into(),
                    theme.warning,
                    theme.warning_foreground,
                ))
            })
            .child(match doc {
                Some(doc) => div()
                    .flex_1()
                    .min_h_0()
                    .child(doc.backend.element(font_family, font_size, cx))
                    .into_any_element(),
                None => div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.muted_foreground)
                    .child("Pilih file di sidebar")
                    .into_any_element(),
            })
    }
}

impl EditorPane {
    fn render_tabs(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        h_flex()
            .id("tabs")
            .w_full()
            .h(px(TAB_HEIGHT))
            .flex_none()
            .overflow_x_scroll()
            .bg(theme.tab_bar)
            .border_b_1()
            .border_color(theme.border)
            .children(self.documents.iter().enumerate().map(|(ix, doc)| {
                let active = self.active == Some(ix);
                let indicator = if doc.dirty {
                    div()
                        .id(("tab-dirty", ix))
                        .w(px(16.))
                        .text_center()
                        .child("●")
                } else {
                    div()
                        .id(("tab-close", ix))
                        .w(px(16.))
                        .flex()
                        .justify_center()
                        .rounded_sm()
                        .hover(|style| style.bg(theme.list_hover))
                        .child(Icon::new(IconName::Close).xsmall())
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            this.close(ix, window, cx);
                        }))
                };
                h_flex()
                    .id(("tab", ix))
                    .h_full()
                    .flex_none()
                    .pl_3()
                    .pr_1()
                    .gap_1()
                    .text_sm()
                    .border_r_1()
                    .border_color(theme.border)
                    .bg(if active { theme.tab_active } else { theme.tab })
                    .text_color(if active {
                        theme.tab_active_foreground
                    } else {
                        theme.tab_foreground
                    })
                    .child(
                        div()
                            .when(doc.preview, |label| label.italic())
                            .child(doc.title()),
                    )
                    .child(indicator)
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        if event.click_count() >= 2 {
                            this.make_permanent(ix, cx);
                        }
                        this.activate(ix, window, cx);
                    }))
            }))
    }
}

fn banner(text: SharedString, bg: Hsla, fg: Hsla) -> impl IntoElement {
    h_flex()
        .w_full()
        .px_3()
        .py_1()
        .text_sm()
        .bg(bg)
        .text_color(fg)
        .child(text)
}

/// Path dokumen untuk ditampilkan di status bar (relatif ke `root` kalau bisa).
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

    use super::EditorPane;

    #[gpui_kit::test]
    fn opens_file_read_only_with_detected_language(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let rs = tmp.path().join("lib.rs");
        let bad = tmp.path().join("latin1.txt");
        fs::write(&rs, "pub fn x() -> u8 { 1 }\n").unwrap();
        fs::write(&bad, [0x63, 0xE9]).unwrap();

        let (pane, cx) =
            cx.add_window_view(|_, _| EditorPane::new(EditorOptions::default(), 5_000_000));
        pane.update_in(cx, |pane, window, cx| {
            pane.open(rs.clone(), true, window, cx)
        });
        cx.run_until_parked();
        pane.read_with(cx, |pane, cx| {
            let doc = pane.active_document().expect("dokumen aktif");
            assert_eq!(doc.path, rs);
            assert_eq!(doc.language, LanguageId::Rust);
            assert_eq!(doc.backend.text(cx), "pub fn x() -> u8 { 1 }\n");
            assert!(doc.backend_read_only(cx));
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

        let (pane, cx) =
            cx.add_window_view(|_, _| EditorPane::new(EditorOptions::default(), 5_000_000));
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
        // Klik ganda di tab: permanen.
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
}
