//! Waktu satu frame saat mengetik di file 10.000 baris (AC T23) dan saat
//! menggulir 10.000 hasil pencarian (AC T26). GPUI menggambar ulang seluruh
//! window di setiap perubahan, jadi tree, daftar Terbuka, dan baris atas ikut
//! terhitung; `scroll_frame` di kilat-editor mengukur editornya saja.

use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

use gpui_kit::{
    AnyWindowHandle, App, HeadlessAppContext, Keystroke, PlatformInput, ScrollDelta, ScrollEvent,
    Window, point, px, size,
};
use kilat_config::Settings;

use crate::ui_shots::{open_file, open_project, open_window, resize, start_app};

const LIMIT: Duration = Duration::from_millis(16);

/// Waktu `act` beserta frame sesudahnya.
fn frame(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    act: impl FnOnce(&mut Window, &mut App),
) -> Duration {
    let frame = cx
        .update_window(window, |_, window, cx| {
            let started = Instant::now();
            act(window, cx);
            window.refresh();
            window.draw(cx).clear(cx);
            started.elapsed()
        })
        .unwrap();
    cx.run_until_parked();
    frame
}

fn press(cx: &mut HeadlessAppContext, window: AnyWindowHandle, key: &'static str) -> Duration {
    let key = Keystroke::parse(key).unwrap();
    frame(cx, window, |window, cx| {
        window.dispatch_keystroke(key, cx);
    })
}

/// Batasnya hanya diperiksa di build release: `script/perf-tests.sh`.
fn report(name: &str, mut frames: Vec<Duration>) {
    frames.sort();
    let max = *frames.last().unwrap();
    println!(
        "{name}: {} frame, p50 {:?}, p99 {:?}, max {max:?}",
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

#[test]
#[ignore]
fn typing_frame_time() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repo.join("tests/fixtures/sample-project");
    let settings = Settings::default();
    let (mut cx, _) = start_app(&settings);
    let (window, view) = open_project(&project, settings, &mut cx);
    open_file(project.join("core/src/big.rs"), window, &view, &mut cx);
    resize(window, size(px(1920.), px(1080.)), &mut cx);
    for key in ["cmd-g", "5", "0", "0", "0", "enter"] {
        press(&mut cx, window, key);
    }
    let frames = (0..200)
        .map(|ix| {
            let key = ["l", "e", "t", "space", "x", ";", "enter"][ix % 7];
            press(&mut cx, window, key)
        })
        .collect();

    let page = cx.update(|cx| view.read(cx).active_page(cx)).unwrap();
    assert_eq!(page.name, "big.rs");
    assert_eq!(
        page.position, "Baris 5028, kolom 5",
        "ketikan masuk ke editor"
    );
    report("ketik di window penuh", frames);
}

/// Melompat satu layar per frame, jadi setiap barisnya baru: ke bawah sebagian
/// belum berwarna, ke atas semuanya sudah. Setiap frame diukur tiga kali dan
/// yang tercepat yang dihitung, karena proses lain hanya bisa menambah waktunya.
#[test]
#[ignore]
fn search_frame_time() {
    // Semua barisnya berbeda karena teks yang sama cukup dibentuk sekali. Satu
    // dari sepuluh memenuhi lebar halaman.
    let line = |id: usize| match id % 10 {
        0 => {
            let calls: String = (0..40).map(|arg| format!("f{arg}(a, {id}), ")).collect();
            format!("let needles_{id} = [{calls}];\n")
        }
        1..4 => format!("    let needle_{id} = compute(needle, {id}); // komentar\n"),
        4..7 => format!("\tif needle_{id}.is_some() {{\treturn Err(needle); }}\n"),
        _ => format!("fn needle_{id}(needle: &str) -> Option<&str> {{ None }}\n"),
    };
    let project = tempfile::tempdir().unwrap();
    for file in 0..250 {
        let text: String = (file * 40..(file + 1) * 40).map(line).collect();
        fs::write(project.path().join(format!("file_{file}.rs")), text).unwrap();
    }
    let settings = Settings::default();
    let (mut cx, _) = start_app(&settings);
    let (window, view) = open_window(project.path(), settings, &mut cx);
    resize(window, size(px(1920.), px(1080.)), &mut cx);
    press(&mut cx, window, "cmd-shift-f");
    let colored = |cx: &mut HeadlessAppContext, row| {
        cx.update(|cx| {
            let search = view.read(cx).project_search.read(cx);
            !search.styles(row).is_empty()
        })
    };
    // 10.000 hasil dan 250 judul file.
    let last = 10_249;
    let mut frames = vec![Duration::MAX; 500];
    for _ in 0..3 {
        for key in ["cmd-a", "n", "e", "e", "d", "l", "e"] {
            press(&mut cx, window, key);
        }
        cx.advance_clock(Duration::from_millis(300));
        cx.run_until_parked();
        assert!(colored(&mut cx, 1) && !colored(&mut cx, last));
        for (ix, fastest) in frames.iter_mut().enumerate() {
            if ix == 250 {
                assert!(colored(&mut cx, last), "tidak sampai ke hasil terakhir");
            }
            let step = if ix < 250 { -900. } else { 900. };
            let wheel = ScrollEvent {
                position: point(px(1200.), px(600.)),
                delta: ScrollDelta::Pixels(point(px(0.), px(step))),
                ..Default::default()
            };
            let time = frame(&mut cx, window, |window, cx| {
                window.dispatch_event(PlatformInput::Scroll(wheel), cx);
            });
            *fastest = time.min(*fastest);
        }
    }
    report("gulir 10.000 hasil", frames);
}
