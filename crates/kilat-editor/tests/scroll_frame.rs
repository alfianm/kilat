//! AC T5: scroll file 10.000 baris tanpa frame > 16 ms.
//!
//! Window GPUI headless dengan text system CoreText asli (bukan noop), editor
//! berisi `big.rs` dengan highlight Rust. Setiap langkah menggulir 40 baris
//! (≈ satu layar, semua baris baru) lalu mengukur `Window::draw` = render +
//! layout + paint satu frame, sama dengan yang diukur GPUI sebagai
//! "frame duration". Pengukuran di app sungguhan: `script/scroll-bench.sh`.
//! Gagal = exit code bukan 0 (panic).

// `harness = false` bukan `cfg(test)`, jadi izin unwrap di test harus eksplisit.
#![allow(clippy::unwrap_used)]

use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext, TestDispatcher,
    VisualTestContext, Window, div, px,
};
use kilat_editor::{CodeEditorBackend, CursorPosition, EditorBackend, EditorOptions};
use kilat_syntax::LanguageId;

struct Host {
    backend: CodeEditorBackend,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(self.backend.element("Menlo".into(), px(13.), cx))
    }
}

fn draw_frame(cx: &mut VisualTestContext) -> Duration {
    cx.update(|window, cx| {
        let started = Instant::now();
        window.refresh();
        let arena = window.draw(cx);
        arena.clear(cx);
        started.elapsed()
    })
}

/// `harness = false`: platform macOS (untuk text system CoreText) hanya boleh
/// dibuat di main thread.
fn main() {
    let source = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/sample-project/core/src/big.rs"),
    )
    .unwrap();
    let total_lines = source.lines().count();
    assert_eq!(total_lines, 10_000);

    let text_system = gpui_kit::platform::current_platform(true).text_system();
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, text_system);
    cx.update(gpui_kit::init);
    let (host, cx) = cx.add_window_view(|window, cx| Host {
        backend: CodeEditorBackend::new(&EditorOptions::default(), window, cx),
    });
    let backend = host.read_with(cx, |host, _| host.backend.clone());
    // Buka file 10.000 baris: set_text → parse background (tanpa debounce
    // saat dibuka) → frame pertama yang sudah ber-highlight.
    let lang = if std::env::var_os("PLAIN").is_some() {
        LanguageId::PlainText
    } else {
        LanguageId::Rust
    };
    let opened = Instant::now();
    cx.update(|window, cx| backend.set_text(&source, lang, window, cx));
    let set_text = opened.elapsed();
    cx.run_until_parked();
    let parsed = opened.elapsed();
    draw_frame(cx);
    let open_to_highlight = opened.elapsed();
    println!(
        "buka + highlight penuh 10.000 baris: {open_to_highlight:?} (siapkan query + set_text {set_text:?}, +parse {:?}, +frame {:?})",
        parsed - set_text,
        open_to_highlight - parsed
    );

    // Frame pertama membangun cache layout/shaping; tidak dihitung.
    for _ in 0..3 {
        draw_frame(cx);
        cx.run_until_parked();
    }

    let mut frames = Vec::new();
    let mut line = 0;
    while line < total_lines {
        line += 40;
        cx.update(|_, cx| backend.scroll_to_line(line, cx));
        cx.run_until_parked();
        frames.push(draw_frame(cx));
    }
    let visible = cx.update(|_, cx| backend.first_visible_line(cx));
    let rows = cx.update(|_, cx| {
        backend
            .state()
            .read(cx)
            .visible_row_range()
            .map(|range| range.len())
    });
    let bounds = cx.update(|window, _| window.bounds().size);
    let line_height = cx.update(|_, cx| backend.state().read(cx).line_height());
    println!("window {bounds:?}, tinggi baris {line_height:?}, {rows:?} baris terlihat per frame");
    assert!(
        rows.is_some_and(|rows| rows >= 20),
        "viewport terlalu kecil: {rows:?}"
    );
    assert!(
        visible.is_some_and(|first| first > total_lines / 2),
        "editor tidak tergulir: {visible:?}"
    );

    frames.sort();
    let max = *frames.last().unwrap();
    let p50 = frames[frames.len() / 2];
    let p99 = frames[frames.len() * 99 / 100];
    println!(
        "scroll 10.000 baris: {} frame, p50 {p50:?}, p99 {p99:?}, max {max:?}",
        frames.len()
    );

    // Latensi ketik: satu karakter diketik di tengah file 10.000 baris, lalu
    // satu frame digambar (input → frame siap ditampilkan).
    cx.update(|window, cx| {
        backend.focus(window, cx);
        backend.set_cursor(
            CursorPosition {
                line: 5_000,
                column: 4,
            },
            window,
            cx,
        );
    });
    cx.run_until_parked();
    draw_frame(cx);
    let mut typing = Vec::new();
    for ch in "let latensi = 42;".chars() {
        let started = Instant::now();
        cx.simulate_input(&ch.to_string());
        draw_frame(cx);
        typing.push(started.elapsed());
    }
    cx.run_until_parked();
    let typed = cx.update(|_, cx| backend.text(cx));
    assert!(
        typed.contains("let latensi = 42;"),
        "ketikan masuk ke editor"
    );
    typing.sort();
    let typing_max = *typing.last().unwrap();
    let typing_p50 = typing[typing.len() / 2];
    println!(
        "ketik 1 karakter (input + frame): {} sampel, p50 {typing_p50:?}, max {typing_max:?}",
        typing.len()
    );

    // Build debug (cargo test biasa) tidak dioptimasi; batas hanya diperiksa
    // di build release: `script/perf-tests.sh`.
    if cfg!(debug_assertions) {
        println!("build debug: batas 16 ms tidak diperiksa");
        return;
    }
    assert!(
        max < Duration::from_millis(16),
        "frame terlama {max:?} (p99 {p99:?})"
    );
    assert!(
        typing_max < Duration::from_millis(16),
        "latensi ketik terlama {typing_max:?}"
    );
    assert!(
        open_to_highlight < Duration::from_millis(100),
        "buka + highlight {open_to_highlight:?}"
    );
}
