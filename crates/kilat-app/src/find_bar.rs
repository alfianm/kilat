//! Find in file + replace (Cmd+F / Cmd+Alt+F) di baris atas, menggantikan nama
//! file.
//!
//! Semua hasil di-highlight langsung saat mengetik, Enter/Shift+Enter
//! berpindah ke hasil berikut/sebelumnya, toggle regex dan case-sensitive,
//! ganti satu atau semua.

use std::ops::Range;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
    input::{InputEvent, InputState},
    tooltip::Tooltip,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_editor::{CodeEditorBackend, Decoration, DecorationLayer, EditorBackend};
use kilat_search::{SearchQuery, find_all, replace_all, replacement_for};

use crate::{
    FindReplace,
    theme::{self, hsla},
    top_bar,
};

/// Batas jumlah hasil yang diwarnai (sisanya tetap dihitung).
const MAX_HIGHLIGHTS: usize = 10_000;

actions!(find_bar, [CloseFindBar, ToggleRegex, ToggleCaseSensitive]);

pub enum FindBarEvent {
    Closed,
}

pub struct FindBar {
    query: Entity<InputState>,
    replacement: Entity<InputState>,
    regex: bool,
    case_sensitive: bool,
    replace_mode: bool,
    target: Option<CodeEditorBackend>,
    target_focused: bool,
    _target_focus: Option<Subscription>,
    matches: Vec<Range<usize>>,
    current: Option<usize>,
    truncated: bool,
    error: Option<SharedString>,
    /// Pencarian pertama di `target` sudah selesai.
    searched: bool,
    search_task: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<FindBarEvent> for FindBar {}

impl FindBar {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Cari di file"));
        let replacement = cx.new(|cx| InputState::new(window, cx).placeholder("Ganti dengan"));
        let subscriptions = vec![
            cx.subscribe_in(&query, window, Self::on_query_event),
            cx.subscribe_in(&replacement, window, Self::on_replacement_event),
        ];
        Self {
            query,
            replacement,
            regex: false,
            case_sensitive: false,
            replace_mode: false,
            target: None,
            target_focused: false,
            _target_focus: None,
            matches: Vec::new(),
            current: None,
            truncated: false,
            error: None,
            searched: false,
            search_task: None,
            _subscriptions: subscriptions,
        }
    }

    /// Tampilkan untuk `target`; isi query dengan seleksi satu baris kalau ada.
    pub fn show(
        &mut self,
        target: CodeEditorBackend,
        replace_mode: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selection = target.selection(cx);
        if !selection.is_empty() {
            let text = target.text(cx);
            if let Some(selected) = text.get(selection)
                && !selected.contains('\n')
            {
                let selected = selected.to_string();
                self.query
                    .update(cx, |input, cx| input.set_value(selected, window, cx));
            }
        }
        self.set_target(target, window, cx);
        self.replace_mode = replace_mode;
        self.query.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        self.refresh(cx);
    }

    /// Ganti dokumen yang dicari (tab aktif berganti).
    pub fn set_target(
        &mut self,
        target: CodeEditorBackend,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = self.target.as_ref();
        if old.is_some_and(|old| old.state() == target.state()) {
            return;
        }
        self.clear_target(cx);
        let bar = cx.weak_entity();
        let on_focus_change = move |focused, cx: &mut App| {
            let _ = bar.update(cx, |bar, cx| bar.on_target_focus(focused, cx));
        };
        self._target_focus = Some(target.on_focus_change(Box::new(on_focus_change), window, cx));
        self.target = Some(target);
    }

    /// Berhenti mencari di dokumen yang sekarang.
    pub fn clear_target(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.target.take() {
            old.set_decorations(DecorationLayer::Search, &[], cx);
        }
        self._target_focus = None;
        self.target_focused = false;
        self.matches.clear();
        self.current = None;
        self.searched = false;
        self.search_task = None;
    }

    pub fn query(&self, cx: &App) -> SearchQuery {
        SearchQuery {
            pattern: self.query.read(cx).value().to_string(),
            regex: self.regex,
            case_sensitive: self.case_sensitive,
        }
    }

    /// Hitung ulang hasil (isi dokumen atau query berubah).
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.target.clone() else {
            return;
        };
        let query = self.query(cx);
        let text = target.text(cx);
        let task = cx
            .background_executor()
            .spawn(async move { find_all(&text, &query) });
        self.search_task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(found) => {
                        this.matches = found.ranges;
                        this.truncated = found.truncated;
                        this.error = None;
                    }
                    Err(err) => {
                        this.matches.clear();
                        this.truncated = false;
                        this.error = Some(err.to_string().into());
                    }
                }
                this.searched = true;
                this.search_task = None;
                this.repaint(cx);
            });
        }));
    }

    /// Hasil yang sama persis dengan seleksi editor.
    fn selected(&self, cx: &App) -> Option<usize> {
        let selection = self.target.as_ref()?.selection(cx);
        self.matches.iter().position(|range| *range == selection)
    }

    /// Hasil yang terpilih adalah hasil "aktif", kecuali selama fokusnya di kode:
    /// seleksi digambar di atas latar hasil, padahal tulisan hasil aktif dipilih
    /// supaya terbaca di atas aksen.
    fn sync_current(&mut self, cx: &App) {
        self.current = self.selected(cx).filter(|_| !self.target_focused);
    }

    /// Tandai lagi hasil yang sudah ada, misalnya karena fokus atau tema
    /// berganti. Selama pencarian berjalan letaknya mungkin sudah berubah, dan
    /// hasil barunya segera ditandai.
    pub fn repaint(&mut self, cx: &mut Context<Self>) {
        if self.search_task.is_none() {
            self.sync_current(cx);
            self.paint(cx);
            cx.notify();
        }
    }

    fn paint(&self, cx: &mut App) {
        if let Some(target) = &self.target {
            target.set_decorations(DecorationLayer::Search, &self.decorations(cx), cx);
        }
    }

    fn decorations(&self, cx: &App) -> Vec<Decoration> {
        let theme = theme::active(cx);
        let colors = &theme.colors;
        let decoration = |ix: usize| {
            let (background, color) = if Some(ix) == self.current {
                (colors.accent, theme.on_accent())
            } else {
                (colors.match_background, colors.match_text)
            };
            Decoration {
                range: self.matches[ix].clone(),
                color: Some(hsla(color)),
                background: Some(hsla(background)),
                underline: None,
            }
        };
        let painted = self.matches.len().min(MAX_HIGHLIGHTS);
        let current = self.current.filter(|ix| *ix >= painted);
        (0..painted).chain(current).map(decoration).collect()
    }

    /// Pindah ke hasil berikut (`forward`) atau sebelumnya dari kursor.
    pub fn navigate(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.target.clone() else {
            return;
        };
        if self.matches.is_empty() {
            return;
        }
        let selection = target.selection(cx);
        let len = self.matches.len();
        let next = match (self.current, forward) {
            (Some(ix), true) => (ix + 1) % len,
            (Some(ix), false) => (ix + len - 1) % len,
            (None, true) => self
                .matches
                .iter()
                .position(|range| range.start >= selection.end)
                .unwrap_or(0),
            (None, false) => self
                .matches
                .iter()
                .rposition(|range| range.end <= selection.start)
                .unwrap_or(len - 1),
        };
        self.current = Some(next);
        target.select_range(self.matches[next].clone(), window, cx);
        // Fokus tetap di kotak pencarian supaya Enter bisa diulang.
        self.query.update(cx, |input, cx| input.focus(window, cx));
        self.paint(cx);
        cx.notify();
    }

    /// Ganti hasil yang terpilih, atau pindah ke hasil berikut kalau belum ada.
    pub fn replace_one(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.target.clone() else {
            return;
        };
        let Some(ix) = self.selected(cx) else {
            self.navigate(true, window, cx);
            return;
        };
        let range = self.matches[ix].clone();
        let query = self.query(cx);
        let replacement = self.replacement.read(cx).value().to_string();
        let text = target.text(cx);
        match replacement_for(&text, range.clone(), &query, &replacement) {
            Ok(new_text) => {
                target.replace_range(range.clone(), &new_text, window, cx);
                // Lanjut ke hasil setelah teks pengganti.
                let resume = range.start + new_text.len();
                target.select_range(resume..resume, window, cx);
                self.current = None;
                self.recompute_now(cx);
                self.navigate(true, window, cx);
            }
            Err(err) => {
                self.error = Some(err.to_string().into());
                cx.notify();
            }
        }
    }

    /// Ganti semua hasil sebagai satu langkah undo.
    pub fn replace_everything(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.target.clone() else {
            return;
        };
        let query = self.query(cx);
        let replacement = self.replacement.read(cx).value().to_string();
        let text = target.text(cx);
        match replace_all(&text, &query, &replacement) {
            Ok((_, 0)) => {}
            Ok((new_text, count)) => {
                target.replace_all_text(&new_text, window, cx);
                tracing::info!(count, "replace all");
                self.recompute_now(cx);
            }
            Err(err) => {
                self.error = Some(err.to_string().into());
                cx.notify();
            }
        }
    }

    /// Hitung ulang secara sinkron (setelah replace, supaya navigasi
    /// berikutnya memakai posisi yang benar).
    fn recompute_now(&mut self, cx: &mut Context<Self>) {
        let Some(target) = &self.target else {
            return;
        };
        let found = find_all(&target.text(cx), &self.query(cx)).unwrap_or_default();
        self.matches = found.ranges;
        self.truncated = found.truncated;
        self.sync_current(cx);
        self.paint(cx);
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.clear_target(cx);
        cx.emit(FindBarEvent::Closed);
    }

    fn on_query_event(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.refresh(cx),
            InputEvent::PressEnter { shift, .. } => self.navigate(!*shift, window, cx),
            InputEvent::Focus => self.on_target_focus(false, cx),
            InputEvent::Blur => {}
        }
    }

    fn on_replacement_event(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => self.replace_one(window, cx),
            InputEvent::Focus => self.on_target_focus(false, cx),
            InputEvent::Change | InputEvent::Blur => {}
        }
    }

    /// Editor tidak selalu mengabarkan fokusnya hilang: fokus bisa pindah ke
    /// kolom isian selagi window tidak aktif.
    fn on_target_focus(&mut self, focused: bool, cx: &mut Context<Self>) {
        self.target_focused = focused;
        self.repaint(cx);
    }

    fn on_close(&mut self, _: &CloseFindBar, _: &mut Window, cx: &mut Context<Self>) {
        self.close(cx);
    }

    fn on_toggle_regex(&mut self, _: &ToggleRegex, _: &mut Window, cx: &mut Context<Self>) {
        self.regex = !self.regex;
        self.refresh(cx);
        cx.notify();
    }

    fn on_toggle_case(&mut self, _: &ToggleCaseSensitive, _: &mut Window, cx: &mut Context<Self>) {
        self.case_sensitive = !self.case_sensitive;
        self.refresh(cx);
        cx.notify();
    }

    fn status(&self, cx: &App) -> String {
        if self.error.is_some() {
            return "Regex tidak valid".into();
        }
        let total = self.matches.len();
        let more = if self.truncated { "+" } else { "" };
        match self.current {
            Some(ix) => format!("{} dari {total}{more}", ix + 1),
            None if total > 0 => format!("{total}{more} hasil"),
            None if !self.searched || self.query.read(cx).value().is_empty() => String::new(),
            None => "Tidak ada hasil".into(),
        }
    }
}

/// Keybinding lokal find bar.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", CloseFindBar, Some("FindBar")),
        KeyBinding::new("cmd-alt-r", ToggleRegex, Some("FindBar")),
        KeyBinding::new("cmd-alt-c", ToggleCaseSensitive, Some("FindBar")),
    ]);
}

impl FindBar {
    /// Isi baris atas selama mencari. Dipanggil dari render window, bukan view
    /// tersendiri: `top_bar::clickable` hanya mengenali klik ganda di antara
    /// tombol yang digambar view yang sama.
    pub fn render_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let focused = self.query.focus_handle(cx).is_focused(window);
        let query = top_bar::field(&self.query, focused, cx)
            .debug_selector(|| "find-field".into())
            .flex_1()
            .min_w(px(120.))
            .pr_1()
            .gap(px(2.))
            .child(
                top_bar::option_button("find-case", "Case-sensitive", self.case_sensitive, cx)
                    .icon(IconName::CaseSensitive)
                    .tooltip_with_action("Case-sensitive", &ToggleCaseSensitive, Some("FindBar"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.on_toggle_case(&ToggleCaseSensitive, window, cx)
                    })),
            )
            .child(
                top_bar::option_button("find-regex", "Regex", self.regex, cx)
                    .label(".*")
                    .tooltip_with_action("Regex", &ToggleRegex, Some("FindBar"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.on_toggle_regex(&ToggleRegex, window, cx)
                    })),
            );
        let status = self.status(cx);
        let status = div()
            .id("find-status")
            .debug_selector(|| status.clone())
            // Yang tidak muat sebaris dilipat menjadi dua baris.
            .min_w(px(58.))
            .text_size(px(13.))
            .line_height(px(16.))
            .font_features(top_bar::tabular())
            .when_some(self.error.clone(), |el, error| {
                el.tooltip(move |window, cx| Tooltip::new(error.clone()).build(window, cx))
            })
            .child(status);
        // Tingginya tetap, supaya kode tidak bergeser saat hasilnya berubah.
        let search = h_flex()
            .h_8()
            .flex_1()
            .flex_basis(px(330.))
            .min_w_0()
            .max_w(px(416.))
            .gap(px(6.))
            .child(query)
            .child(every_click(self.step_button(false, cx)).child(self.step_button(true, cx)))
            .child(status);
        let replace = if self.replace_mode {
            self.render_replace(window, cx)
        } else {
            let hover = hsla(theme::active(cx).colors.guide);
            let show = text_button("find-show-replace", "Ganti…", hover, cx)
                .px(px(10.))
                .tooltip_with_action("Tampilkan ganti", &FindReplace, None)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.replace_mode = true;
                    // Tombol ini hilang, jadi fokusnya harus dipindahkan.
                    this.replacement
                        .update(cx, |input, cx| input.focus(window, cx));
                    cx.notify();
                }));
            top_bar::clickable(show, window, cx)
        };
        let close = top_bar::button("find-close", cx)
            .size(px(28.))
            .icon(IconName::Close)
            .accessibility_label("Tutup pencarian")
            .tooltip_with_action("Tutup", &CloseFindBar, Some("FindBar"))
            .debug_selector(|| "find-close".into())
            .on_click(cx.listener(|this, _, _, cx| this.close(cx)));

        h_flex()
            .id("find-bar")
            .key_context("FindBar")
            .on_action(cx.listener(Self::on_close))
            .on_action(cx.listener(Self::on_toggle_regex))
            .on_action(cx.listener(Self::on_toggle_case))
            .flex_1()
            .min_w_0()
            .items_start()
            // Teks di kolom isian mulai di tempat nama file.
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .ml(px(-11.))
                    .flex_wrap()
                    .gap_x(px(18.))
                    .gap_y(px(6.))
                    .py(px(6.))
                    .child(search)
                    .child(replace),
            )
            .child(top_bar::clickable(close, window, cx).ml_2().mt_2())
    }

    fn step_button(&self, forward: bool, cx: &mut Context<Self>) -> Button {
        let (id, icon, label, tooltip) = if forward {
            (
                "find-next",
                IconName::ArrowDown,
                "Hasil berikutnya",
                "Berikutnya (⏎)",
            )
        } else {
            (
                "find-previous",
                IconName::ArrowUp,
                "Hasil sebelumnya",
                "Sebelumnya (⇧⏎)",
            )
        };
        top_bar::button(id, cx)
            .size(px(28.))
            .icon(icon)
            .accessibility_label(label)
            .tooltip(tooltip)
            .debug_selector(|| id.into())
            .on_click(cx.listener(move |this, _, window, cx| this.navigate(forward, window, cx)))
    }

    /// Kolom ganti dan kedua tombolnya.
    fn render_replace(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let focused = self.replacement.focus_handle(cx).is_focused(window);
        let field = top_bar::field(&self.replacement, focused, cx)
            .debug_selector(|| "replace-field".into())
            .flex_1();
        let colors = &theme::active(cx).colors;
        let raised = hsla(colors.raised);
        let hover = raised.blend(hsla(colors.strong).opacity(0.07));
        let one = text_button("replace-one", "Ganti", hover, cx)
            .px_3()
            .on_click(cx.listener(|this, _, window, cx| this.replace_one(window, cx)));
        let all = text_button("replace-all", "Ganti semua", hover, cx)
            .px_3()
            .on_click(cx.listener(|this, _, window, cx| this.replace_everything(window, cx)));
        h_flex()
            .flex_1()
            .flex_basis(px(310.))
            .min_w_0()
            .max_w(px(400.))
            .gap(px(6.))
            .child(field)
            .child(every_click(one).rounded_lg().bg(raised))
            .child(top_bar::clickable(all, window, cx).rounded_lg().bg(raised))
    }
}

/// Seperti [`top_bar::clickable`], tetapi klik yang cepat berturut-turut dihitung
/// semua.
fn every_click(button: Button) -> Div {
    h_flex()
        .flex_none()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(button)
}

/// Tombol bertulisan setinggi kolom isian. Latarnya di pembungkusnya: library
/// menggambar warna biasa sebuah tombol hanya 20%.
fn text_button(id: &'static str, text: &'static str, hover: Hsla, cx: &App) -> Button {
    let style = ButtonCustomVariant::new(cx).foreground(cx.theme().foreground);
    Button::new(id)
        .custom(style.hover(hover).active(hover))
        .h_8()
        .rounded_lg()
        .label(text)
        .debug_selector(|| id.into())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use gpui_kit::component::v_flex;
    use gpui_kit::{
        AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
        TestAppContext, VisualTestContext, Window,
    };
    use kilat_editor::{EditorBackend as _, EditorOptions};

    use super::MAX_HIGHLIGHTS;
    use crate::{
        editor_pane::{EditorPane, PaneConfig},
        theme::{self, hsla},
    };

    /// Kolom cari di atas editornya, seperti di window utama.
    struct Page(Entity<EditorPane>);

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let find = self.0.update(cx, |pane, cx| pane.render_find(window, cx));
            v_flex().size_full().children(find).child(self.0.clone())
        }
    }

    fn open_page(cx: &mut TestAppContext) -> (Entity<EditorPane>, &mut VisualTestContext) {
        let (page, vcx) = cx.add_window_view(|_, cx| {
            Page(cx.new(|_| {
                EditorPane::new(PaneConfig {
                    options: EditorOptions::default(),
                    max_highlight_bytes: 5_000_000,
                    drafts: None,
                    draft_delay: std::time::Duration::from_secs(5),
                    has_folder: true,
                })
            }))
        });
        let pane = page.read_with(vcx, |page, _| page.0.clone());
        (pane, vcx)
    }

    /// AC T10: live highlight semua hasil; Enter/Shift+Enter navigasi; toggle
    /// regex dan case; replace satu/semua.
    #[gpui_kit::test]
    fn find_navigate_toggle_and_replace(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(super::bind_keys);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("f.txt");
        fs::write(&file, "foo bar Foo foo\nfoo.bar f(o)o\n").unwrap();
        let (pane, vcx) = open_page(cx);
        let path = file.clone();
        pane.update_in(vcx, |pane, window, cx| pane.open(path, true, window, cx));
        vcx.run_until_parked();
        pane.update_in(vcx, |pane, window, cx| pane.open_find(false, window, cx));
        vcx.run_until_parked();
        let bar = pane.read_with(vcx, |pane, _| pane.find_bar().unwrap());
        let backend = pane.read_with(vcx, |pane, _| {
            pane.active_document().unwrap().backend.clone()
        });

        vcx.simulate_input("foo");
        vcx.run_until_parked();
        let state = |vcx: &mut gpui_kit::VisualTestContext| {
            bar.read_with(vcx, |bar, _| (bar.matches.len(), bar.current))
        };
        assert_eq!(
            state(vcx),
            (4, None),
            "case-insensitive: foo, Foo, foo, foo"
        );

        vcx.simulate_keystrokes("enter");
        assert_eq!(state(vcx), (4, Some(0)));
        vcx.simulate_keystrokes("enter");
        assert_eq!(state(vcx), (4, Some(1)));
        let selected = vcx.update(|_, cx| backend.selection(cx));
        assert_eq!(selected, 8..11, "hasil kedua (Foo) terpilih");
        vcx.simulate_keystrokes("shift-enter");
        assert_eq!(state(vcx), (4, Some(0)));

        vcx.simulate_keystrokes("cmd-alt-c");
        vcx.run_until_parked();
        assert_eq!(state(vcx).0, 3, "case-sensitive: Foo tidak cocok");

        // Literal: tanda kurung dicari apa adanya; regex: jadi grup.
        bar.update_in(vcx, |bar, window, cx| {
            bar.query
                .update(cx, |input, cx| input.set_value("f(o)o", window, cx));
            bar.refresh(cx);
        });
        vcx.run_until_parked();
        assert_eq!(state(vcx).0, 1);
        vcx.simulate_keystrokes("cmd-alt-r");
        vcx.run_until_parked();
        assert_eq!(state(vcx).0, 3);

        // Replace satu lalu semua (regex dengan grup).
        bar.update_in(vcx, |bar, window, cx| {
            bar.query
                .update(cx, |input, cx| input.set_value("f(o)o", window, cx));
            bar.replacement
                .update(cx, |input, cx| input.set_value("b${1}x", window, cx));
            bar.refresh(cx);
        });
        vcx.run_until_parked();
        // Seleksi masih di hasil pertama, jadi replace pertama langsung mengganti
        // lalu pindah ke hasil berikut.
        bar.update_in(vcx, |bar, window, cx| bar.replace_one(window, cx));
        vcx.run_until_parked();
        let text = vcx.update(|_, cx| backend.text(cx));
        assert_eq!(text.matches("box").count(), 1, "{text}");
        assert_eq!(state(vcx), (2, Some(0)), "hasil berikut aktif");
        bar.update_in(vcx, |bar, window, cx| bar.replace_one(window, cx));
        vcx.run_until_parked();
        let text = vcx.update(|_, cx| backend.text(cx));
        assert_eq!(text.matches("box").count(), 2, "{text}");
        bar.update_in(vcx, |bar, window, cx| bar.replace_everything(window, cx));
        vcx.run_until_parked();
        let text = vcx.update(|_, cx| backend.text(cx));
        assert_eq!(text, "box bar Foo box\nbox.bar f(o)o\n");
        assert_eq!(state(vcx).0, 0);
        assert!(
            pane.read_with(vcx, |pane, _| pane.active_document().unwrap().dirty),
            "replace menandai dokumen dirty"
        );

        // Satu undo membatalkan replace all.
        vcx.update(|window, cx| backend.focus(window, cx));
        vcx.simulate_keystrokes("cmd-z");
        let text = vcx.update(|_, cx| backend.text(cx));
        assert_eq!(text.matches("box").count(), 2, "{text}");

        // Esc menutup find bar.
        bar.update(vcx, |bar, cx| bar.close(cx));
        vcx.run_until_parked();
        assert!(!pane.read_with(vcx, |pane, _| pane.find_visible()));
    }

    /// Kolom cari selalu bekerja di file yang tampil, juga saat file lain
    /// menempati urutan yang sama di daftar Terbuka.
    #[gpui_kit::test]
    fn search_follows_the_file_shown(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let (pane, vcx) = open_page(cx);
        let open = |vcx: &mut VisualTestContext, name: &str, permanent| {
            let path = tmp.path().join(name);
            fs::write(&path, name).unwrap();
            pane.update_in(vcx, |pane, window, cx| {
                pane.open(path, permanent, window, cx)
            });
            vcx.run_until_parked();
        };
        let found = |vcx: &mut VisualTestContext| {
            vcx.run_until_parked();
            let bar = pane.read_with(vcx, |pane, _| pane.find_bar().unwrap());
            bar.read_with(vcx, |bar, _| bar.matches.len())
        };
        for name in ["x", "xx", "xxx"] {
            open(vcx, name, true);
        }
        pane.update_in(vcx, |pane, window, cx| {
            pane.activate_relative(-1, window, cx);
            pane.open_find(false, window, cx);
        });
        vcx.simulate_input("x");
        assert_eq!(found(vcx), 2);

        // File aktif di tengah daftar ditutup: `xxx` menempati urutannya. Selama
        // belum selesai dicari, belum ada keterangan "Tidak ada hasil".
        pane.update_in(vcx, |pane, window, cx| {
            pane.close_active(window, cx);
            assert_eq!(pane.find_bar().unwrap().read(cx).status(cx), "");
        });
        assert_eq!(found(vcx), 3, "file sesudahnya");
        // Preview diganti preview lain.
        open(vcx, "xxxx", false);
        assert_eq!(found(vcx), 4, "preview pertama");
        open(vcx, "xxxxx", false);
        assert_eq!(found(vcx), 5, "preview kedua");
    }

    /// AC T27: hasil aktif di atas aksen, yang lain di atas `match`. Yang aktif
    /// tetap terlihat walaupun ada di luar batas jumlah yang diwarnai.
    #[gpui_kit::test]
    fn active_result_stands_out(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("x");
        fs::write(&path, "x\n".repeat(MAX_HIGHLIGHTS + 1)).unwrap();
        let (pane, vcx) = open_page(cx);
        pane.update_in(vcx, |pane, window, cx| pane.open(path, true, window, cx));
        vcx.run_until_parked();
        pane.update_in(vcx, |pane, window, cx| pane.open_find(false, window, cx));
        vcx.simulate_input("x");
        vcx.run_until_parked();
        let bar = pane.read_with(vcx, |pane, _| pane.find_bar().unwrap());
        let theme = vcx.update(|_, cx| theme::active(cx));
        let colors = &theme.colors;
        for (key, active) in [("", None), ("enter", Some(0)), ("enter", Some(1))] {
            vcx.simulate_keystrokes(key);
            let decorations = bar.read_with(vcx, |bar, cx| bar.decorations(cx));
            assert_eq!(decorations.len(), MAX_HIGHLIGHTS);
            for (ix, decoration) in decorations.iter().enumerate() {
                let (background, color) = if Some(ix) == active {
                    (colors.accent, theme.on_accent())
                } else {
                    (colors.match_background, colors.match_text)
                };
                assert_eq!(decoration.range, 2 * ix..2 * ix + 1);
                assert_eq!(decoration.background, Some(hsla(background)), "{ix}");
                assert_eq!(decoration.color, Some(hsla(color)), "{ix}");
            }
        }
        vcx.simulate_keystrokes("shift-enter shift-enter");
        let decorations = bar.read_with(vcx, |bar, cx| bar.decorations(cx));
        assert_eq!(decorations.len(), MAX_HIGHLIGHTS + 1);
        let last = decorations.last().unwrap();
        assert_eq!(last.range.start, 2 * MAX_HIGHLIGHTS);
        assert_eq!(last.background, Some(hsla(colors.accent)));
    }
}
