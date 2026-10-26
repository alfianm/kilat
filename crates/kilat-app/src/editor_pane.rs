//! Area editor: dokumen yang terbuka dan editor untuk dokumen aktif.

use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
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
}

impl Document {
    pub fn backend_read_only(&self, cx: &App) -> bool {
        self.backend.is_read_only(cx)
    }
}

pub enum EditorPaneEvent {
    /// Dokumen aktif berganti (atau ditutup semua).
    ActiveChanged(Option<PathBuf>),
}

pub struct EditorPane {
    documents: Vec<Document>,
    active: Option<usize>,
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
            options,
            max_highlight_bytes,
            error: None,
            scroll_bench: None,
        }
    }

    pub fn active_document(&self) -> Option<&Document> {
        self.active.and_then(|ix| self.documents.get(ix))
    }

    /// Buka `path` (atau aktifkan kalau sudah terbuka). File dibaca di
    /// background; editor dibuat di UI thread setelah isi siap.
    pub fn open(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ix) = self.documents.iter().position(|doc| doc.path == path) {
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
                Ok(file) => this.insert_loaded(file, requested, window, cx),
                Err(err) => {
                    tracing::warn!("{err}");
                    this.error = Some(err.to_string().into());
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn insert_loaded(
        &mut self,
        file: LoadedFile,
        requested: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Bisa sudah dibuka oleh permintaan lain selama file dibaca.
        if let Some(ix) = self.documents.iter().position(|doc| doc.path == file.path) {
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
        self.documents.push(Document {
            path: file.path,
            language: file.language,
            backend,
            large: file.large,
        });
        self.error = None;
        let ix = self.documents.len() - 1;
        self.activate(ix, window, cx);

        if let Some(total) = bench_lines
            && self.scroll_bench.is_none()
        {
            self.start_scroll_bench(total, window, cx);
        }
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
        let theme = cx.theme();
        let font_family = theme.mono_font_family.clone();
        let font_size = theme.mono_font_size;
        let doc = self.active.and_then(|ix| self.documents.get(ix));

        v_flex()
            .id("editor-pane")
            .size_full()
            .bg(theme.background)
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
        pane.update_in(cx, |pane, window, cx| pane.open(rs.clone(), window, cx));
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
        pane.update_in(cx, |pane, window, cx| pane.open(rs.clone(), window, cx));
        cx.run_until_parked();
        pane.read_with(cx, |pane, _| assert_eq!(pane.documents.len(), 1));

        pane.update_in(cx, |pane, window, cx| pane.open(bad.clone(), window, cx));
        cx.run_until_parked();
        pane.read_with(cx, |pane, _| {
            assert_eq!(pane.documents.len(), 1);
            let error = pane.error.as_ref().expect("pesan error");
            assert!(error.contains("UTF-8"), "{error}");
        });
    }
}
