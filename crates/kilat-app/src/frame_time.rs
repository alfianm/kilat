//! Waktu satu frame saat mengetik di file 10.000 baris (AC T23). GPUI
//! menggambar ulang seluruh window di setiap perubahan, jadi tree, daftar
//! Terbuka, dan baris atas ikut terhitung; `scroll_frame` di kilat-editor
//! mengukur editornya saja.

use std::{
    path::Path,
    time::{Duration, Instant},
};

use gpui_kit::{Keystroke, px, size};
use kilat_config::{Keymap, Settings};

use crate::{
    keymap,
    ui_shots::{open_file, open_project, resize, start_app},
};

const LIMIT: Duration = Duration::from_millis(16);

/// Batasnya hanya diperiksa di build release: `script/perf-tests.sh`.
#[test]
#[ignore]
fn typing_frame_time() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repo.join("tests/fixtures/sample-project");
    let settings = Settings::default();
    let (mut cx, _) = start_app(&settings);
    cx.update(|cx| keymap::bind(&Keymap::default(), cx));
    let (window, view) = open_project(&project, settings, &mut cx);
    open_file(project.join("core/src/big.rs"), window, &view, &mut cx);
    resize(window, size(px(1920.), px(1080.)), &mut cx);

    let mut press = |key: &'static str| {
        let key = Keystroke::parse(key).unwrap();
        let frame = cx
            .update_window(window, |_, window, cx| {
                let started = Instant::now();
                window.dispatch_keystroke(key, cx);
                window.refresh();
                window.draw(cx).clear(cx);
                started.elapsed()
            })
            .unwrap();
        cx.run_until_parked();
        frame
    };
    for key in ["cmd-g", "5", "0", "0", "0", "enter"] {
        press(key);
    }
    let mut frames: Vec<_> = (0..200)
        .map(|ix| press(["l", "e", "t", "space", "x", ";", "enter"][ix % 7]))
        .collect();

    let page = cx.update(|cx| view.read(cx).active_page(cx)).unwrap();
    assert_eq!(page.name, "big.rs");
    assert_eq!(
        page.position, "Baris 5028, kolom 5",
        "ketikan masuk ke editor"
    );
    frames.sort();
    let max = *frames.last().unwrap();
    println!(
        "ketik di window penuh: {} frame, p50 {:?}, p99 {:?}, max {max:?}",
        frames.len(),
        frames[frames.len() / 2],
        frames[frames.len() * 99 / 100],
    );
    if cfg!(debug_assertions) {
        println!("build debug: batas 16 ms tidak diperiksa");
        return;
    }
    assert!(max < LIMIT, "frame terlama {max:?}");
}
