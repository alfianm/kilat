//! Halaman saat tidak ada file yang terbuka.

use gpui_kit::component::{
    ActiveTheme as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
    kbd::Kbd,
    v_flex,
};
use gpui_kit::*;

use super::EditorPane;
use crate::{
    OpenFolder, QuickOpenFile, ReopenClosedTab, assets,
    theme::{self, hsla},
};

const NO_FOLDER: &str = "Buka folder untuk mulai";
const NO_FILE: &str = "Belum ada file yang terbuka";
const OPEN_EXAMPLE: &str = "open -a Kilat ~/projects/nama-folder";

impl EditorPane {
    pub(super) fn render_empty(&self, window: &Window, cx: &Context<Self>) -> Stateful<Div> {
        let page = div()
            .id("empty-page")
            .debug_selector(|| "empty-page".into())
            .flex_1()
            .min_h_0();
        // Teksnya berkedip kalau ditampilkan sebelum file yang dibuka bersama
        // Kilat selesai dimuat.
        if self.is_loading() {
            return page;
        }
        // Di tengah sisa tinggi; kalau tidak muat, digulir dari atas.
        let content = v_flex().my_auto().gap(px(14.));
        let body = v_flex()
            .flex_grow_1()
            .flex_shrink_0()
            // Sejajar dengan nama file di baris atas.
            .pl(px(64.))
            .pr_5()
            .pt_4();
        let body = if self.has_folder {
            let content = content
                .child(title(NO_FILE, cx))
                .child(search_hint(window))
                .children(self.can_reopen.then(|| {
                    let reopen = cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.reopen_closed(window, cx);
                        this.closed_by_click();
                    });
                    let label = "Buka lagi file yang ditutup";
                    main_button("reopen-closed", label, &ReopenClosedTab, reopen, window, cx)
                }));
            body.pb(px(60.)).child(content)
        } else {
            let open = cx.listener(|this, _: &ClickEvent, window, cx| {
                window.dispatch_action(Box::new(OpenFolder), cx);
                this.closed_by_click();
            });
            let label = "Buka folder atau file…";
            let content = content
                .child(bolt(cx))
                .child(title(NO_FOLDER, cx))
                .child(open_example(cx))
                .child(main_button(
                    "open-folder",
                    label,
                    &OpenFolder,
                    open,
                    window,
                    cx,
                ));
            body.child(content).child(version(cx))
        };
        page.flex().flex_col().overflow_y_scroll().child(body)
    }
}

/// Petir Kilat, menyala seperti tanda file aktif.
fn bolt(cx: &App) -> Div {
    let theme = theme::active(cx);
    let icon = svg()
        .path(assets::BOLT)
        .size(px(38.))
        .text_color(hsla(theme.on_accent()));
    h_flex()
        .debug_selector(|| "kilat-bolt".into())
        .flex_none()
        .justify_center()
        .size(px(52.))
        .mb(px(6.))
        .rounded(px(13.))
        .bg(hsla(theme.colors.accent))
        .child(icon)
}

fn title(text: &'static str, cx: &App) -> Div {
    div()
        .debug_selector(|| text.into())
        .text_size(px(28.))
        .line_height(px(34.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(hsla(theme::active(cx).colors.strong))
        .child(text)
}

fn line() -> Div {
    div().text_sm().line_height(px(21.))
}

fn search_hint(window: &Window) -> Div {
    let hint = match window.highest_precedence_binding_for_action(&QuickOpenFile) {
        Some(binding) => {
            let keys = binding.keystrokes().iter();
            let keys: Vec<_> = keys.map(|key| Kbd::format(key.as_keystroke())).collect();
            let keys = keys.join(" ");
            format!("Tekan {keys} untuk mencari file, atau pilih dari daftar file.")
        }
        // Pintasannya bisa dihapus lewat `keymap.toml`.
        None => "Pilih dari daftar file.".into(),
    };
    line().debug_selector(|| hint.clone()).child(hint.clone())
}

fn open_example(cx: &App) -> Div {
    let command = div()
        .debug_selector(|| OPEN_EXAMPLE.into())
        // Sebaris dengan huruf di kirinya, yang lebih besar.
        .relative()
        .top(px(1.))
        .font_family(cx.theme().mono_font_family.clone())
        .text_size(px(13.))
        .text_color(hsla(theme::active(cx).colors.strong))
        .child(OPEN_EXAMPLE);
    line()
        .flex()
        .flex_wrap()
        .gap_x_1()
        .child("Dari terminal:")
        .child(command)
}

fn main_button(
    id: &'static str,
    label: &'static str,
    action: &dyn Action,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    window: &Window,
    cx: &App,
) -> Div {
    let theme = theme::active(cx);
    let (accent, text) = (hsla(theme.colors.accent), hsla(theme.on_accent()));
    let hover = accent.blend(text.opacity(0.1));
    let style = ButtonCustomVariant::new(cx).foreground(text);
    let shortcut = Kbd::binding_for_action(action, None, window).map(|keys| {
        // Menambah jarak bawaan tombol, 8 px, menjadi 12 px.
        div()
            .ml_1()
            .font_weight(FontWeight::NORMAL)
            .child(keys.appearance(false))
    });
    let button = Button::new(id)
        .custom(style.hover(hover).active(hover))
        .h_9()
        .px_4()
        .rounded(px(8.))
        .font_weight(FontWeight::SEMIBOLD)
        .label(label)
        .children(shortcut)
        .debug_selector(|| id.into())
        .on_click(on_click);
    // Latarnya di pembungkusnya: library menggambar warna biasa sebuah tombol
    // hanya 20%.
    let button = div().rounded(px(8.)).bg(accent).child(button);
    h_flex().mt(px(6.)).child(button)
}

fn version(cx: &App) -> Div {
    let version = concat!("Kilat ", env!("CARGO_PKG_VERSION"));
    div()
        .debug_selector(|| version.into())
        .flex_none()
        .pt_5()
        .pb_5()
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(cx.theme().muted_foreground)
        .child(version)
}
