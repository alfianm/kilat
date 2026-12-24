//! Baris atas window, menggantikan title bar dan status bar. Di atas sidebar:
//! tombol window, nama folder, dan tombol sidebar. Di atas kode: file aktif,
//! posisi kursor, dan bahasanya, atau kolom cari dari `find_bar`. Isi baris atas
//! halaman Cari di project ada di `project_search`.

use std::{path::Path, sync::Arc};

use gpui_kit::component::{
    ActiveTheme as _, IconName, Selectable as _, TitleBar,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
    input::{Input, InputState},
    tooltip::Tooltip,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_editor::EditorBackend as _;
use kilat_theme::Rgba;
use kilat_workspace::Workspace;

use crate::{
    GoToLine, ToggleSidebar,
    editor_pane::{Document, display_path},
    language_mark::language_mark,
    theme::{self, hsla},
};

const HEIGHT: f32 = 44.;
/// Tepi kiri isi sidebar, juga tepi kiri tombol tutup window.
const LEFT: f32 = 16.;
const WINDOW_BUTTON_SIZE: f32 = 14.;
/// Tepi kanan tombol perbesar: tiga tombol dengan dua jarak 9 px.
const WINDOW_BUTTONS_END: f32 = LEFT + 3. * WINDOW_BUTTON_SIZE + 2. * 9.;

/// Letak tombol window macOS, di tengah tinggi baris atas.
pub fn window_buttons_position() -> Point<Pixels> {
    point(px(LEFT), px((HEIGHT - WINDOW_BUTTON_SIZE) / 2.))
}

/// Keterangan file aktif.
#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    pub mark: &'static str,
    pub name: String,
    pub preview: bool,
    pub dirty: bool,
    pub folder: String,
    pub position: String,
    pub language: String,
}

impl Page {
    pub fn new(doc: &Document, root: Option<&Path>, cx: &App) -> Self {
        let folder = display_path(&doc.path, root).parent();
        let cursor = doc.backend.cursor(cx);
        let mut language = doc.language.language().display_name.to_string();
        if doc.backend_read_only(cx) {
            language.push_str(", hanya baca");
        }
        Self {
            mark: language_mark(doc.language, &theme::active(cx)).text,
            name: doc.title(),
            preview: doc.preview,
            dirty: doc.dirty,
            folder: folder.map_or_else(String::new, |folder| folder.display().to_string()),
            position: format!("Baris {}, kolom {}", cursor.line + 1, cursor.column + 1),
            language,
        }
    }
}

/// Tombol buka/tutup sidebar (sama dengan Cmd+B).
pub fn sidebar_toggle(
    sidebar_open: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Button {
    let label = if sidebar_open {
        "Sembunyikan sidebar"
    } else {
        "Tampilkan sidebar"
    };
    button("sidebar-toggle", cx)
        .size(px(28.))
        .icon(IconName::PanelLeft)
        .accessibility_label(label)
        .tooltip_with_action(label, &ToggleSidebar, None)
        .debug_selector(|| "sidebar-toggle".into())
        .on_click(on_click)
}

pub fn sidebar_bar(
    workspace: Option<&Workspace>,
    toggle: Button,
    window: &mut Window,
    cx: &mut App,
) -> TitleBar {
    let colors = &theme::active(cx).colors;
    // Di layar penuh macOS menyembunyikan tombol window.
    let left = if window.is_fullscreen() {
        LEFT
    } else {
        WINDOW_BUTTONS_END + 16.
    };
    let folder = div()
        .id("folder-name")
        .debug_selector(|| "folder-name".into())
        .flex_1()
        .min_w_0()
        .truncate()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(hsla(colors.strong))
        .when_some(workspace, |folder, workspace| {
            let path = workspace.root().display().to_string();
            folder
                .child(workspace.name())
                .tooltip(move |window, cx| Tooltip::new(path.clone()).build(window, cx))
        });
    let content = h_flex()
        .pl(px(left))
        .pr_2()
        .gap_2()
        .child(folder)
        .child(clickable(toggle, window, cx));
    bar(content, colors.sidebar)
}

/// Awal baris atas halaman: `mark` di dalam kotak berwarna aksen. `toggle` hanya
/// diisi saat sidebar disembunyikan: tombol window dan tombol sidebar pindah ke
/// sini.
pub fn page_start(
    mark: Option<impl IntoElement>,
    toggle: Option<Button>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = theme::active(cx);
    let (mark_column, mark_gap) = if toggle.is_some() {
        (30., 10.)
    } else {
        (44., 20.)
    };
    let left = if window.is_fullscreen() {
        8.
    } else {
        WINDOW_BUTTONS_END + 14.
    };
    h_flex()
        .flex_none()
        .h(px(HEIGHT))
        .when_some(toggle, |start, toggle| {
            start.pl(px(left)).child(clickable(toggle, window, cx))
        })
        .when_some(mark, |start, mark| {
            let mark = div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(22.))
                .rounded_md()
                .bg(hsla(theme.colors.accent))
                .text_color(hsla(theme.on_accent()))
                .child(mark);
            start.child(
                h_flex()
                    .flex_none()
                    .justify_end()
                    .w(px(mark_column))
                    .mr(px(mark_gap))
                    .child(mark),
            )
        })
}

/// Baris atas file aktif. `find` menggantikan keterangan filenya.
pub fn page_bar(
    page: Option<Page>,
    find: Option<Stateful<Div>>,
    toggle: Option<Button>,
    go_to_line: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> TitleBar {
    let colors = &theme::active(cx).colors;
    let mark = page.as_ref().map(|page| {
        div()
            .font_family(cx.theme().mono_font_family.clone())
            .font_weight(FontWeight::BOLD)
            .text_size(px(13.))
            .child(page.mark)
    });
    let start = page_start(mark, toggle, window, cx);
    if let Some(find) = find {
        let content = h_flex().items_start().pr_3().child(start).child(find);
        return growing_bar(content, colors.background, window);
    }
    let content = h_flex()
        .pr_5()
        .child(start)
        .when_some(page, |content, page| {
            let path = Path::new(&page.folder).join(&page.name);
            let path = path.display().to_string();
            content
                .child(
                    div()
                        .id("page-name")
                        .debug_selector(|| "page-name".into())
                        .min_w_0()
                        .truncate()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hsla(colors.strong))
                        .when(page.preview, |name| name.italic())
                        // Di window sempit foldernya tidak muat.
                        .tooltip(move |window, cx| Tooltip::new(path.clone()).build(window, cx))
                        .child(page.name),
                )
                .when(page.dirty, |content| {
                    content.child(
                        div()
                            .id("page-dirty")
                            .debug_selector(|| "page-dirty".into())
                            .flex_none()
                            .ml(px(9.))
                            .size_2()
                            .rounded_full()
                            .bg(hsla(colors.strong))
                            .tooltip(|window, cx| Tooltip::new("Belum disimpan").build(window, cx)),
                    )
                })
                .child(
                    div()
                        .debug_selector(|| "page-folder".into())
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .mt_px()
                        .ml(px(10.))
                        .mr_5()
                        .text_size(px(13.))
                        .text_color(hsla(colors.muted))
                        .child(page.folder),
                )
                .child(page_details(
                    page.position,
                    page.language,
                    go_to_line,
                    window,
                    cx,
                ))
        });
    bar(content, colors.background)
}

/// Angka selebar sama, supaya teksnya tidak bergeser saat angkanya berubah.
pub fn tabular() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

/// Posisi kursor dan bahasa. Yang tidak muat turun ke baris kedua, yang tidak
/// terlihat: bahasa dulu, lalu posisi, baru sesudahnya nama file terpotong.
fn page_details(
    position: String,
    language: String,
    go_to_line: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    const HEIGHT: f32 = 26.;
    div()
        .debug_selector(|| "page-details".into())
        .flex()
        .flex_wrap()
        .justify_end()
        .flex_shrink(9999.)
        .min_w_0()
        .h(px(HEIGHT))
        .overflow_hidden()
        .text_size(px(13.))
        .line_height(px(HEIGHT))
        .text_color(cx.theme().muted_foreground)
        // Menempati baris pertama, supaya posisi pun bisa turun.
        .child(div().w_0().h(px(HEIGHT)))
        .child(clickable(
            button("cursor-position", cx)
                .h(px(HEIGHT))
                .px_2()
                .accessibility_label(position.clone())
                .tooltip_with_action("Ke baris", &GoToLine, None)
                .child(
                    div()
                        .debug_selector(|| position.clone())
                        .text_size(px(13.))
                        .font_features(tabular())
                        .child(position),
                )
                .on_click(go_to_line),
            window,
            cx,
        ))
        .child(
            div()
                .debug_selector(|| "page-language".into())
                .flex_none()
                .ml(px(6.))
                .whitespace_nowrap()
                .child(language),
        )
}

/// [`TitleBar`] menangani geser window dan klik ganda. Isinya `absolute` supaya
/// tidak ikut jarak bawaannya dan nama yang panjang bisa terpotong.
fn bar(content: Div, background: Rgba) -> TitleBar {
    empty_bar(background)
        .h(px(HEIGHT))
        .child(content.absolute().inset_0())
}

/// Seperti [`bar`], tetapi menjadi lebih tinggi kalau isinya tidak muat sebaris.
pub fn growing_bar(content: Div, background: Rgba, window: &Window) -> TitleBar {
    // Jarak kiri yang ditambahkan `TitleBar` di layar penuh.
    let inset = if window.is_fullscreen() { 0.75 } else { 0. };
    empty_bar(background).h_auto().min_h(px(HEIGHT)).child(
        // Lebar dasar nol dan `overflow_hidden` membuat isinya mengikuti
        // lebar window. Tanpa itu `TitleBar` selebar isinya.
        content
            .flex_1()
            .flex_basis(px(0.))
            .overflow_hidden()
            .ml(rems(-inset)),
    )
}

fn empty_bar(background: Rgba) -> TitleBar {
    TitleBar::new().pl_0().border_b_0().bg(hsla(background))
}

/// Tombol tanpa latar. Warna sorotnya tidak memakai `ghost`, yang hampir tidak
/// terlihat di atas latar kode.
pub fn button(id: &'static str, cx: &App) -> Button {
    let hover = hsla(theme::active(cx).colors.guide);
    Button::new(id).custom(
        ButtonCustomVariant::new(cx)
            .foreground(cx.theme().muted_foreground)
            .hover(hover)
            .active(hover),
    )
}

/// Kolom isian setinggi 32 px; `focused` memberinya bingkai aksen.
pub fn field(input: &Entity<InputState>, focused: bool, cx: &App) -> Div {
    let colors = &theme::active(cx).colors;
    let border = if focused {
        colors.accent
    } else {
        colors.field_border
    };
    h_flex()
        .min_w_0()
        .h_8()
        .px(px(10.))
        .rounded_lg()
        .border_1()
        .border_color(hsla(border))
        .bg(hsla(colors.sidebar))
        .text_color(hsla(colors.strong))
        // Menggeser mouse di sini memilih teks, bukan memindahkan window. Klik di
        // tepinya, di luar `Input`, juga memindahkan fokus ke kolom ini.
        .on_mouse_down(MouseButton::Left, {
            let focus = input.focus_handle(cx);
            move |_, window, cx| {
                cx.stop_propagation();
                if !window.default_prevented() {
                    window.focus(&focus, cx);
                }
            }
        })
        .child(Input::new(input).appearance(false).h_6().px_0())
}

/// Pilihan pencarian di dalam kolom isian.
pub fn option_button(id: &'static str, label: &'static str, on: bool, cx: &App) -> Button {
    let colors = &theme::active(cx).colors;
    let (background, foreground) = if on {
        (colors.raised, hsla(colors.strong))
    } else {
        (colors.guide, cx.theme().foreground)
    };
    let background = hsla(background);
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .foreground(foreground)
                .hover(background)
                .active(background),
        )
        // Tombol yang terpilih memakai warna `active`. `color` hanya digambar 20%.
        .selected(on)
        .flex_none()
        .p_0()
        .w(px(26.))
        .h_6()
        .rounded(px(5.))
        .toggled(on)
        .accessibility_label(label)
        .tooltip(label)
        .debug_selector(|| id.into())
}

/// Mouse down tidak diteruskan ke [`TitleBar`]: menekan tombol tidak menggeser
/// window, dan klik ganda tidak memperbesarnya.
///
/// Klik ganda dihitung sekali. Sesudah klik pertama tombolnya pindah atau
/// tertutup dialog, jadi klik berikutnya akan mengenai yang lain.
pub fn clickable(button: Button, window: &mut Window, cx: &mut App) -> Div {
    // Dipakai bersama semua tombol: apakah klik terakhir dimulai di salah satunya.
    let pressed = window.use_keyed_state("top-bar-pressed", cx, |_, _| false);
    let press = pressed.clone();
    let ignore_repeats = canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if !phase.capture() {
                    return;
                }
                if event.click_count > 1 && *pressed.read(cx) {
                    cx.stop_propagation();
                } else {
                    pressed.update(cx, |pressed, _| *pressed = false);
                }
            });
        },
    );
    div()
        .flex_none()
        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
            press.update(cx, |pressed, _| *pressed = true);
            cx.stop_propagation();
        })
        .child(ignore_repeats.absolute())
        .child(button)
}
