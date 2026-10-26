//! Quick open (Cmd+P): overlay pencarian nama file fuzzy di atas editor.

use std::{path::PathBuf, sync::Arc};

use gpui_kit::component::{
    ActiveTheme as _, h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_workspace::{FileIndex, IndexMatch};

/// Jumlah hasil yang ditampilkan.
const MAX_RESULTS: usize = 50;
const ROW_HEIGHT: f32 = 26.;

actions!(quick_open, [SelectNext, SelectPrevious, Dismiss]);

pub enum QuickOpenEvent {
    /// Path absolut file yang dipilih.
    Open(PathBuf),
    Dismissed,
}

pub struct QuickOpen {
    input: Entity<InputState>,
    index: Option<Arc<FileIndex>>,
    results: Vec<IndexMatch>,
    selected: usize,
    search_task: Option<Task<()>>,
    scroll: UniformListScrollHandle,
    _subscription: Subscription,
}

impl EventEmitter<QuickOpenEvent> for QuickOpen {}

impl QuickOpen {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Cari file (fuzzy)"));
        let subscription = cx.subscribe_in(&input, window, Self::on_input_event);
        Self {
            input,
            index: None,
            results: Vec::new(),
            selected: 0,
            search_task: None,
            scroll: UniformListScrollHandle::new(),
            _subscription: subscription,
        }
    }

    /// Tampilkan dengan query kosong dan fokus di input.
    pub fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        self.selected = 0;
        self.search(cx);
    }

    /// Pasang index baru (selesai dibangun di background).
    pub fn set_index(&mut self, index: Arc<FileIndex>, cx: &mut Context<Self>) {
        self.index = Some(index);
        self.search(cx);
    }

    #[cfg(test)]
    pub fn results(&self) -> &[IndexMatch] {
        &self.results
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.index.clone() else {
            return;
        };
        let query = self.input.read(cx).value().to_string();
        let task = cx
            .background_executor()
            .spawn(async move { index.search(&query, MAX_RESULTS) });
        self.search_task = Some(cx.spawn(async move |this, cx| {
            let results = task.await;
            let _ = this.update(cx, |this, cx| {
                this.results = results;
                this.selected = 0;
                this.scroll.scroll_to_item(0, ScrollStrategy::Top);
                cx.notify();
            });
        }));
    }

    fn on_input_event(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.search(cx),
            InputEvent::PressEnter { .. } => self.confirm(self.selected, cx),
            _ => {}
        }
    }

    fn confirm(&mut self, ix: usize, cx: &mut Context<Self>) {
        let (Some(index), Some(result)) = (&self.index, self.results.get(ix)) else {
            return;
        };
        let path = index.root().join(&result.path);
        cx.emit(QuickOpenEvent::Open(path));
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.results.is_empty() {
            return;
        }
        let len = self.results.len() as isize;
        self.selected = (self.selected as isize + delta).rem_euclid(len) as usize;
        self.scroll
            .scroll_to_item(self.selected, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn select_next(&mut self, _: &SelectNext, _: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(1, cx);
    }

    fn select_previous(&mut self, _: &SelectPrevious, _: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(-1, cx);
    }

    fn dismiss(&mut self, _: &Dismiss, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(QuickOpenEvent::Dismissed);
    }

    fn render_row(&self, ix: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = cx.theme();
        let result = &self.results[ix];
        let (dir, name) = match result.path.rsplit_once('/') {
            Some((dir, name)) => (dir.to_string(), name.to_string()),
            None => (String::new(), result.path.clone()),
        };
        h_flex()
            .id(("quick-open-row", ix))
            .h(px(ROW_HEIGHT))
            .px_3()
            .gap_2()
            .text_sm()
            .when(ix == self.selected, |row| row.bg(theme.list_active))
            .hover(|style| style.bg(theme.list_hover))
            .child(div().flex_none().child(name))
            .child(
                div()
                    .truncate()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(dir),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.confirm(ix, cx)))
    }
}

/// Keybinding lokal. Konteks `QuickOpen > Input` supaya panah dan Esc tidak
/// ditelan input satu baris.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", SelectNext, Some("QuickOpen > Input")),
        KeyBinding::new("up", SelectPrevious, Some("QuickOpen > Input")),
        KeyBinding::new("ctrl-n", SelectNext, Some("QuickOpen > Input")),
        KeyBinding::new("ctrl-p", SelectPrevious, Some("QuickOpen > Input")),
        KeyBinding::new("escape", Dismiss, Some("QuickOpen > Input")),
        KeyBinding::new("escape", Dismiss, Some("QuickOpen")),
    ]);
}

impl Render for QuickOpen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let count = self.results.len();
        let indexing = self.index.is_none();

        v_flex()
            .id("quick-open")
            .key_context("QuickOpen")
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::select_previous))
            .on_action(cx.listener(Self::dismiss))
            .w(px(640.))
            .max_h(px(420.))
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .shadow_lg()
            .overflow_hidden()
            .child(div().p_2().child(Input::new(&self.input)))
            .when(indexing, |panel| {
                panel.child(
                    div()
                        .px_3()
                        .pb_2()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child("Mengindeks file…"),
                )
            })
            .when(!indexing && count == 0, |panel| {
                panel.child(
                    div()
                        .px_3()
                        .pb_2()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child("Tidak ada file yang cocok"),
                )
            })
            .when(count > 0, |panel| {
                panel.child(
                    uniform_list(
                        "quick-open-results",
                        count,
                        cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                            range.map(|ix| this.render_row(ix, cx)).collect::<Vec<_>>()
                        }),
                    )
                    .h(px(ROW_HEIGHT * count.min(14) as f32))
                    .track_scroll(&self.scroll),
                )
            })
    }
}
