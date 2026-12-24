//! Palet Cari file (Cmd+P) di atas halaman: pencarian nama file fuzzy, file yang
//! terakhir dibuka, dan `:baris:kolom` untuk pindah di file aktif (Cmd+G).

use std::{
    ops::Range,
    path::{Path, PathBuf},
    sync::Arc,
};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_editor::{CodeEditorBackend, CursorPosition, EditorBackend as _};
use kilat_theme::Theme as KilatThemeData;
use kilat_workspace::{FileIndex, IndexMatch};

use crate::{
    language_mark::language_mark,
    root::parse_line_column,
    theme::{self, hsla},
};

/// Jumlah hasil yang ditampilkan.
const MAX_RESULTS: usize = 50;
/// Jumlah file di "Terakhir dibuka".
pub const MAX_RECENT: usize = 8;
const ROW_HEIGHT: f32 = 32.;
/// Tinggi daftar tanpa jarak tepinya: 12 baris, dan sebagian baris berikutnya.
const MAX_LIST_HEIGHT: f32 = 392.;
const TOP: f32 = 56.;
/// Potongan isi baris tujuan yang ditampilkan.
const MAX_LINE_CHARS: usize = 200;

actions!(quick_open, [SelectNext, SelectPrevious, Dismiss]);

pub enum QuickOpenEvent {
    /// Path absolut file yang dipilih.
    Open(PathBuf),
    /// Pindah ke posisi ini di file aktif.
    GoTo(CursorPosition),
    /// Ditutup dengan Esc.
    Dismissed,
    /// Ditutup dengan klik di luar palet.
    ClickedOutside,
}

/// Keadaan window saat palet dibuka.
#[derive(Default)]
pub struct Context {
    /// Folder project dan namanya.
    pub folder: Option<(PathBuf, String)>,
    /// Path file yang terakhir dibuka, relatif terhadap folder kalau ada di
    /// dalamnya. Yang terbaru lebih dulu, tanpa file aktif.
    pub recent: Vec<String>,
    /// Editor file aktif.
    pub document: Option<CodeEditorBackend>,
}

/// Baris tujuan yang diketik sesudah `:`.
struct TargetLine {
    position: CursorPosition,
    text: String,
}

pub struct QuickOpen {
    input: Entity<InputState>,
    index: Option<Arc<FileIndex>>,
    context: Context,
    /// Isi file aktif, disalin sekali saat `:` pertama diketik.
    text: Option<String>,
    results: Vec<IndexMatch>,
    target: Option<TargetLine>,
    /// Keterangan di atas daftar, atau penggantinya kalau daftarnya kosong.
    note: Option<SharedString>,
    selected: usize,
    search_task: Option<Task<()>>,
    /// Pencarian belum selesai, jadi `results` masih milik ketikan sebelumnya.
    searching: bool,
    /// Enter ditekan selama `searching`: yang terpilih dibuka begitu hasilnya
    /// ada.
    confirm_when_found: bool,
    scroll: UniformListScrollHandle,
    _subscription: Subscription,
}

impl EventEmitter<QuickOpenEvent> for QuickOpen {}

impl QuickOpen {
    pub fn new(window: &mut Window, cx: &mut gpui_kit::Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let subscription = cx.subscribe_in(&input, window, Self::on_input_event);
        Self {
            input,
            index: None,
            context: Context::default(),
            text: None,
            results: Vec::new(),
            target: None,
            note: None,
            selected: 0,
            search_task: None,
            searching: false,
            confirm_when_found: false,
            scroll: UniformListScrollHandle::new(),
            _subscription: subscription,
        }
    }

    /// Tampilkan dengan `query` dan fokus di kolomnya.
    pub fn show(
        &mut self,
        query: &'static str,
        context: Context,
        index: Option<Arc<FileIndex>>,
        window: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        let placeholder = match &context.folder {
            Some((_, name)) => format!("Cari file di {name}"),
            None => "Ketik : lalu nomor baris".to_string(),
        };
        self.context = context;
        self.text = None;
        self.index = index;
        self.input.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx);
            input.set_value(query, window, cx);
            input.focus(window, cx);
        });
        self.update_rows(cx);
    }

    /// File aktif berganti selama palet tampil: editor sudah mengambil fokus,
    /// padahal ketikan berikutnya masih untuk palet.
    pub fn refresh(
        &mut self,
        context: Context,
        window: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        let listed_index = self.lists_index(cx);
        self.context = context;
        self.text = None;
        self.input.update(cx, |input, cx| input.focus(window, cx));
        if !(listed_index && self.lists_index(cx)) {
            self.update_rows(cx);
        }
    }

    /// Lepaskan editor yang dipakai selama palet tampil.
    pub fn hide(&mut self) {
        self.context = Context::default();
        self.text = None;
        self.target = None;
        self.search_task = None;
    }

    /// Pasang index baru (selesai dibangun di background).
    pub fn set_index(&mut self, index: Arc<FileIndex>, cx: &mut gpui_kit::Context<Self>) {
        self.index = Some(index);
        if self.lists_index(cx) {
            let confirm = self.confirm_when_found;
            // Selama mencari, yang tampil masih hasil ketikan sebelumnya.
            self.search(!self.searching, cx);
            self.confirm_when_found = confirm;
        }
    }

    /// Apakah daftarnya berasal dari index, bukan file terakhir atau baris
    /// tujuan.
    fn lists_index(&self, cx: &App) -> bool {
        let query = self.input.read(cx).value();
        let query = query.trim();
        let recent = query.is_empty() && !self.context.recent.is_empty();
        self.context.folder.is_some() && !recent && !query.starts_with(':')
    }

    #[cfg(test)]
    pub fn results(&self) -> &[IndexMatch] {
        &self.results
    }

    /// Ketik `query` lalu Enter sebelum pencariannya sempat berjalan.
    #[cfg(test)]
    pub fn type_and_confirm(
        &mut self,
        query: &'static str,
        window: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        self.input
            .update(cx, |input, cx| input.set_value(query, window, cx));
        self.update_rows(cx);
        self.confirm_selected(cx);
    }

    /// Ketik `query` lalu klik baris `ix` yang masih tampil dari ketikan
    /// sebelumnya.
    #[cfg(test)]
    pub fn type_and_click(
        &mut self,
        query: &'static str,
        ix: usize,
        window: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        self.input
            .update(cx, |input, cx| input.set_value(query, window, cx));
        self.update_rows(cx);
        self.confirm(ix, cx);
    }

    /// Isi daftar menurut kolomnya: baris tujuan, file terakhir, atau hasil
    /// pencarian.
    fn update_rows(&mut self, cx: &mut gpui_kit::Context<Self>) {
        let query = self.input.read(cx).value().trim().to_string();
        self.search_task = None;
        self.searching = false;
        self.confirm_when_found = false;
        self.target = None;
        if let Some(position) = query.strip_prefix(':') {
            self.show_target(position, cx);
        } else if query.is_empty() && !self.context.recent.is_empty() {
            let recent = self.context.recent.iter().cloned();
            self.note = Some("Terakhir dibuka".into());
            self.set_results(recent.map(IndexMatch::unmatched).collect(), cx);
        } else if self.context.folder.is_none() {
            self.note = Some("Buka folder dulu untuk mencari file".into());
            self.set_results(Vec::new(), cx);
        } else {
            self.search(false, cx);
        }
    }

    /// Cari di index. Hasil lama dan keterangannya tampil sampai yang baru ada.
    /// `keep_selected` untuk pencarian ulang dengan ketikan yang sama.
    fn search(&mut self, keep_selected: bool, cx: &mut gpui_kit::Context<Self>) {
        self.searching = true;
        let Some(index) = self.index.clone() else {
            self.note = Some("Mengindeks file…".into());
            self.set_results(Vec::new(), cx);
            return;
        };
        let query = self.input.read(cx).value().trim().to_string();
        let task = cx
            .background_executor()
            .spawn(async move { index.search(&query, MAX_RESULTS) });
        self.search_task = Some(cx.spawn(async move |this, cx| {
            let results = task.await;
            let _ = this.update(cx, |this, cx| {
                let selected = this.results.get(this.selected).filter(|_| keep_selected);
                let selected = selected
                    .and_then(|old| results.iter().position(|result| result.path == old.path));
                this.note = results
                    .is_empty()
                    .then(|| "Tidak ada file yang cocok".into());
                this.searching = false;
                this.set_results(results, cx);
                if let Some(selected) = selected {
                    this.selected = selected;
                    this.scroll
                        .scroll_to_item(selected, ScrollStrategy::Nearest);
                }
                if std::mem::take(&mut this.confirm_when_found) {
                    this.confirm(this.selected, cx);
                }
            });
        }));
    }

    fn set_results(&mut self, results: Vec<IndexMatch>, cx: &mut gpui_kit::Context<Self>) {
        self.results = results;
        self.selected = 0;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    /// `position` adalah yang diketik sesudah `:`, mungkin belum lengkap. Baris
    /// dan kolom di luar isi file menuju yang terdekat.
    fn show_target(&mut self, position: &str, cx: &mut gpui_kit::Context<Self>) {
        self.note = None;
        match &self.context.document {
            None => self.note = Some("Buka file dulu untuk pindah ke baris tertentu".into()),
            Some(document) => {
                let text = self.text.get_or_insert_with(|| document.text(cx));
                let last = text.matches('\n').count();
                let typed = parse_line_column(position.trim_end().trim_end_matches(':'));
                self.target = typed.map(|typed| {
                    let line = (typed.line as usize).min(last);
                    let text = text.split('\n').nth(line).unwrap_or_default();
                    let text = text.trim_end_matches('\r');
                    let column = (typed.column as usize).min(text.chars().count());
                    TargetLine {
                        position: CursorPosition {
                            line: line as u32,
                            column: column as u32,
                        },
                        text: text.trim().chars().take(MAX_LINE_CHARS).collect(),
                    }
                });
                if self.target.is_none() {
                    let note = format!(
                        "Ketik nomor baris, 1 sampai {}. Kolom boleh ditambahkan, misalnya :16:25",
                        last + 1
                    );
                    self.note = Some(note.into());
                }
            }
        }
        self.set_results(Vec::new(), cx);
    }

    fn on_input_event(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.update_rows(cx),
            InputEvent::PressEnter { .. } => self.confirm_selected(cx),
            _ => {}
        }
    }

    /// Enter: selama pencarian berjalan, tunggu hasil ketikan terakhir.
    fn confirm_selected(&mut self, cx: &mut gpui_kit::Context<Self>) {
        if self.searching {
            self.confirm_when_found = true;
        } else {
            self.confirm(self.selected, cx);
        }
    }

    fn confirm(&mut self, ix: usize, cx: &mut gpui_kit::Context<Self>) {
        if let Some(target) = &self.target {
            cx.emit(QuickOpenEvent::GoTo(target.position));
        } else if let Some(result) = self.results.get(ix) {
            // Path di luar folder sudah absolut, dan `join` memakainya apa adanya.
            let folder = self.context.folder.as_ref();
            let folder = folder.map_or(Path::new(""), |(path, _)| path);
            cx.emit(QuickOpenEvent::Open(folder.join(&result.path)));
        }
    }

    fn move_selection(&mut self, delta: isize, cx: &mut gpui_kit::Context<Self>) {
        if self.results.is_empty() {
            return;
        }
        let len = self.results.len() as isize;
        self.selected = (self.selected as isize + delta).rem_euclid(len) as usize;
        self.scroll
            .scroll_to_item(self.selected, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn select_next(&mut self, _: &SelectNext, _: &mut Window, cx: &mut gpui_kit::Context<Self>) {
        self.move_selection(1, cx);
    }

    fn select_previous(
        &mut self,
        _: &SelectPrevious,
        _: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        self.move_selection(-1, cx);
    }

    fn dismiss(&mut self, _: &Dismiss, _: &mut Window, cx: &mut gpui_kit::Context<Self>) {
        cx.emit(QuickOpenEvent::Dismissed);
    }

    fn render_file(&self, ix: usize, cx: &mut gpui_kit::Context<Self>) -> Stateful<Div> {
        let theme = theme::active(cx);
        let result = &self.results[ix];
        let path = result.path.as_str();
        let name_start = path.rfind('/').map_or(0, |slash| slash + 1);
        let bold = HighlightStyle {
            color: Some(hsla(theme.colors.strong)),
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        };
        // Bagian `part` dari path, dengan huruf yang cocok ditebalkan.
        let text = |part: Range<usize>| {
            let matched = result.matched.iter().filter_map(|range| {
                let (start, end) = (range.start.max(part.start), range.end.min(part.end));
                (start < end).then(|| (start - part.start..end - part.start, bold))
            });
            let text = SharedString::from(path[part.clone()].to_string());
            StyledText::new(text).with_highlights(matched)
        };
        let mark = language_mark(kilat_syntax::detect(Path::new(path)), &theme);
        let name = text(name_start..path.len());
        let folder = text(0..name_start.saturating_sub(1));
        self.row(ix, (mark.text.into(), hsla(mark.color)), name, folder, cx)
    }

    fn render_target(
        &self,
        target: &TargetLine,
        cx: &mut gpui_kit::Context<Self>,
    ) -> Stateful<Div> {
        let (line, column) = (target.position.line + 1, target.position.column + 1);
        let name = match column {
            1 => format!("Ke baris {line}"),
            _ => format!("Ke baris {line}, kolom {column}"),
        };
        let mark = (line.to_string().into(), cx.theme().muted_foreground);
        self.row(0, mark, name, target.text.clone(), cx)
    }

    fn row(
        &self,
        ix: usize,
        (mark, mark_color): (SharedString, Hsla),
        name: impl IntoElement,
        detail: impl IntoElement,
        cx: &mut gpui_kit::Context<Self>,
    ) -> Stateful<Div> {
        let theme = theme::active(cx);
        let colors = &theme.colors;
        let selected = ix == self.selected;
        let (name_color, detail_color) = match selected {
            true => (colors.strong, colors.foreground),
            false => (colors.foreground, colors.muted),
        };
        let mark = div()
            .debug_selector(|| format!("palette-mark-{ix}"))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(22.))
            .min_w(px(22.))
            .px(px(2.))
            .rounded_md()
            .font_family(cx.theme().mono_font_family.clone())
            .font_weight(FontWeight::BOLD)
            .text_size(px(13.))
            .map(|el| match selected {
                true => el
                    .bg(hsla(colors.accent))
                    .text_color(hsla(theme.on_accent())),
                false => el.text_color(mark_color),
            })
            .child(mark);
        h_flex()
            .id(("palette-row", ix))
            .debug_selector(|| format!("palette-row-{ix}"))
            .w_full()
            .h(px(ROW_HEIGHT))
            .pl(px(9.))
            .pr_3()
            .rounded(px(7.))
            .text_sm()
            .text_color(hsla(name_color))
            .map(|row| match selected {
                true => row.bg(hsla(colors.raised)),
                false => row.hover(|style| style.bg(hsla(colors.line_highlight))),
            })
            .child(mark)
            .child(
                div()
                    .debug_selector(|| format!("palette-name-{ix}"))
                    .flex_none()
                    .max_w(relative(0.65))
                    .ml(px(9.))
                    .truncate()
                    .child(name),
            )
            .child(
                div()
                    .debug_selector(|| format!("palette-detail-{ix}"))
                    .flex_1()
                    .min_w_0()
                    .ml(px(10.))
                    .truncate()
                    .text_size(px(13.))
                    .text_color(hsla(detail_color))
                    .child(detail),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.confirm(ix, cx)))
    }

    fn render_list(&self, cx: &mut gpui_kit::Context<Self>) -> Option<Div> {
        let list = v_flex().debug_selector(|| "palette-list".into()).p_2();
        if let Some(target) = &self.target {
            return Some(list.flex_none().child(self.render_target(target, cx)));
        }
        let count = self.results.len();
        let rows = uniform_list(
            "palette-rows",
            count,
            cx.processor(|this, range: Range<usize>, _, cx| {
                range.map(|ix| this.render_file(ix, cx)).collect::<Vec<_>>()
            }),
        )
        .h(px((ROW_HEIGHT * count as f32).min(MAX_LIST_HEIGHT)))
        .min_h_0()
        .track_scroll(&self.scroll);
        (count > 0).then(|| list.min_h_0().child(rows))
    }

    /// Petunjuk tombol di bawah daftar.
    fn render_hints(&self, theme: &KilatThemeData) -> Div {
        let colors = &theme.colors;
        let hint = |key: &'static str, label: &'static str| {
            h_flex()
                .gap_1()
                .child(div().text_color(hsla(colors.strong)).child(key))
                .child(label)
        };
        h_flex()
            .debug_selector(|| "palette-hints".into())
            .flex_none()
            .flex_wrap()
            .gap_x(px(18.))
            .gap_y(px(2.))
            .px(px(18.))
            .pt(px(9.))
            .pb(px(10.))
            .border_t_1()
            .border_color(hsla(colors.raised))
            .text_xs()
            .line_height(px(18.))
            .text_color(hsla(colors.muted))
            .child(hint("↑ ↓", "pilih"))
            .child(hint("⏎", "buka"))
            .child(hint("esc", "tutup"))
            .when(self.context.document.is_some(), |hints| {
                hints.child(hint(":16", "ke baris 16").ml_auto())
            })
    }
}

/// Keybinding lokal. Konteks `QuickOpen > Input` supaya panah, Tab, dan Esc
/// tidak ditelan input satu baris. Tab memindahkan pilihan, bukan fokusnya ke
/// halaman di belakang palet.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", SelectNext, Some("QuickOpen > Input")),
        KeyBinding::new("up", SelectPrevious, Some("QuickOpen > Input")),
        KeyBinding::new("tab", SelectNext, Some("QuickOpen > Input")),
        KeyBinding::new("shift-tab", SelectPrevious, Some("QuickOpen > Input")),
        KeyBinding::new("ctrl-n", SelectNext, Some("QuickOpen > Input")),
        KeyBinding::new("ctrl-p", SelectPrevious, Some("QuickOpen > Input")),
        KeyBinding::new("escape", Dismiss, Some("QuickOpen > Input")),
        KeyBinding::new("escape", Dismiss, Some("QuickOpen")),
    ]);
}

impl Render for QuickOpen {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl IntoElement {
        let theme = theme::active(cx);
        let colors = &theme.colors;
        let viewport = window.viewport_size();
        let query = h_flex()
            .flex_none()
            .h(px(52.))
            .px(px(18.))
            .gap_3()
            .border_b_1()
            .border_color(hsla(colors.raised))
            .child(
                Icon::new(IconName::Search)
                    .with_size(px(18.))
                    .text_color(hsla(colors.muted)),
            )
            .child(
                Input::new(&self.input)
                    .appearance(false)
                    .flex_1()
                    .h_8()
                    .px_0()
                    .text_size(px(18.))
                    .text_color(hsla(colors.strong)),
            );
        let note = self.note.clone().map(|note| {
            div()
                .debug_selector(|| note.to_string())
                .flex_none()
                .px(px(18.))
                .pt(px(10.))
                .when(self.results.is_empty(), |el| el.pb(px(10.)))
                .text_xs()
                .line_height(px(18.))
                .text_color(hsla(colors.muted))
                .child(note.clone())
        });
        let border = hsla(colors.raised).blend(hsla(colors.strong).opacity(0.1));
        let palette = v_flex()
            .id("palette")
            .debug_selector(|| "palette".into())
            .w(px(640.).min(viewport.width - px(24.)))
            .max_h(viewport.height - px(TOP + 20.))
            .bg(hsla(colors.background))
            .border_1()
            .border_color(border)
            .rounded(px(14.))
            .shadow_lg()
            .overflow_hidden()
            // Fokusnya tetap di kolom isian.
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .child(query)
            .children(note)
            .children(self.render_list(cx))
            .child(self.render_hints(&theme));
        div()
            .id("palette-backdrop")
            .key_context("QuickOpen")
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::select_previous))
            .on_action(cx.listener(Self::dismiss))
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(0x0F_11_15_99))
            .flex()
            .justify_center()
            .items_start()
            .pt(px(TOP))
            // Halaman yang tampil mengambil fokusnya lewat `ClickedOutside`.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, event: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    // Klik kedua dari klik ganda yang membuka palet.
                    if event.click_count == 1 {
                        cx.emit(QuickOpenEvent::ClickedOutside);
                    }
                }),
            )
            .child(palette)
    }
}
