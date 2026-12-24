//! Daftar "Terbuka" di sidebar, menggantikan tab bar: satu baris per file yang
//! terbuka. Panjangnya berubah saat file dibuka atau ditutup, jadi list di
//! bawahnya ditahan dengan [`hold_rows`] dan klik ganda dijaga di sini.

use std::{
    cell::Cell,
    ops::Range,
    path::{Path, PathBuf},
    rc::Rc,
};

use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
    tooltip::Tooltip,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{EditorPane, display_path};
use crate::{
    CloseTab,
    language_mark::language_mark,
    theme::{self, hsla},
};

/// Yang terakhir diklik, untuk mengartikan klik kedua di titik yang sama.
#[derive(Clone)]
pub(super) enum Clicked {
    /// File di tree, di daftar Terbuka, atau di hasil pencarian: klik kedua
    /// tetap miliknya.
    File(PathBuf),
    /// Tombol tutup di daftar Terbuka: klik kedua menutup file yang naik ke
    /// sana.
    Close,
    /// Palet atau pemberitahuan yang tertutup oleh klik pertama: klik kedua
    /// bukan untuk yang sekarang ada di sana.
    Closed,
}

impl EditorPane {
    /// Judul dan daftarnya, kalau ada file yang terbuka. Dua elemen terpisah
    /// supaya batas tinggi daftarnya dihitung dari tinggi sidebar. Baris file
    /// aktif hanya menyala selama halamannya tampil (`page_shown`).
    pub fn render_open_files(
        &mut self,
        root: Option<PathBuf>,
        page_shown: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<[AnyElement; 2]> {
        let active = self.active?;
        // Hanya saat file aktif atau tinggi window berganti: sesudah itu daftar
        // boleh digulir ke mana saja.
        let revealed = (self.documents[active].id, window.viewport_size().height);
        if self.revealed.replace(revealed) != Some(revealed) {
            self.open_scroll
                .scroll_to_item(active, ScrollStrategy::Nearest);
        }
        let title = h_flex()
            .flex_none()
            .h(px(28.))
            .mt_3()
            .px_4()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child("Terbuka");
        let list = uniform_list(
            "open-files",
            self.documents.len(),
            cx.processor(move |this, range: Range<usize>, _, cx| {
                range
                    .map(|ix| this.render_open_file(ix, root.as_deref(), page_shown, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .debug_selector(|| "open-files".into())
        .with_sizing_behavior(ListSizingBehavior::Infer)
        .flex_none()
        .max_h(relative(0.4))
        .track_scroll(&self.open_scroll);
        Some([title.into_any_element(), list.into_any_element()])
    }

    fn render_open_file(
        &self,
        ix: usize,
        root: Option<&Path>,
        page_shown: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let doc = &self.documents[ix];
        let (id, path, name) = (doc.id, doc.path.clone(), doc.title());
        let shown_path = display_path(&path, root).display().to_string();
        let folder = twin_folder(&path, self.documents.iter().map(|doc| doc.path.as_path()));
        let theme = theme::active(cx);
        let colors = &theme.colors;
        let active = self.active == Some(ix);
        let lit = active && page_shown;
        let text = if active {
            colors.strong
        } else {
            colors.foreground
        };
        let text = hsla(text);
        let hover = if lit {
            colors.background
        } else {
            colors.row_hover
        };

        let mark = language_mark(doc.language, &theme);
        let mark = div()
            .debug_selector(|| format!("open-mark-{ix}"))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(20.))
            .rounded(px(5.))
            .font_family(cx.theme().mono_font_family.clone())
            .font_weight(FontWeight::BOLD)
            .text_xs()
            .map(|el| {
                if lit {
                    el.bg(hsla(colors.accent))
                        .text_color(hsla(theme.on_accent()))
                } else {
                    el.text_color(hsla(mark.color))
                }
            })
            .child(mark.text);
        let label = h_flex()
            .id("open-name")
            .flex_1()
            .min_w_0()
            .gap(px(7.))
            .child(mark)
            .child(
                div()
                    .truncate()
                    .when(lit, |el| el.font_weight(FontWeight::SEMIBOLD))
                    .when(doc.preview, |el| el.italic())
                    .child(name.clone()),
            )
            // Kalau tidak muat, namanya yang terpotong dulu: di antara yang
            // kembar, hanya foldernya yang berbeda.
            .when_some(folder, |label, folder| {
                label.child(
                    div()
                        .debug_selector(|| format!("open-folder-{ix}"))
                        .flex_none()
                        .max_w(relative(0.5))
                        .truncate()
                        .text_xs()
                        .text_color(hsla(colors.muted))
                        .child(folder.display().to_string()),
                )
            })
            .tooltip(move |window, cx| Tooltip::new(shown_path.clone()).build(window, cx));

        let close_hover = hsla(colors.guide);
        let close = Button::new("open-close")
            .custom(
                ButtonCustomVariant::new(cx)
                    .foreground(text)
                    .hover(close_hover)
                    .active(close_hover),
            )
            .xsmall()
            .rounded(px(4.))
            .icon(IconName::Close)
            .accessibility_label(format!("Tutup {name}"))
            .tooltip_with_action("Tutup", &CloseTab, None)
            .debug_selector(|| format!("open-close-{ix}"))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                this.clicked = Some(Clicked::Close);
                if let Some(ix) = this.index_of_id(id) {
                    this.close(ix, window, cx);
                }
            }));
        // Titik belum disimpan digantikan tombol tutup saat barisnya disorot.
        let end = div()
            .relative()
            .flex_none()
            .size(px(20.))
            .when(doc.dirty, |end| {
                end.child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .group_hover("open-file", |style| style.invisible())
                        .child(
                            div()
                                .debug_selector(|| format!("open-dirty-{ix}"))
                                .size_2()
                                .rounded_full()
                                .bg(text),
                        ),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .invisible()
                    .group_hover("open-file", |style| style.visible())
                    .child(close),
            );

        div()
            .id(("open-file", id))
            .group("open-file")
            .pl_2()
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.open(path.clone(), false, window, cx)
            }))
            .child(
                h_flex()
                    .debug_selector(|| format!("open-row-{ix}"))
                    .h(px(28.))
                    .pl(px(7.))
                    .pr(px(10.))
                    .rounded_l_md()
                    .text_sm()
                    .text_color(text)
                    .when(lit, |el| el.bg(hsla(colors.background)))
                    .group_hover("open-file", |style| style.bg(hsla(hover)))
                    .child(label)
                    .child(end),
            )
    }

    /// Mengamati setiap klik di window, jadi harus selalu digambar.
    pub fn watch_clicks(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let pane = cx.weak_entity();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase.capture() {
                        let _ = pane.update(cx, |pane, cx| pane.on_mouse_down(event, window, cx));
                    }
                });
            },
        )
        .absolute()
    }

    /// Yang diklik tertutup karenanya: palet Cari file atau pemberitahuan.
    pub fn closed_by_click(&mut self) {
        self.clicked = Some(Clicked::Closed);
    }

    /// Sesudah klik pertama daftar Terbuka bertambah atau berkurang, sehingga
    /// klik kedua di titik yang sama bisa mengenai baris atau tombol lain.
    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.click_count < 2 || event.button != MouseButton::Left {
            self.clicked = None;
            return;
        }
        match self.clicked.clone() {
            Some(Clicked::File(path)) => {
                self.open(path, true, window, cx);
                cx.stop_propagation();
            }
            Some(Clicked::Closed) => cx.stop_propagation(),
            // Menutup beberapa file berturut-turut tetap bisa selama masih ada
            // baris di bawah pointer.
            Some(Clicked::Close) => {
                let list = self.open_scroll.0.borrow().base_handle.bounds();
                if self.documents.is_empty() || !list.contains(&event.position) {
                    cx.stop_propagation();
                }
            }
            None => {}
        }
    }
}

/// Tepi atas sebuah list saat terakhir tampil. Disimpan pemilik list-nya, jadi
/// tetap diingat selama list itu tersembunyi.
pub type ListTop = Rc<Cell<Option<Pixels>>>;

/// Menahan baris `list` di tempatnya di layar saat tepi atasnya bergeser karena
/// daftar Terbuka bertambah atau berkurang. Letakkan tepat sebelum list-nya,
/// supaya gulirnya sudah disesuaikan saat list itu digambar.
pub fn hold_rows(list: &UniformListScrollHandle, top: &ListTop) -> impl IntoElement + use<> {
    let (scroll, top) = (list.0.borrow().base_handle.clone(), top.clone());
    canvas(
        move |bounds, _, _| {
            let now = bounds.top();
            if let Some(last) = top.replace(Some(now)) {
                scroll.set_offset(scroll.offset() + point(px(0.), last - now));
            }
        },
        |_, _, _, _| {},
    )
}

/// Folder untuk membedakan file bernama sama: bagian akhir path-nya, sependek
/// mungkin tetapi tidak dimiliki kembarannya. `None` kalau namanya tidak kembar.
fn twin_folder<'a>(path: &'a Path, open: impl Iterator<Item = &'a Path>) -> Option<&'a Path> {
    let folder = path.parent()?;
    let twins: Vec<_> = open
        .filter(|other| *other != path && other.file_name() == path.file_name())
        .filter_map(Path::parent)
        .collect();
    if twins.is_empty() {
        return None;
    }
    folder
        .ancestors()
        .skip(1)
        .filter_map(|above| folder.strip_prefix(above).ok())
        .find(|end| !twins.iter().any(|twin| twin.ends_with(end)))
        .or(Some(folder))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::twin_folder;

    /// AC T24: nama kembar diberi nama foldernya; kalau foldernya juga kembar,
    /// ditambah folder di atasnya sampai berbeda.
    #[test]
    fn twins_are_told_apart_by_their_folder() {
        let open = [
            "/p/main.rs",
            "/p/README.md",
            "/p/docs/README.md",
            "/p/app/src/lib.rs",
            "/p/core/src/lib.rs",
            "/p/core/src/api/lib.rs",
            "/p/src/mod.rs",
            "/q/p/src/mod.rs",
        ]
        .map(Path::new);
        let folders = open.map(|path| twin_folder(path, open.into_iter()));
        assert_eq!(
            folders,
            [
                None,
                Some("p"),
                Some("docs"),
                Some("app/src"),
                Some("core/src"),
                Some("api"),
                Some("/p/src"),
                Some("q/p/src"),
            ]
            .map(|folder| folder.map(Path::new))
        );
    }
}
