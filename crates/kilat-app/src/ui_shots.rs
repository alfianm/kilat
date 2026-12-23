//! Gambar window utama dan tree ke `target/ui-shots` untuk memeriksa tampilan
//! tanpa merekam layar (T20).
//!
//! GPUI menggambar isi window dengan Metal ke tekstur, bukan ke layar, dan
//! teksnya memakai CoreText asli. Saat membaca gambarnya, ingat bahwa:
//! - ukurannya 2× ukuran window, seperti di layar Retina;
//! - tombol merah/kuning/hijau tidak ada karena digambar macOS, dan kursor teks
//!   tidak ada karena window uji tidak diaktifkan;
//! - window dibuka 1280×800 seperti biasa lalu diubah ukurannya, jadi lebar
//!   sidebar di 640 dan 1920 bukan lebar awalnya.

use std::{fs, os::unix::fs::symlink, path::Path, sync::Arc, time::Instant};

use gpui_apple::{AppleTextSystem, metal_renderer::MetalHeadlessRenderer};
use gpui_kit::{
    AppContext as _, Bounds, HeadlessAppContext, MouseMoveEvent, Pixels, PlatformInput, Size,
    WindowBounds, WindowOptions,
    component::{Theme, ThemeMode},
    point, px, size,
};
use kilat_config::Settings;
use kilat_syntax::{Scope, language};
use kilat_theme::Theme as KilatThemeData;
use kilat_workspace::Workspace;

use crate::{
    assets::AppAssets,
    file_tree::FileTreeView,
    fonts,
    language_mark::language_mark,
    root::{self, MainWindowInit},
    theme,
};

/// Ukuran minimum window, ukuran saat dibuka, dan layar penuh.
const SIZES: [(u16, u16); 3] = [(640, 400), (1280, 800), (1920, 1080)];

/// Empat bahasa berbeda; file terakhir yang aktif.
const FILES: [&str; 4] = [
    "resources/views/invoice/index.blade.php",
    "core/src/invoice.rs",
    "web/src/api/invoice.ts",
    "app/Http/Controllers/InvoiceController.php",
];

/// Folder yang dibuka di tree, supaya file aktif dan garis indentasi terlihat.
const FOLDERS: [&str; 3] = ["app", "app/Http", "app/Http/Controllers"];

/// Butuh GPU dan menulis ke `target/`; jalankan manual:
/// `cargo test -p kilat-app -- --ignored ui_shots`.
#[test]
#[ignore]
fn ui_shots() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repo.join("tests/fixtures/sample-project");
    let dir = repo.join("target/ui-shots");
    fs::create_dir_all(&dir).unwrap();
    for (width, height) in SIZES {
        let out = dir.join(format!("{width}x{height}.png"));
        draw_main_window(&project, size(px(width.into()), px(height.into())), &out);
    }
    draw_tree(&dir.join("tree.png"));
}

/// Urutannya sama dengan `main`, tetapi dengan setelan bawaan supaya gambarnya
/// tidak bergantung pada config user.
fn start_app(settings: &Settings) -> (HeadlessAppContext, KilatThemeData) {
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(AppleTextSystem::new()),
        Arc::new(AppAssets),
        || Ok(Some(Box::new(MetalHeadlessRenderer::new()))),
    );
    let theme = theme::load(settings, None);
    cx.update(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        theme::apply(&theme, cx);
        fonts::apply_editor_font(&settings.editor, cx);
    });
    (cx, theme)
}

fn draw_main_window(project: &Path, window_size: Size<Pixels>, out: &Path) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let workspace = Workspace::open(project, true).unwrap();
    let project = workspace.root().to_path_buf();
    let (window, view) = cx.update(|cx| {
        let init = MainWindowInit {
            workspace: Some(workspace),
            files: Vec::new(),
            settings,
            drafts: None,
            config_dir: None,
            watch_files: false,
            started: Instant::now(),
        };
        root::open_main_window(init, cx).unwrap()
    });
    cx.run_until_parked();
    for folder in FOLDERS {
        cx.update(|cx| {
            let tree = view.read(cx).file_tree.clone();
            tree.update(cx, |tree, cx| tree.click(&project.join(folder), cx));
        });
        cx.run_until_parked();
    }
    // Satu per satu: kalau dibuka sekaligus, urutan tab dan file aktifnya
    // mengikuti urutan selesai dimuat.
    for file in FILES {
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |view, cx| {
                view.open_files(vec![project.join(file)], window, cx)
            })
        })
        .unwrap();
        cx.run_until_parked();
    }
    let device_size = cx
        .update_window(window, |_, window, cx| {
            window.resize(window_size);
            window.bounds_changed(cx);
            window_size.to_device_pixels(window.scale_factor())
        })
        .unwrap();
    cx.run_until_parked();

    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();
    assert_eq!(
        image.dimensions(),
        (device_size.width.0 as u32, device_size.height.0 as u32)
    );
    // Latar dan sidebar membuktikan window tergambar; warna lain membuktikan
    // tulisan redup, garis indentasi, nomor baris, dan highlight memakai warna
    // tema.
    for color in [
        theme.colors.background,
        theme.colors.sidebar,
        theme.colors.muted,
        theme.colors.guide,
        theme.colors.gutter,
        theme.colors.gutter_active,
        theme.color(Scope::Keyword),
    ] {
        let expected = [color.r, color.g, color.b, 255];
        assert!(
            image.pixels().any(|pixel| pixel.0 == expected),
            "{color} tidak ada di {}",
            out.display()
        );
    }
}

/// Setiap jenis baris tree: folder terbuka dan tertutup, entri yang di-ignore,
/// symlink, dan satu file per bahasa.
fn draw_tree(out: &Path) {
    let (tmp, outside) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let workspace = Workspace::open(tmp.path(), true).unwrap();
    let root = workspace.root().to_path_buf();
    for dir in ["src/api", "tests", "vendor"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    for file in ["src/api/client.ts", "vendor/autoload.php"] {
        fs::write(root.join(file), "").unwrap();
    }
    fs::write(root.join(".gitignore"), "vendor/\n").unwrap();
    symlink(outside.path(), root.join("luar-project")).unwrap();
    symlink(root.join("src"), root.join("tautan-src")).unwrap();
    let languages = || language::all().iter().filter(|language| !language.hidden);
    for language in languages() {
        let name = format!("{}.{}", language.name, language.extensions[0]);
        fs::write(root.join(name), "").unwrap();
    }

    let (mut cx, theme) = start_app(&Settings::default());
    let (window, tree) = cx.update(|cx| {
        let bounds = Bounds::centered(None, size(px(272.), px(860.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|cx| FileTreeView::new(Some(workspace), cx))
        })
        .unwrap()
    });
    cx.run_until_parked();
    // Yang terakhir diklik menjadi baris aktif.
    for path in ["src", "src/api", "vendor", "src/api/client.ts"] {
        cx.update(|cx| tree.update(cx, |tree, cx| tree.click(&root.join(path), cx)));
        cx.run_until_parked();
    }
    // Baris pertama ada di bawah judul bagian setinggi 40 px. Pointer di baris
    // kelima (`tests`), di tepi kiri, menyorot seluruh barisnya.
    let row_top = |row: u16| 40 + row * 28;
    cx.update_window(window, |_, window, cx| {
        let hover = MouseMoveEvent {
            position: point(px(4.), px((row_top(4) + 14).into())),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::MouseMove(hover), cx);
    })
    .unwrap();
    cx.run_until_parked();
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();

    // `vendor/autoload.php` di baris ketujuh di-ignore: tulisannya separuh jalan
    // antara warna biasa dan latar.
    let top = u32::from(row_top(6)) * 2;
    let name = image
        .enumerate_pixels()
        .filter(|(x, y, _)| *x > 110 && (top..top + 56).contains(y));
    let brightest = name.map(|(_, _, pixel)| pixel.0[1]).max().unwrap();
    let half = theme.colors.foreground.g.midpoint(theme.colors.sidebar.g);
    assert!(
        brightest.abs_diff(half) <= 1,
        "entri di-ignore {brightest}, seharusnya {half}"
    );

    let mut colors = vec![
        theme.colors.guide,
        theme.colors.row_active,
        theme.colors.row_hover,
        theme.colors.strong,
    ];
    colors.extend(languages().map(|language| language_mark(language.id, &theme).color));
    for color in colors {
        let expected = [color.r, color.g, color.b, 255];
        assert!(
            image.pixels().any(|pixel| pixel.0 == expected),
            "{color} tidak ada di {}",
            out.display()
        );
    }
}
