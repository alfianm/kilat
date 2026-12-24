//! Gambar window utama, daftar Terbuka, tree, halaman kosong, halaman
//! pencarian, dan kolom cari di file ke `target/ui-shots` untuk memeriksa
//! tampilan tanpa merekam layar (T20).
//!
//! GPUI menggambar isi window dengan Metal ke tekstur, bukan ke layar, dan
//! teksnya memakai CoreText asli. Saat membaca gambarnya, ingat bahwa:
//! - ukurannya 2× ukuran window, seperti di layar Retina;
//! - tombol merah/kuning/hijau tidak ada karena digambar macOS, dan kursor teks
//!   tidak ada karena window uji tidak diaktifkan.

use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_apple::{AppleTextSystem, metal_renderer::MetalHeadlessRenderer};
use gpui_kit::{
    Action, AnyWindowHandle, AppContext as _, Bounds, DevicePixels, Entity, HeadlessAppContext,
    Keystroke, MouseMoveEvent, Pixels, PlatformInput, Size, WindowBounds, WindowOptions,
    component::{Theme, ThemeMode},
    point, px, size,
};
use kilat_config::{Keymap, Settings};
use kilat_editor::EditorBackend as _;
use kilat_syntax::{Scope, language};
use kilat_theme::{Rgba, Theme as KilatThemeData};
use kilat_workspace::Workspace;

use crate::{
    CloseTab, Find, FindInProject, FindReplace, QuickOpenFile, ToggleSidebar,
    assets::AppAssets,
    file_tree::FileTreeView,
    fonts,
    language_mark::language_mark,
    root::{self, KilatWindow, MainWindowInit},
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
        let window_size = size(px(width.into()), px(height.into()));
        draw_main_window(&project, window_size, true, &out);
    }
    let out = dir.join("tanpa-sidebar.png");
    draw_main_window(&project, size(px(1280.), px(800.)), false, &out);
    draw_brackets(&project, &dir.join("kurung.png"));
    draw_open_files(&project, &dir.join("terbuka.png"));
    draw_tree(&dir.join("tree.png"));
    // Kecocokan pertama `dict` ada di kolom 42, di luar halaman selebar 368 px.
    for ((width, height), query) in SIZES.into_iter().zip(["dict", "invoice", "invoice"]) {
        let out = dir.join(format!("cari-{width}x{height}.png"));
        let window_size = size(px(width.into()), px(height.into()));
        draw_search(&project, query, window_size, &out);
    }
    for (width, height) in [SIZES[1], SIZES[0]] {
        let out = dir.join(format!("pemberitahuan-{width}x{height}.png"));
        let window_size = size(px(width.into()), px(height.into()));
        draw_notices(&project, window_size, &out);
    }
    for (width, height) in [SIZES[1], SIZES[0]] {
        let window_size = size(px(width.into()), px(height.into()));
        for (name, project) in [("tanpa-folder", None), ("tanpa-file", Some(&*project))] {
            let out = dir.join(format!("{name}-{width}x{height}.png"));
            draw_empty(project, window_size, &out);
        }
    }
    for ((width, height), query, name) in [
        (SIZES[1], "", "palet-terakhir"),
        (SIZES[1], "order", "palet-cari"),
        (SIZES[1], ":16:5", "palet-baris"),
        (SIZES[0], "o", "palet-cari"),
    ] {
        let out = dir.join(format!("{name}-{width}x{height}.png"));
        let window_size = size(px(width.into()), px(height.into()));
        draw_palette(&project, query, window_size, &out);
    }
    for ((width, height), query, replace) in [
        (SIZES[0], "tidakada", false),
        (SIZES[0], "items", true),
        (SIZES[1], "items", false),
        (SIZES[1], "request)", true),
    ] {
        let name = if replace { "ganti" } else { "cari-di-file" };
        let out = dir.join(format!("{name}-{width}x{height}.png"));
        let window_size = size(px(width.into()), px(height.into()));
        draw_find(&project, query, replace, window_size, &out);
    }
}

/// Urutannya sama dengan `main`, tetapi dengan setelan bawaan supaya gambarnya
/// tidak bergantung pada config user.
pub(crate) fn start_app(settings: &Settings) -> (HeadlessAppContext, KilatThemeData) {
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
        crate::find_bar::bind_keys(cx);
        crate::keymap::bind(&Keymap::default(), cx);
    });
    (cx, theme)
}

/// Buka window utama di `project`.
pub(crate) fn open_window(
    project: &Path,
    settings: Settings,
    cx: &mut HeadlessAppContext,
) -> (AnyWindowHandle, Entity<KilatWindow>) {
    let workspace = Workspace::open(project, true).unwrap();
    open_workspace(Some(workspace), settings, cx)
}

fn open_workspace(
    workspace: Option<Workspace>,
    settings: Settings,
    cx: &mut HeadlessAppContext,
) -> (AnyWindowHandle, Entity<KilatWindow>) {
    let opened = cx.update(|cx| {
        let init = MainWindowInit {
            workspace,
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
    opened
}

/// Buka window utama dengan `FOLDERS` terbuka di tree dan `FILES` di daftar
/// Terbuka.
pub(crate) fn open_project(
    project: &Path,
    settings: Settings,
    cx: &mut HeadlessAppContext,
) -> (AnyWindowHandle, Entity<KilatWindow>) {
    let (window, view) = open_window(project, settings, cx);
    let project = Workspace::open(project, true).unwrap().root().to_path_buf();
    for folder in FOLDERS {
        cx.update(|cx| {
            let tree = view.read(cx).file_tree.clone();
            tree.update(cx, |tree, cx| tree.click(&project.join(folder), cx));
        });
        cx.run_until_parked();
    }
    // Satu per satu: kalau dibuka sekaligus, urutan dan file aktifnya mengikuti
    // urutan selesai dimuat.
    for file in FILES {
        open_file(project.join(file), window, &view, cx);
    }
    (window, view)
}

pub(crate) fn open_file(
    file: PathBuf,
    window: AnyWindowHandle,
    view: &Entity<KilatWindow>,
    cx: &mut HeadlessAppContext,
) {
    cx.update_window(window, |_, window, cx| {
        view.update(cx, |view, cx| view.open_files(vec![file], window, cx))
    })
    .unwrap();
    cx.run_until_parked();
}

/// Ubah ukuran window; hasilnya ukuran gambarnya.
pub(crate) fn resize(
    window: AnyWindowHandle,
    window_size: Size<Pixels>,
    cx: &mut HeadlessAppContext,
) -> Size<DevicePixels> {
    let device_size = cx
        .update_window(window, |_, window, cx| {
            window.resize(window_size);
            window.bounds_changed(cx);
            window_size.to_device_pixels(window.scale_factor())
        })
        .unwrap();
    cx.run_until_parked();
    device_size
}

/// Tanpa sidebar, file aktifnya juga belum disimpan.
fn draw_main_window(project: &Path, window_size: Size<Pixels>, sidebar: bool, out: &Path) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let (window, _) = open_project(project, settings, &mut cx);
    if !sidebar {
        cx.update_window(window, |_, window, cx| {
            window.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx);
            window.dispatch_action(Box::new(ToggleSidebar), cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    let device_size = resize(window, window_size, &mut cx);
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();
    assert_eq!(
        image.dimensions(),
        (device_size.width.0 as u32, device_size.height.0 as u32)
    );
    // Latar dan sidebar membuktikan window tergambar; warna lain membuktikan
    // tulisan redup, garis indentasi, nomor baris, dan highlight memakai warna
    // tema.
    let mut colors = vec![
        theme.colors.background,
        theme.colors.sidebar,
        theme.colors.muted,
        theme.colors.accent,
        theme.colors.gutter,
        theme.colors.gutter_active,
        theme.color(Scope::Keyword),
    ];
    if sidebar {
        colors.push(theme.colors.guide);
    }
    for color in colors {
        let expected = [color.r, color.g, color.b, 255];
        assert!(
            image.pixels().any(|pixel| pixel.0 == expected),
            "{color} tidak ada di {}",
            out.display()
        );
    }
}

/// Kode TypeScript di editor. Token kurungnya juga berwarna, tidak seperti di
/// PHP yang ada di gambar lain, jadi di sini terlihat mana yang menang (T32).
fn draw_brackets(project: &Path, out: &Path) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let (window, view) = open_project(project, settings, &mut cx);
    let project = Workspace::open(project, true).unwrap();
    open_file(project.root().join(FILES[2]), window, &view, &mut cx);
    resize(window, size(px(1280.), px(800.)), &mut cx);
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();
    for depth in 0..3 {
        let color = theme.bracket_color(depth);
        let expected = [color.r, color.g, color.b, 255];
        assert!(
            image.pixels().any(|pixel| pixel.0 == expected),
            "{color} tidak ada di {}",
            out.display()
        );
    }
}

/// Setiap jenis baris di daftar Terbuka: nama kembar, disorot mouse, belum
/// disimpan, dan preview yang aktif.
fn draw_open_files(project: &Path, out: &Path) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let (window, view) = open_project(project, settings, &mut cx);
    cx.update_window(window, |_, window, cx| {
        window.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx)
    })
    .unwrap();
    cx.run_until_parked();
    let project = Workspace::open(project, true).unwrap().root().to_path_buf();
    let twin = project.join("resources/views/ticket/index.blade.php");
    open_file(twin, window, &view, &mut cx);
    let preview = project.join("app/Http/Controllers/AssetController.php");
    cx.update(|cx| {
        let tree = view.read(cx).file_tree.clone();
        tree.update(cx, |tree, cx| tree.click(&preview, cx));
    });
    cx.run_until_parked();
    resize(window, size(px(640.), px(600.)), &mut cx);
    // Kolom di antara tepi baris dan tandanya, untuk membaca warna latar baris.
    let column = 29;
    let first = {
        let image = cx.capture_screenshot(window).unwrap();
        let background = theme.colors.background;
        let is_active = |y: &u32| {
            image.get_pixel(column, *y).0 == [background.r, background.g, background.b, 255]
        };
        let active: Vec<_> = (0..image.height()).filter(is_active).collect();
        assert_eq!(active.len(), 56, "baris aktif sewarna halaman");
        // Baris aktif adalah baris keenam.
        active[0] - 5 * 56
    };
    // Baris kedua disorot.
    cx.update_window(window, |_, window, cx| {
        let hover = MouseMoveEvent {
            position: point(px(100.), px((first / 2 + 28 + 14) as f32)),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::MouseMove(hover), cx);
    })
    .unwrap();
    cx.run_until_parked();
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();
    for (row, x, expected, what) in [
        (0, column, theme.colors.sidebar, "latar baris biasa"),
        (
            1,
            column,
            theme.colors.row_hover,
            "latar baris yang disorot",
        ),
        (5, column, theme.colors.background, "latar baris aktif"),
        (5, 50, theme.colors.accent, "kotak tanda baris aktif"),
    ] {
        // 5 px dari atas baris: di dalam kotak tanda, di atas hurufnya.
        let pixel = image.get_pixel(x, first + row * 56 + 10).0;
        let expected = [expected.r, expected.g, expected.b, 255];
        assert_eq!(pixel, expected, "{what}");
    }
}

fn type_text(text: &'static str, window: AnyWindowHandle, cx: &mut HeadlessAppContext) {
    cx.update_window(window, |_, window, cx| {
        for ix in 0..text.len() {
            let keystroke = Keystroke::parse(&text[ix..=ix]).unwrap();
            window.dispatch_keystroke(keystroke, cx);
        }
    })
    .unwrap();
    cx.run_until_parked();
}

/// Kolom cari di file, dengan hasil pertama yang aktif. Bersama kolom gantinya,
/// pilihan "Case-sensitive" juga menyala.
fn draw_find(
    project: &Path,
    query: &'static str,
    replace: bool,
    window_size: Size<Pixels>,
    out: &Path,
) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let (window, view) = open_project(project, settings, &mut cx);
    resize(window, window_size, &mut cx);
    // Hasilnya dicari dengan tema lain, lalu temanya diganti.
    let mut other = theme.clone();
    other.colors.accent = theme.colors.error;
    other.colors.match_background = theme.colors.error;
    cx.update(|cx| theme::apply(&other, cx));
    let action: Box<dyn Action> = match replace {
        true => Box::new(FindReplace),
        false => Box::new(Find),
    };
    cx.update_window(window, |_, window, cx| window.dispatch_action(action, cx))
        .unwrap();
    type_text(query, window, &mut cx);
    for key in ["cmd-alt-c", "enter"] {
        if replace || key == "enter" {
            cx.update_window(window, |_, window, cx| {
                window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
            })
            .unwrap();
            cx.run_until_parked();
        }
    }
    cx.update(|cx| {
        theme::apply(&theme, cx);
        let pane = view.read(cx).editor_pane.clone();
        pane.update(cx, |pane, cx| pane.refresh_theme(cx));
    });
    cx.run_until_parked();
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();
    // Pilihan yang menyala ada di kiri 600 px. Tombol ganti ada di kanannya atau
    // di baris kedua.
    let raised = theme.colors.raised;
    let raised = [raised.r, raised.g, raised.b, 255];
    let is_option = |x: u32, y: u32| x < 2 * 600 && y < 2 * 44;
    for option in [true, false] {
        let mut bar = image.enumerate_pixels().filter(|(_, y, _)| *y < 2 * 82);
        let raised = bar.any(|(x, y, pixel)| is_option(x, y) == option && pixel.0 == raised);
        assert_eq!(raised, replace, "latar tombol di {}", out.display());
    }

    let results: Vec<_> = cx.update(|cx| {
        let pane = view.read(cx).editor_pane.read(cx);
        let backend = &pane.active_document().unwrap().backend;
        let text = backend.text(cx);
        let state = backend.state().read(cx);
        let bounds =
            |(start, found): (usize, &str)| state.range_to_bounds(&(start..start + found.len()));
        text.match_indices(query).filter_map(bounds).collect()
    });
    // Di dalam hasil hanya ada dua warna dan campurannya, tanpa warna sintaks dan
    // kurung.
    for (ix, bounds) in results.into_iter().enumerate() {
        if bounds.bottom() > window_size.height {
            break;
        }
        let (background, text) = match ix {
            0 => (theme.colors.accent, theme.on_accent()),
            _ => (theme.colors.match_background, theme.colors.match_text),
        };
        let bounds = bounds.scale(2.);
        let (left, right) = (bounds.left().0 as u32 + 1, bounds.right().0 as u32 - 1);
        let (top, bottom) = (bounds.top().0 as u32 + 1, bounds.bottom().0 as u32 - 1);
        let pixels = (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y)));
        let pixels: Vec<_> = pixels.map(|(x, y)| image.get_pixel(x, y).0).collect();
        for color in [background, text] {
            let expected = [color.r, color.g, color.b, 255];
            assert!(
                pixels.contains(&expected),
                "{color} tidak ada di hasil {ix}"
            );
        }
        for pixel in pixels {
            assert!(
                is_mixed_from(pixel, background, text),
                "{pixel:?} di hasil {ix}"
            );
        }
    }
}

/// Pemberitahuan di bawah kode; di window kecil juga pesan gagal buka.
fn draw_notices(project: &Path, window_size: Size<Pixels>, out: &Path) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let (window, view) = open_project(project, settings, &mut cx);
    resize(window, window_size, &mut cx);
    let small = window_size.width < px(1000.);
    let error = small.then(|| "tidak bisa membuka gambar.png: bukan teks UTF-8".to_string());
    cx.update(|cx| {
        let pane = view.read(cx).editor_pane.clone();
        pane.update(cx, |pane, cx| pane.show_notices(error, cx));
    });
    cx.run_until_parked();
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();
    let shown = |color: Rgba| {
        let color = [color.r, color.g, color.b, 255];
        image.pixels().any(|pixel| pixel.0 == color)
    };
    for color in [theme.colors.raised, theme.colors.warning] {
        assert!(shown(color), "{color} tidak ada di {}", out.display());
    }
    let is = |x, y, color: Rgba| image.get_pixel(x, y).0 == [color.r, color.g, color.b, 255];
    // Tombolnya tidak keluar dari pemberitahuan, yang berjarak 20 px dari tepi.
    let bottom = image.height() - 2 * 100..image.height();
    for (x, y) in bottom.flat_map(|y| (image.width() - 38..image.width()).map(move |x| (x, y))) {
        assert!(
            is(x, y, theme.colors.background),
            "({x}, {y}) di {}",
            out.display()
        );
    }
    // Di window lebar setiap pemberitahuan cukup satu baris setinggi 44 px.
    if !small {
        let page = 2 * 273..image.width();
        let last = image.height() - 2 * 38;
        let left = page.clone().find(|x| is(*x, last, theme.colors.raised));
        let left = left.unwrap();
        // 50 px dari tepi kiri halaman, yang bergaris pembatas 1 px.
        let margin = left - 2 * 272;
        assert!(
            (100..=102).contains(&margin),
            "{margin} di {}",
            out.display()
        );
        let rows = (0..image.height()).filter(|y| is(left + 2 * 8, *y, theme.colors.raised));
        let rows = rows.count();
        assert!((170..=176).contains(&rows), "{rows} di {}", out.display());
    }
}

/// Halaman kosong tanpa folder, atau di `project` sesudah satu-satunya file yang
/// terbuka ditutup.
fn draw_empty(project: Option<&Path>, window_size: Size<Pixels>, out: &Path) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let workspace = project.map(|project| Workspace::open(project, true).unwrap());
    let file = workspace.as_ref().map(|ws| ws.root().join(FILES[3]));
    let (window, view) = open_workspace(workspace, settings, &mut cx);
    if let Some(file) = file {
        open_file(file, window, &view, &mut cx);
        cx.update_window(window, |_, window, cx| {
            window.dispatch_action(Box::new(CloseTab), cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    resize(window, window_size, &mut cx);
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();
    let is = |x, y, color: Rgba| image.get_pixel(x, y).0 == [color.r, color.g, color.b, 255];
    // Kotak petir 52 px dan tombol 36 px, 64 px dari tepi kiri halaman. Di
    // sebelah kiri isinya, 13 px dari tepi, warnanya utuh.
    let (page, boxes, top) = match project {
        None => (0, 2 * (52 + 36), 2 * 302),
        Some(_) => (272, 2 * 36, 2 * 427),
    };
    let rows = (0..image.height()).filter(|y| is(2 * (page + 64 + 13), *y, theme.colors.accent));
    let rows: Vec<_> = rows.collect();
    assert_eq!(rows.len(), boxes, "{}", out.display());
    if page == 0 {
        // Petirnya di tengah kotak.
        let (x, y) = (2 * (64 + 26), rows[0] + 2 * 26);
        assert!(is(x, y, theme.on_accent()), "petir di {}", out.display());
    }
    // Tempatnya di mockup.
    if window_size.width > px(1000.) {
        assert!(
            rows[0].abs_diff(top) <= 2,
            "{} di {}",
            rows[0],
            out.display()
        );
    }
    // Isinya tidak sampai ke tepi kanan, dan tanpa folder tidak ada sisa sidebar
    // di tepi kiri.
    let right = image.width() - 38..image.width();
    let left = 0..if page == 0 { 2 * 60 } else { 0 };
    for (x, y) in left
        .chain(right)
        .flat_map(|x| (0..image.height()).map(move |y| (x, y)))
    {
        assert!(
            is(x, y, theme.colors.background),
            "({x}, {y}) di {}",
            out.display()
        );
    }
}

/// Palet Cari file untuk `query`, di atas window dengan beberapa file terbuka.
fn draw_palette(project: &Path, query: &'static str, window_size: Size<Pixels>, out: &Path) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let (window, _) = open_project(project, settings, &mut cx);
    resize(window, window_size, &mut cx);
    cx.update_window(window, |_, window, cx| {
        window.dispatch_action(Box::new(QuickOpenFile), cx);
    })
    .unwrap();
    cx.run_until_parked();
    type_text(query, window, &mut cx);
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();

    let count = |color: Rgba, x: u32| {
        let color = [color.r, color.g, color.b, 255];
        let mut column = 2 * 56..image.height();
        column
            .by_ref()
            .filter(|y| image.get_pixel(x, *y).0 == color)
            .count()
    };
    // Satu baris terpilih setinggi 32 px berlatar `raised` (ditambah garis di
    // bawah kolom dan di atas petunjuk), dengan tanda yang menyala.
    let left = (image.width() - 2 * 640.min(image.width() / 2 - 24)) / 2;
    let selected = count(theme.colors.raised, left + 2 * 44);
    assert!(
        (64..=68).contains(&selected),
        "{selected} di {}",
        out.display()
    );
    let mark = count(theme.colors.accent, left + 2 * 22);
    assert!(mark >= 30, "tanda terpilih {mark} di {}", out.display());
    // Halaman di belakangnya redup.
    let sidebar = image.get_pixel(4, image.height() - 4).0;
    assert!(sidebar[0] < theme.colors.sidebar.r, "{sidebar:?}");
}

/// `pixel` ada di garis lurus antara kedua warna.
fn is_mixed_from(pixel: [u8; 4], from: Rgba, to: Rgba) -> bool {
    let [r, g, b, _] = pixel.map(f32::from);
    let [from_r, from_g, from_b] = [from.r, from.g, from.b].map(f32::from);
    let [to_r, to_g, to_b] = [to.r, to.g, to.b].map(f32::from);
    let part = (g - from_g) / (to_g - from_g);
    let close = |value: f32, from: f32, to: f32| (from + part * (to - from) - value).abs() < 4.;
    close(r, from_r, to_r) && close(b, from_b, to_b)
}

/// Halaman pencarian untuk `query`, dengan hasil pertama terpilih.
fn draw_search(project: &Path, query: &'static str, window_size: Size<Pixels>, out: &Path) {
    let settings = Settings::default();
    let (mut cx, theme) = start_app(&settings);
    let (window, _) = open_project(project, settings, &mut cx);
    resize(window, window_size, &mut cx);
    cx.update_window(window, |_, window, cx| {
        window.dispatch_action(Box::new(FindInProject), cx);
    })
    .unwrap();
    cx.run_until_parked();
    type_text(query, window, &mut cx);
    cx.advance_clock(Duration::from_millis(300));
    cx.run_until_parked();
    let image = cx.capture_screenshot(window).unwrap();
    image.save(out).unwrap();

    let is = |x, y, color: Rgba| image.get_pixel(x, y).0 == [color.r, color.g, color.b, 255];
    // Baris terpilih memenuhi lebar halaman, dan kecocokannya terlihat.
    let edge = image.width() - 10;
    let selected: Vec<_> = (0..image.height())
        .filter(|y| is(edge, *y, theme.colors.line_highlight))
        .collect();
    assert_eq!(
        selected.len(),
        2 * 21,
        "tinggi baris terpilih di {}",
        out.display()
    );
    let page = 273 * 2..image.width();
    let match_shown = selected
        .iter()
        .any(|y| page.clone().any(|x| is(x, *y, theme.colors.accent)));
    assert!(match_shown, "kecocokan tidak terlihat di {}", out.display());
    // Kodenya berwarna. Tanda bahasa di judul file, yang ada di sebelah kirinya,
    // juga memakai warna token.
    let code = page.start + 2 * 40..page.end;
    let colors = [
        theme.color(Scope::Operator),
        theme.bracket_color(0),
        theme.colors.match_text,
    ];
    for color in colors {
        let shown = (88..image.height()).any(|y| code.clone().any(|x| is(x, y, color)));
        assert!(shown, "{color} tidak ada di hasil {}", out.display());
    }
    // Yang menyala di sidebar adalah "Cari di project", bukan file aktif, yang
    // ada di baris keempat daftar Terbuka.
    let active_file = 44 + 2 * 28 + 40 + 3 * 28;
    for (row, expected, what) in [
        (44 + 28, theme.colors.background, "Cari di project"),
        (active_file, theme.colors.sidebar, "file aktif"),
    ] {
        assert!(is(29, 2 * row + 10, expected), "latar baris {what}");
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
