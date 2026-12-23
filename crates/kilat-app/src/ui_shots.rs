//! Gambar window utama ke `target/ui-shots` untuk memeriksa tampilan tanpa
//! merekam layar (T20).
//!
//! GPUI menggambar isi window dengan Metal ke tekstur, bukan ke layar, dan
//! teksnya memakai CoreText asli. Saat membaca gambarnya, ingat bahwa:
//! - ukurannya 2× ukuran window, seperti di layar Retina;
//! - tombol merah/kuning/hijau tidak ada karena digambar macOS, dan kursor teks
//!   tidak ada karena window uji tidak diaktifkan;
//! - window dibuka 1280×800 seperti biasa lalu diubah ukurannya, jadi lebar
//!   sidebar di 640 dan 1920 bukan lebar awalnya.

use std::{fs, path::Path, sync::Arc, time::Instant};

use gpui_apple::{AppleTextSystem, metal_renderer::MetalHeadlessRenderer};
use gpui_kit::{
    HeadlessAppContext, Pixels, Size,
    assets::Assets,
    component::{Theme, ThemeMode},
    px, size,
};
use kilat_config::Settings;
use kilat_syntax::Scope;
use kilat_workspace::Workspace;

use crate::{
    fonts,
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
}

fn draw_main_window(project: &Path, window_size: Size<Pixels>, out: &Path) {
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(AppleTextSystem::new()),
        Arc::new(Assets),
        || Ok(Some(Box::new(MetalHeadlessRenderer::new()))),
    );
    let workspace = Workspace::open(project, true).unwrap();
    let project = workspace.root().to_path_buf();
    // Urutannya sama dengan `main`, tetapi dengan setelan bawaan supaya
    // gambarnya tidak bergantung pada config user.
    let settings = Settings::default();
    let theme = theme::load(&settings, None);
    let (window, view) = cx.update(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        theme::apply(&theme, cx);
        fonts::apply_editor_font(&settings.editor, cx);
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
    // tulisan redup, nomor baris, dan highlight memakai warna tema.
    for color in [
        theme.colors.background,
        theme.colors.sidebar,
        theme.colors.muted,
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
