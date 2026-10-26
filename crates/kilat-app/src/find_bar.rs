//! Find in file + replace (Cmd+F / Cmd+Alt+F): panel kecil di atas editor.
//!
//! Semua hasil di-highlight langsung saat mengetik, Enter/Shift+Enter
//! berpindah ke hasil berikut/sebelumnya, toggle regex dan case-sensitive,
//! ganti satu atau semua.

use std::ops::Range;

use gpui_kit::component::{
    ActiveTheme as _, IconName, Selectable as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_editor::{CodeEditorBackend, Decoration, DecorationLayer, EditorBackend};
use kilat_search::{SearchQuery, find_all, replace_all, replacement_for};

use crate::theme::{KilatTheme, hsla};

/// Batas jumlah hasil yang diberi background (sisanya tetap dihitung).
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
    matches: Vec<Range<usize>>,
    current: Option<usize>,
    truncated: bool,
    error: Option<SharedString>,
    search_task: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<FindBarEvent> for FindBar {}

impl FindBar {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Cari"));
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
            matches: Vec::new(),
            current: None,
            truncated: false,
            error: None,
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
        self.set_target(Some(target), cx);
        self.replace_mode = replace_mode;
        self.query.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        self.refresh(cx);
    }

    /// Ganti dokumen yang dicari (tab aktif berganti).
    pub fn set_target(&mut self, target: Option<CodeEditorBackend>, cx: &mut Context<Self>) {
        if let Some(old) = self.target.take() {
            old.set_decorations(DecorationLayer::Search, &[], cx);
        }
        self.target = target;
        self.matches.clear();
        self.current = None;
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
                this.sync_current(cx);
                this.paint(cx);
                cx.notify();
            });
        }));
    }

    /// Hasil "aktif" = hasil yang sama persis dengan seleksi editor.
    fn sync_current(&mut self, cx: &App) {
        let selection = self
            .target
            .as_ref()
            .map(|target| target.selection(cx))
            .unwrap_or_default();
        self.current = self.matches.iter().position(|range| *range == selection);
    }

    fn paint(&self, cx: &mut App) {
        let Some(target) = &self.target else {
            return;
        };
        let theme = cx.try_global::<KilatTheme>().map(|theme| theme.0.clone());
        let (all, current) = match &theme {
            Some(theme) => (
                hsla(theme.colors.selection),
                hsla(theme.colors.warning).opacity(0.45),
            ),
            None => (cx.theme().selection, cx.theme().warning.opacity(0.45)),
        };
        let decorations: Vec<Decoration> = self
            .matches
            .iter()
            .take(MAX_HIGHLIGHTS)
            .enumerate()
            .map(|(ix, range)| Decoration {
                range: range.clone(),
                color: None,
                background: Some(if Some(ix) == self.current {
                    current
                } else {
                    all
                }),
                underline: None,
            })
            .collect();
        target.set_decorations(DecorationLayer::Search, &decorations, cx);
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

    /// Ganti hasil aktif (atau hasil berikut kalau belum ada yang aktif).
    pub fn replace_one(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.target.clone() else {
            return;
        };
        let Some(ix) = self.current else {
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
        self.set_target(None, cx);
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
            _ => {}
        }
    }

    fn on_replacement_event(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let InputEvent::PressEnter { .. } = event {
            self.replace_one(window, cx);
        }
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

    fn status(&self) -> SharedString {
        if let Some(error) = &self.error {
            return error.clone();
        }
        let total = if self.truncated {
            format!("{}+", self.matches.len())
        } else {
            self.matches.len().to_string()
        };
        match self.current {
            Some(ix) => format!("{}/{total}", ix + 1).into(),
            None if self.matches.is_empty() => "Tidak ada hasil".into(),
            None => format!("{total} hasil").into(),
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

impl Render for FindBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let status = self.status();
        let has_error = self.error.is_some();
        let replace_mode = self.replace_mode;

        v_flex()
            .id("find-bar")
            .key_context("FindBar")
            .on_action(cx.listener(Self::on_close))
            .on_action(cx.listener(Self::on_toggle_regex))
            .on_action(cx.listener(Self::on_toggle_case))
            .w_full()
            .px_2()
            .py_1()
            .gap_1()
            .bg(theme.sidebar)
            .border_b_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Button::new("toggle-replace")
                            .ghost()
                            .xsmall()
                            .icon(if replace_mode {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .tooltip("Tampilkan ganti (Cmd+Alt+F)")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.replace_mode = !this.replace_mode;
                                cx.notify();
                            })),
                    )
                    .child(div().w(px(280.)).child(Input::new(&self.query).small()))
                    .child(
                        Button::new("case")
                            .ghost()
                            .xsmall()
                            .icon(IconName::CaseSensitive)
                            .selected(self.case_sensitive)
                            .tooltip("Case-sensitive (Cmd+Alt+C)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.on_toggle_case(&ToggleCaseSensitive, window, cx)
                            })),
                    )
                    .child(
                        Button::new("regex")
                            .ghost()
                            .xsmall()
                            .label(".*")
                            .selected(self.regex)
                            .tooltip("Regex (Cmd+Alt+R)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.on_toggle_regex(&ToggleRegex, window, cx)
                            })),
                    )
                    .child(
                        div()
                            .min_w(px(90.))
                            .text_xs()
                            .when(has_error, |el| el.text_color(theme.danger))
                            .when(!has_error, |el| el.text_color(theme.muted_foreground))
                            .child(status),
                    )
                    .child(
                        Button::new("prev")
                            .ghost()
                            .xsmall()
                            .icon(IconName::ChevronUp)
                            .tooltip("Sebelumnya (Shift+Enter)")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.navigate(false, window, cx)),
                            ),
                    )
                    .child(
                        Button::new("next")
                            .ghost()
                            .xsmall()
                            .icon(IconName::ChevronDown)
                            .tooltip("Berikutnya (Enter)")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.navigate(true, window, cx)),
                            ),
                    )
                    .child(
                        Button::new("close")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Close)
                            .tooltip("Tutup (Esc)")
                            .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                    ),
            )
            .when(replace_mode, |bar| {
                bar.child(
                    h_flex()
                        .gap_1()
                        .pl(px(24.))
                        .child(
                            div()
                                .w(px(280.))
                                .child(Input::new(&self.replacement).small()),
                        )
                        .child(
                            Button::new("replace-one")
                                .ghost()
                                .xsmall()
                                .label("Ganti")
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.replace_one(window, cx)),
                                ),
                        )
                        .child(
                            Button::new("replace-all")
                                .ghost()
                                .xsmall()
                                .label("Ganti semua")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.replace_everything(window, cx)
                                })),
                        ),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use gpui_kit::TestAppContext;
    use kilat_editor::{EditorBackend as _, EditorOptions};

    use crate::editor_pane::{EditorPane, PaneConfig};

    /// AC T10: live highlight semua hasil; Enter/Shift+Enter navigasi; toggle
    /// regex dan case; replace satu/semua.
    #[gpui_kit::test]
    fn find_navigate_toggle_and_replace(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(super::bind_keys);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("f.txt");
        fs::write(&file, "foo bar Foo foo\nfoo.bar f(o)o\n").unwrap();
        let (pane, vcx) = cx.add_window_view(|_, _| {
            EditorPane::new(PaneConfig {
                options: EditorOptions::default(),
                max_highlight_bytes: 5_000_000,
                drafts: None,
                draft_delay: std::time::Duration::from_secs(5),
            })
        });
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
}
