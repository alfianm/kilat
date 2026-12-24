//! Pemberitahuan di bawah kode: gagal buka atau simpan, perubahan di disk,
//! draft yang dipulihkan, dan file besar.

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon, Sizable as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
    kbd::Kbd,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_syntax::Scope;
use kilat_theme::Rgba;

use super::{DiskChange, EditorPane};
use crate::{
    Save,
    theme::{self, hsla},
};

impl EditorPane {
    /// Tampilkan pemberitahuan tanpa menyiapkan penyebabnya.
    #[cfg(test)]
    pub(crate) fn show_notices(&mut self, error: Option<String>, cx: &mut Context<Self>) {
        self.error = error.map(Into::into);
        if let Some(ix) = self.active {
            self.documents[ix].disk_conflict = Some(DiskChange::Modified);
            self.documents[ix].restored_draft = true;
        }
        cx.notify();
    }

    /// Pemberitahuan untuk file aktif, kalau ada. Paling tinggi separuh
    /// halaman; selebihnya digulir.
    pub(super) fn render_notices(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let theme = theme::active(cx);
        let colors = &theme.colors;
        let doc = self.active_document();
        let mut notices = Vec::new();
        if let Some(error) = &self.error {
            let icon = (IconName::CircleAlert, colors.error);
            notices.push(notice("notice-error", icon, error.clone(), Vec::new(), cx));
        }
        if let Some(change) = doc.and_then(|doc| doc.disk_conflict) {
            let (text, keep) = match change {
                DiskChange::Modified => (
                    "File berubah di disk, sedangkan ada perubahan yang belum disimpan.",
                    "Pertahankan perubahan",
                ),
                DiskChange::Deleted => (
                    "File dihapus atau dipindah di disk. Cmd+S akan membuatnya kembali.",
                    "Pertahankan",
                ),
            };
            let mut buttons = Vec::new();
            if change == DiskChange::Modified {
                let reload = action("disk-reload", "Muat ulang dari disk", cx);
                buttons.push(reload.on_click(cx.listener(|this, _, window, cx| {
                    this.resolve_disk_conflict(true, window, cx);
                    this.closed_by_click();
                })));
            }
            let keep = action("disk-keep", keep, cx);
            buttons.push(keep.on_click(cx.listener(|this, _, window, cx| {
                this.resolve_disk_conflict(false, window, cx);
                this.closed_by_click();
            })));
            let icon = (IconName::TriangleAlert, colors.warning);
            notices.push(notice("notice-disk", icon, text.into(), buttons, cx));
        }
        if doc.is_some_and(|doc| doc.restored_draft) {
            let shortcut = Kbd::binding_for_action(&Save, None, window);
            let save = action("draft-save", "Simpan", cx)
                .children(shortcut.map(|keys| keys.appearance(false)))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.save_active(window, cx);
                    this.closed_by_click();
                }));
            let text = "Perubahan yang belum disimpan dipulihkan dari draft.";
            let icon = (IconName::RotateCcw, theme.color(Scope::Function));
            notices.push(notice("notice-draft", icon, text.into(), vec![save], cx));
        }
        if doc.is_some_and(|doc| doc.large) {
            let text = "File lebih besar dari batas highlighting: dibuka read-only tanpa warna.";
            let icon = (IconName::TriangleAlert, colors.warning);
            notices.push(notice("notice-large", icon, text.into(), Vec::new(), cx));
        }
        if notices.is_empty() {
            return None;
        }
        // Semua selebar yang terpanjang, supaya tombolnya sejajar di kanan.
        let column = v_flex()
            .max_w_full()
            .gap_2()
            .pt_2()
            .pb_4()
            .children(notices);
        // Di kiri 50 px, sehingga ikonnya sejajar dengan nama file di baris
        // atas, dan menyusut sampai 20 px kalau sisanya kurang dari 560 px.
        let margin = div().flex_basis(px(50.)).flex_shrink(9999.).min_w(px(20.));
        let rest = div()
            .flex()
            .flex_grow_1()
            .flex_basis(px(560.))
            .min_w_0()
            .pr_5()
            .child(column);
        Some(
            div()
                .id("notices")
                .debug_selector(|| "notices".into())
                .flex_none()
                .w_full()
                .max_h(relative(0.5))
                .overflow_y_scroll()
                .flex()
                .items_start()
                // Fokus dan ketikan tetap di kode.
                .on_any_mouse_down(|_, window, _| window.prevent_default())
                .child(margin)
                .child(rest),
        )
    }
}

fn notice(
    id: &'static str,
    (icon, color): (IconName, Rgba),
    text: SharedString,
    buttons: Vec<Button>,
    cx: &App,
) -> Div {
    let theme = theme::active(cx);
    let colors = &theme.colors;
    let raised = hsla(colors.raised);
    let has_buttons = !buttons.is_empty();
    let buttons = buttons.into_iter().map(|button| {
        // Latarnya di pembungkusnya: library menggambar warna biasa sebuah
        // tombol hanya 20%.
        let background = raised.blend(hsla(colors.strong).opacity(0.12));
        div().rounded_md().bg(background).child(button)
    });
    let icon = Icon::new(icon).with_size(px(16.)).text_color(hsla(color));
    // Saat sempit tombolnya turun ke bawah teks.
    let content = h_flex()
        .flex_auto()
        .min_w_0()
        .flex_wrap()
        .gap_x_5()
        .gap_y_1()
        .child(div().flex_auto().min_w_0().py_1().child(text))
        .when(has_buttons, |el| {
            let row = h_flex().max_w_full().flex_wrap().gap(px(6.));
            el.child(row.children(buttons))
        });
    div()
        .debug_selector(|| id.into())
        .flex()
        .flex_none()
        .items_start()
        .w_full()
        .gap_3()
        .py_2()
        .pl(px(14.))
        .pr_2()
        .rounded(px(10.))
        .bg(raised)
        .text_sm()
        .line_height(px(20.))
        .text_color(hsla(colors.strong))
        // Setinggi baris pertama.
        .child(h_flex().flex_none().h_7().child(icon))
        .child(content)
}

fn action(id: &'static str, label: &'static str, cx: &App) -> Button {
    let colors = &theme::active(cx).colors;
    let strong = hsla(colors.strong);
    let hover = hsla(colors.raised).blend(strong.opacity(0.2));
    let style = ButtonCustomVariant::new(cx).foreground(strong);
    Button::new(id)
        .custom(style.hover(hover).active(hover))
        .h_7()
        .px_3()
        .rounded_md()
        .label(label)
        .debug_selector(|| id.into())
}
