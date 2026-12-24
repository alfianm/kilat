//! Cari di project (Cmd+Shift+F): halaman di kanan sidebar. Kolom isian dan
//! jumlah hasilnya ada di baris atas; hasilnya mengalir per file begitu
//! ditemukan. Enter atau klik membuka file di baris dan kolomnya.

use std::{
    collections::HashMap,
    ops::Range,
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, TitleBar, VirtualListScrollHandle,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
    input::{Input, InputEvent, InputState},
    tooltip::Tooltip,
    v_virtual_list,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_search::{FileMatches, LineMatch, ProjectSearchOptions, SearchQuery, search_project};
use kilat_syntax::detect;
use kilat_workspace::Workspace;

use crate::{
    language_mark::language_mark,
    search_colors::{FileStyles, Styles, file_styles, overlay},
    theme::{self, KilatTheme, hsla},
    top_bar,
};

const HEADING_HEIGHT: f32 = 40.;
/// Ruang kosong sesudah hasil terakhir.
const END_SPACE: f32 = 24.;
/// Jarak di kedua sisi nomor baris, sama dengan di editor.
const NUMBER_MARGIN: f32 = 6.;
/// Jeda setelah ketikan terakhir sebelum pencarian dimulai.
const SEARCH_DEBOUNCE: Duration = Duration::from_millis(250);
/// Interval pengurasan hasil streaming ke UI.
const DRAIN_INTERVAL: Duration = Duration::from_millis(16);
/// Tanda bahwa akhir barisnya terpotong, sama dengan milik `truncate`.
const ELLIPSIS: &str = "…";
/// File yang diwarnai bersamaan. Lebih dari satu supaya file besar tidak menahan
/// yang lain, tetapi sedikit karena file besar butuh ratusan MB selama dihitung.
const COLOR_TASKS: usize = 2;

actions!(project_search, [SelectNext, SelectPrevious, Dismiss]);

pub enum ProjectSearchEvent {
    Open {
        path: PathBuf,
        line: u32,
        column: u32,
    },
    /// Tombol tutup diklik.
    Dismissed,
}

/// Satu baris di daftar hasil: judul file atau satu baris cocok.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResultRow {
    File(usize),
    Line(usize, usize),
}

pub struct ProjectSearch {
    workspace: Option<Workspace>,
    respect_gitignore: bool,
    max_highlight_bytes: u64,
    query: Entity<InputState>,
    regex: bool,
    case_sensitive: bool,
    files: Vec<Arc<FileMatches>>,
    rows: Vec<ResultRow>,
    /// Warna hasil per file; `None` selama dihitung.
    colors: HashMap<usize, Option<FileStyles>>,
    /// Nomor isi `colors`, naik setiap kali dikosongkan.
    colors_version: usize,
    /// File yang sedang dihitung, juga yang hasilnya sudah tidak dipakai.
    color_tasks: usize,
    /// Hasil yang dibuka Enter: baris cocok, bukan judul file.
    selected: usize,
    searching: bool,
    truncated: bool,
    error: Option<SharedString>,
    first_result: Option<Duration>,
    cancel: Arc<AtomicBool>,
    search_task: Option<Task<()>>,
    scroll: VirtualListScrollHandle,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<ProjectSearchEvent> for ProjectSearch {}

impl ProjectSearch {
    pub fn new(
        workspace: Option<Workspace>,
        respect_gitignore: bool,
        max_highlight_bytes: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Cari di project"));
        let subscriptions = [
            cx.subscribe_in(&query, window, Self::on_query_event),
            cx.observe_global::<KilatTheme>(|this, cx| {
                this.forget_colors();
                cx.notify();
            }),
        ];
        Self {
            workspace,
            respect_gitignore,
            max_highlight_bytes,
            query,
            regex: false,
            case_sensitive: false,
            files: Vec::new(),
            rows: Vec::new(),
            colors: HashMap::new(),
            colors_version: 0,
            color_tasks: 0,
            selected: 1,
            searching: false,
            truncated: false,
            error: None,
            first_result: None,
            cancel: Arc::new(AtomicBool::new(false)),
            search_task: None,
            scroll: VirtualListScrollHandle::new(),
            _subscriptions: subscriptions,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.query.update(cx, |input, cx| input.focus(window, cx));
    }

    /// Isiannya terpilih semua, jadi ketikan berikutnya menggantinya.
    pub fn focus_and_select(&self, window: &mut Window, cx: &mut App) {
        self.focus(window, cx);
        self.query
            .update(cx, |input, cx| input.select_all(window, cx));
    }

    #[cfg(test)]
    pub fn selected(&self) -> usize {
        self.selected
    }

    #[cfg(test)]
    pub fn query_text(&self, cx: &App) -> String {
        self.query.read(cx).value().to_string()
    }

    fn on_query_event(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.start_search(SEARCH_DEBOUNCE, cx),
            // Belum ada hasil: jangan tunggu jeda ketikan.
            InputEvent::PressEnter { .. } if self.rows.is_empty() => {
                self.start_search(Duration::ZERO, cx)
            }
            InputEvent::PressEnter { .. } => self.open_row(self.selected, cx),
            _ => {}
        }
    }

    /// Batalkan pencarian berjalan lalu mulai baru (setelah `delay`).
    pub fn start_search(&mut self, delay: Duration, cx: &mut Context<Self>) {
        self.cancel.store(true, Ordering::Relaxed);
        let Some(root) = self.workspace.as_ref().map(|ws| ws.root().to_path_buf()) else {
            return;
        };
        let query = SearchQuery {
            pattern: self.query.read(cx).value().to_string(),
            regex: self.regex,
            case_sensitive: self.case_sensitive,
        };
        self.files.clear();
        self.rows.clear();
        self.forget_colors();
        // Hasil baru mulai dari baris pertama; diterapkan saat list-nya tampil.
        self.selected = 1;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.truncated = false;
        self.error = None;
        self.first_result = None;
        if query.pattern.trim().is_empty() {
            self.searching = false;
            self.search_task = None;
            cx.notify();
            return;
        }
        self.searching = true;
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = cancel.clone();
        let options = ProjectSearchOptions {
            respect_gitignore: self.respect_gitignore,
            ..ProjectSearchOptions::default()
        };
        cx.notify();

        self.search_task = Some(cx.spawn(async move |this, cx| {
            if !delay.is_zero() {
                cx.background_executor().timer(delay).await;
            }
            let started = Instant::now();
            // Thread walker menaruh hasil di buffer bersama; UI menguras buffer
            // tiap DRAIN_INTERVAL (tanpa wake lintas thread, update ter-batch).
            let buffer: Arc<Mutex<Vec<FileMatches>>> = Arc::default();
            let done = Arc::new(AtomicBool::new(false));
            let search = cx.background_executor().spawn({
                let buffer = buffer.clone();
                let done = done.clone();
                async move {
                    let result = search_project(&root, &query, options, &cancel, |file| {
                        if let Ok(mut buffer) = buffer.lock() {
                            buffer.push(file);
                        }
                    });
                    done.store(true, Ordering::Release);
                    result
                }
            });
            loop {
                let finished = done.load(Ordering::Acquire);
                let batch = buffer
                    .lock()
                    .map(|mut buffer| std::mem::take(&mut *buffer))
                    .unwrap_or_default();
                if !batch.is_empty() {
                    let pushed = this.update(cx, |this, cx| {
                        if this.first_result.is_none() {
                            let elapsed = started.elapsed();
                            tracing::info!(
                                first_result_ms = elapsed.as_millis(),
                                "find in project"
                            );
                            this.first_result = Some(elapsed);
                        }
                        for file in batch {
                            this.push_file(file);
                        }
                        cx.notify();
                    });
                    if pushed.is_err() {
                        return;
                    }
                }
                if finished {
                    break;
                }
                cx.background_executor().timer(DRAIN_INTERVAL).await;
            }
            let result = search.await;
            let _ = this.update(cx, |this, cx| {
                this.searching = false;
                match result {
                    Ok(stats) => {
                        this.truncated = stats.truncated;
                        tracing::info!(
                            files = stats.files_matched,
                            lines = stats.lines_matched,
                            total_ms = started.elapsed().as_millis(),
                            "find in project selesai"
                        );
                    }
                    Err(err) => this.error = Some(err.to_string().into()),
                }
                cx.notify();
            });
        }));
    }

    fn push_file(&mut self, file: FileMatches) {
        let file_ix = self.files.len();
        self.rows.push(ResultRow::File(file_ix));
        for line_ix in 0..file.lines.len() {
            self.rows.push(ResultRow::Line(file_ix, line_ix));
        }
        self.files.push(Arc::new(file));
    }

    /// Warnai file yang kodenya ada di baris `visible`, di background: teksnya
    /// sudah tampil lebih dulu. Dipanggil di setiap frame.
    fn color_visible(&mut self, visible: Range<usize>, cx: &mut Context<Self>) {
        for row in visible {
            let Some(&ResultRow::Line(ix, _)) = self.rows.get(row) else {
                continue;
            };
            if self.color_tasks == COLOR_TASKS || self.colors.contains_key(&ix) {
                continue;
            }
            self.color_tasks += 1;
            self.colors.insert(ix, None);
            let version = self.colors_version;
            let file = self.files[ix].clone();
            let max_bytes = self.max_highlight_bytes;
            let theme = theme::active(cx);
            let syntax = cx.theme().highlight_theme.clone();
            cx.spawn(async move |this, cx| {
                let styles = cx
                    .background_executor()
                    .spawn(async move { file_styles(&file, max_bytes, &theme, &syntax) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.color_tasks -= 1;
                    if version == this.colors_version {
                        this.colors.insert(ix, Some(styles.unwrap_or_default()));
                    }
                    // Frame berikutnya juga memulai file yang belum mendapat giliran.
                    cx.notify();
                });
            })
            .detach();
        }
    }

    /// Yang sedang dihitung dibuang saat selesai.
    fn forget_colors(&mut self) {
        self.colors.clear();
        self.colors_version += 1;
    }

    /// Warna kode di `row`; kosong selama belum dihitung.
    pub fn styles(&self, row: usize) -> Styles {
        let Some(ResultRow::Line(file_ix, line_ix)) = self.rows.get(row) else {
            return Styles::new();
        };
        let file = self.colors.get(file_ix).and_then(Option::as_ref);
        file.map(|file| file.line(*line_ix)).unwrap_or_default()
    }

    /// Buka hasil di `row`; judul file membuka hasil pertamanya.
    pub(crate) fn open_row(&mut self, row: usize, cx: &mut Context<Self>) {
        let row = row + usize::from(self.is_heading(row));
        let Some(ResultRow::Line(file_ix, line_ix)) = self.rows.get(row).copied() else {
            return;
        };
        self.selected = row;
        let file = &self.files[file_ix];
        let line = &file.lines[line_ix];
        cx.emit(ProjectSearchEvent::Open {
            path: file.path.clone(),
            line: line.line,
            column: line.column,
        });
        cx.notify();
    }

    fn is_heading(&self, row: usize) -> bool {
        matches!(self.rows.get(row), Some(ResultRow::File(_)))
    }

    /// Pindahkan pilihan melewati judul file, memutar di kedua ujung.
    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.rows.len() as isize;
        if len == 0 {
            return;
        }
        let step = |row: usize| (row as isize + delta).rem_euclid(len) as usize;
        let mut row = step(self.selected);
        while self.is_heading(row) {
            row = step(row);
        }
        // Naik ke hasil pertama sebuah file: judulnya ikut ditampilkan.
        let with_heading = row < self.selected && self.is_heading(row - 1);
        self.selected = row;
        self.scroll
            .scroll_to_item(row - usize::from(with_heading), ScrollStrategy::Nearest);
        cx.notify();
    }

    fn status(&self, cx: &App) -> String {
        if self.error.is_some() {
            return "Regex tidak valid".into();
        }
        let files = self.files.len();
        if files == 0 {
            let status = if self.searching {
                "Mencari…"
            } else if self.query.read(cx).value().trim().is_empty() {
                ""
            } else {
                "Tidak ada hasil"
            };
            return status.into();
        }
        let lines = self.rows.len() - files;
        let more = if self.truncated { "+" } else { "" };
        let state = if self.searching { " (mencari…)" } else { "" };
        format!("{lines}{more} hasil di {files} file{state}")
    }

    /// Baris atas halaman ini; `toggle` seperti di [`top_bar::page_start`].
    pub fn render_bar(
        &self,
        toggle: Option<Button>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TitleBar {
        let theme = theme::active(cx);
        let colors = &theme.colors;
        let mark = Icon::new(IconName::TextSearch).size_4();
        let field = h_flex()
            .debug_selector(|| "search-field".into())
            .w(px(520.))
            .min_w_0()
            .h_8()
            .pl(px(10.))
            .pr_1()
            .gap(px(2.))
            .rounded_lg()
            .border_1()
            .border_color(hsla(colors.accent))
            .bg(hsla(colors.sidebar))
            .text_color(hsla(colors.strong))
            // Menggeser mouse di sini memilih teks, bukan memindahkan window.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(Input::new(&self.query).appearance(false).h_6().px_0())
            .child(
                option_button("project-case", "Case-sensitive", self.case_sensitive, cx)
                    .icon(IconName::CaseSensitive)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.case_sensitive = !this.case_sensitive;
                        this.start_search(Duration::ZERO, cx);
                    })),
            )
            .child(
                option_button("project-regex", "Regex", self.regex, cx)
                    .label(".*")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.regex = !this.regex;
                        this.start_search(Duration::ZERO, cx);
                    })),
            );
        let status = self.status(cx);
        let status = div()
            .id("search-status")
            .debug_selector(|| status.clone())
            .flex_none()
            .ml(px(11.))
            .whitespace_nowrap()
            .text_size(px(13.))
            .font_features(top_bar::tabular())
            .when_some(self.error.clone(), |el, error| {
                el.tooltip(move |window, cx| Tooltip::new(error.clone()).build(window, cx))
            })
            .child(status);
        let close = top_bar::button("search-close", cx)
            .size(px(28.))
            .icon(IconName::Close)
            .accessibility_label("Tutup pencarian")
            .tooltip_with_action("Tutup", &Dismiss, Some("KilatWindow"))
            .debug_selector(|| "search-close".into())
            .on_click(cx.listener(|_, _, _, cx| cx.emit(ProjectSearchEvent::Dismissed)));
        let content = h_flex()
            .key_context("ProjectSearch")
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.move_selection(1, cx)))
            .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| this.move_selection(-1, cx)))
            .items_start()
            .pr_3()
            .child(top_bar::page_start(Some(mark), toggle, window, cx))
            // Teks di kolom isian dan jumlah hasil yang turun ke baris kedua
            // sama-sama mulai di tempat nama file.
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .ml(px(-11.))
                    .flex_wrap()
                    .gap_x(px(14.))
                    .gap_y_1()
                    .py(px(6.))
                    .child(field)
                    .child(status),
            )
            .child(top_bar::clickable(close, window, cx).ml_2().mt_2());
        top_bar::growing_bar(content, colors.background, window)
    }

    /// Angka yang disediakan untuk nomor baris, dihitung seperti di editor.
    fn digits(&self) -> usize {
        let last = self.files.iter().filter_map(|file| file.lines.last());
        let last = last.map(|line| line.line + 1).max().unwrap_or(1);
        (last.ilog10() as usize + 1).max(3)
    }

    fn render_row(
        &self,
        ix: usize,
        digits: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let numbers = measure("+".repeat(digits), window, cx).width();
        let code_left = numbers + px(2. * NUMBER_MARGIN);
        let row = match self.rows.get(ix) {
            Some(ResultRow::File(file_ix)) => {
                self.render_heading(ix, &self.files[*file_ix], code_left, cx)
            }
            Some(ResultRow::Line(file_ix, line_ix)) => {
                let line = &self.files[*file_ix].lines[*line_ix];
                let number = format!("{:>digits$}", line.line + 1);
                self.render_line(ix, line, number, code_left, window, cx)
            }
            None => return Empty.into_any_element(),
        };
        row.debug_selector(|| format!("search-row-{ix}"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_row(ix, cx)))
            .into_any_element()
    }

    fn render_heading(
        &self,
        ix: usize,
        file: &FileMatches,
        code_left: Pixels,
        cx: &App,
    ) -> Stateful<Div> {
        let theme = theme::active(cx);
        let colors = &theme.colors;
        let path = match &self.workspace {
            Some(workspace) => workspace.relative(&file.path),
            None => &file.path,
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let folder = path.parent().map(|folder| folder.display().to_string());
        let mark = language_mark(detect(&file.path), &theme);
        let small = || {
            div()
                .mt_px()
                .text_size(px(13.))
                .text_color(hsla(colors.muted))
        };
        let shown_path = path.display().to_string();
        h_flex()
            .id(("project-search-file", ix))
            .w_full()
            .h(px(HEADING_HEIGHT))
            .pt_3()
            .pb_px()
            .pr_5()
            .child(
                h_flex()
                    .debug_selector(|| format!("search-mark-{ix}"))
                    .flex_none()
                    .justify_end()
                    .w(code_left)
                    .pr(px(NUMBER_MARGIN))
                    .font_family(cx.theme().mono_font_family.clone())
                    .font_weight(FontWeight::BOLD)
                    .text_sm()
                    .text_color(hsla(mark.color))
                    .child(mark.text),
            )
            .child(
                div()
                    .debug_selector(|| format!("search-name-{ix}"))
                    .flex_none()
                    .max_w(relative(0.6))
                    .truncate()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(hsla(colors.strong))
                    .child(name.into_owned()),
            )
            .child(
                small()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .ml(px(10.))
                    .mr_5()
                    .children(folder),
            )
            .child(
                small()
                    .flex_none()
                    .font_features(top_bar::tabular())
                    .child(file.lines.len().to_string()),
            )
            .tooltip(move |window, cx| Tooltip::new(shown_path.clone()).build(window, cx))
    }

    fn render_line(
        &self,
        ix: usize,
        line: &LineMatch,
        number: String,
        code_left: Pixels,
        window: &mut Window,
        cx: &App,
    ) -> Stateful<Div> {
        let theme = theme::active(cx);
        let colors = &theme.colors;
        let selected = self.selected == ix;
        let (number_color, hover) = if selected {
            (colors.gutter_active, colors.line_highlight)
        } else {
            (colors.gutter, colors.row_hover)
        };
        let matches = line.ranges.iter().enumerate().map(|(ix, range)| {
            let (background, color) = if selected && ix == 0 {
                (colors.accent, theme.on_accent())
            } else {
                (colors.match_background, colors.match_text)
            };
            let style = HighlightStyle {
                color: Some(hsla(color)),
                background_color: Some(hsla(background)),
                ..Default::default()
            };
            (range.clone(), style)
        });
        let styles = overlay(&self.styles(ix), &matches.collect::<Styles>());
        // Lebar list di frame ini: sudah diketahui saat barisnya dibuat.
        let width = self.scroll.bounds().size.width - code_left - px(20.);
        let (text, styles) = shown_text(line, styles, width, window, cx);
        h_flex()
            .id(("project-search-line", ix))
            .w_full()
            .h(line_height(cx))
            .pr_5()
            .font_family(cx.theme().mono_font_family.clone())
            .text_size(cx.theme().mono_font_size)
            .line_height(line_height(cx))
            .when(selected, |row| row.bg(hsla(colors.line_highlight)))
            .hover(|style| style.bg(hsla(hover)))
            .child(
                div()
                    .flex_none()
                    .w(code_left)
                    .pl(px(NUMBER_MARGIN))
                    .whitespace_nowrap()
                    .text_color(hsla(number_color))
                    .child(number),
            )
            .child(
                div()
                    .debug_selector(|| format!("search-text-{ix}"))
                    .min_w_0()
                    .truncate()
                    .child(StyledText::new(text).with_highlights(styles)),
            )
    }
}

/// Pilihan pencarian di dalam kolom isian.
fn option_button(id: &'static str, label: &'static str, on: bool, cx: &App) -> Button {
    let colors = &theme::active(cx).colors;
    let (raised, hover) = (hsla(colors.raised), hsla(colors.guide));
    let style = ButtonCustomVariant::new(cx);
    let style = if on {
        let style = style.color(raised).foreground(hsla(colors.strong));
        style.hover(raised).active(raised)
    } else {
        style.hover(hover).active(hover)
    };
    Button::new(id)
        .custom(style)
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

/// Tinggi baris kode, sama dengan di editor.
fn line_height(cx: &App) -> Pixels {
    (cx.theme().mono_font_size * 1.5).round()
}

fn measure(text: impl Into<SharedString>, window: &Window, cx: &App) -> ShapedLine {
    let text = text.into();
    let run = TextRun {
        len: text.len(),
        font: font(cx.theme().mono_font_family.clone()),
        color: cx.theme().foreground,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text, cx.theme().mono_font_size, &[run], None)
}

/// Teks `line` dan `styles`-nya untuk kolom kode selebar `width`. Kalau
/// kecocokan pertama akan jatuh di tepi kanan atau di luarnya, teksnya dimulai
/// tidak jauh sebelum kecocokan itu.
fn shown_text(
    line: &LineMatch,
    styles: Styles,
    width: Pixels,
    window: &Window,
    cx: &App,
) -> (SharedString, Styles) {
    // Tab di tengah baris menjadi empat spasi: teks biasa tidak mengenal tab stop.
    let mut text = line.text.replace('\t', "    ");
    let place = |ix: usize| ix + 3 * line.text[..ix].matches('\t').count();
    let mut start = 0;
    if let Some(first) = line.ranges.first() {
        let layout = measure(text.clone(), window, cx);
        if layout.x_for_index(place(first.end)) > width * 0.8 {
            let left = layout.x_for_index(place(first.start)) - width * 0.45;
            // Di teks kanan-ke-kiri, huruf di kirinya bisa ada sesudahnya.
            start = layout
                .index_for_x(left)
                .unwrap_or(0)
                .min(place(first.start));
            text.drain(..start);
        }
    }
    // Dipotong di sini, bukan oleh `truncate`, yang lebih dulu membentuk seluruh
    // teksnya: setiap pergantian warna di teks yang dibentuk itu mahal.
    let whole = SharedString::from(text);
    let mut text = whole.clone();
    // Diukur dulu: `truncate_line` menjumlah lebar setiap huruf, padahal huruf
    // yang digabung, seperti emoji berwarna kulit, lebih sempit dari jumlah itu.
    if measure(whole.clone(), window, cx).width() > width {
        let font = font(cx.theme().mono_font_family.clone());
        let mut wrapper = cx
            .text_system()
            .line_wrapper(font, cx.theme().mono_font_size);
        text = wrapper
            .truncate_line(whole.clone(), width, ELLIPSIS, &[], TruncateFrom::End)
            .0;
    }
    // Kelebihan yang kurang dari satu piksel tidak dipotong.
    let end = match text == whole {
        true => text.len(),
        false => text.len() - ELLIPSIS.len(),
    };
    let styles = styles.into_iter().filter_map(|(range, style)| {
        let [left, right] = [range.start, range.end].map(|ix| place(ix).saturating_sub(start));
        // Tanda potongnya sewarna dengan huruf yang digantikannya.
        let right = if right > end { text.len() } else { right };
        (left < right && left <= end).then_some((left..right, style))
    });
    let styles = styles.collect();
    (text, styles)
}

/// Keybinding lokal halaman pencarian. Esc ditangani window, supaya tetap
/// bekerja setelah Tab memindahkan fokus ke sidebar.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", SelectNext, Some("ProjectSearch > Input")),
        KeyBinding::new("up", SelectPrevious, Some("ProjectSearch > Input")),
        KeyBinding::new("escape", Dismiss, Some("KilatWindow")),
    ]);
}

impl Render for ProjectSearch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let heights = self.rows.iter().map(|row| match row {
            ResultRow::File(_) => px(HEADING_HEIGHT),
            ResultRow::Line(..) => line_height(cx),
        });
        let sizes: Vec<_> = heights
            .chain([px(END_SPACE)])
            .map(|height| size(px(0.), height))
            .collect();
        let digits = self.digits();
        div()
            .id("project-search")
            .size_full()
            .when(!self.rows.is_empty(), |page| {
                page.child(
                    v_virtual_list(
                        cx.entity(),
                        "project-search-rows",
                        Rc::new(sizes),
                        move |this, range, window, cx| {
                            this.color_visible(range.clone(), cx);
                            range
                                .map(|ix| this.render_row(ix, digits, window, cx))
                                .collect::<Vec<_>>()
                        },
                    )
                    .track_scroll(&self.scroll),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui_apple::AppleTextSystem;
    use gpui_kit::{
        AppContext as _, Empty, HeadlessAppContext, HighlightStyle, TestAppContext, px, size,
    };
    use kilat_search::LineMatch;

    use super::{ELLIPSIS, measure, shown_text};

    /// AC T25: kecocokan pertama terlihat di lebar berapa pun. Kalau depannya
    /// terpotong, sebagian teks sebelum kecocokan itu tetap terlihat. AC T26:
    /// setiap potongan teks tetap bergaya sama, dan yang di luar lebarnya tidak
    /// ikut dibentuk.
    #[gpui_kit::test]
    fn long_lines_are_cut_around_the_match(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let vcx = cx.add_empty_window();
        for before in [0, 10, 30, 90, 200] {
            let texts = [
                &("é".repeat(before) + "\t"),
                "needle",
                &("\t".to_owned() + &"x".repeat(100)),
                "needle",
                ";",
            ];
            // Bergaya sendiri-sendiri; `fade_out`-nya nomor potongannya.
            let mut end = 0;
            let pieces = texts.iter().enumerate().map(|(ix, text)| {
                let start = end;
                end += text.len();
                let style = HighlightStyle {
                    fade_out: Some(ix as f32),
                    ..Default::default()
                };
                (start..end, style)
            });
            let pieces: Vec<_> = pieces.collect();
            let line = LineMatch {
                text: texts.concat(),
                ranges: vec![pieces[1].0.clone(), pieces[3].0.clone()],
                ..Default::default()
            };
            let whole = line.text.replace('\t', "    ");
            // GPUI membiarkan teks yang kelebihannya kurang dari satu piksel.
            let fits = vcx.update(|window, cx| measure(whole.clone(), window, cx).width());
            let widths = [120., 300., 800., 2000.].map(px);
            for width in widths
                .into_iter()
                .chain([-0.5, 0., 0.5, 1.5].map(|it| fits - px(it)))
            {
                vcx.update(|window, cx| {
                    let (text, styles) = shown_text(&line, pieces.clone(), width, window, cx);
                    let layout = measure(text.clone(), window, cx);
                    let step = format!("{before} huruf, lebar {width}: {text}");
                    let shown = text.strip_suffix(ELLIPSIS).unwrap_or(&text);
                    assert!(whole.contains(shown), "{step}");
                    assert_eq!(shown.len() == text.len(), whole.ends_with(shown), "{step}");
                    assert!(layout.width() < width + px(1.), "{step}");
                    // Spasi di depan tanda potong, paling banyak satu tab, dibuang.
                    let full = layout.width() > width - px(60.);
                    assert!(full || shown.len() == text.len(), "{step}");

                    let mut end = 0;
                    for (range, style) in &styles {
                        assert_eq!(range.start, end, "{step}");
                        end = range.end;
                        let piece = texts[style.fade_out.unwrap() as usize].replace('\t', "    ");
                        let shown = text[range.clone()].trim_end_matches(ELLIPSIS);
                        assert!(piece.contains(shown), "{step}");
                    }
                    assert_eq!(end, text.len(), "{step}");
                    let first = styles.iter().find(|(_, style)| style.fade_out == Some(1.));
                    let first = first.unwrap().0.clone();
                    assert_eq!(&text[first.clone()], "needle", "{step}");
                    let left = layout.x_for_index(first.start);
                    assert!(whole.starts_with(shown) || left > width * 0.25, "{step}");
                });
            }
        }
    }

    /// Huruf yang digabung, seperti emoji berwarna kulit, lebih sempit daripada
    /// jumlah lebar bagian-bagiannya. Hanya CoreText asli yang menggabungkannya.
    #[test]
    fn text_that_fits_is_not_cut() {
        let mut cx = HeadlessAppContext::new(Arc::new(AppleTextSystem::new()));
        cx.update(gpui_kit::init);
        let window = cx
            .open_window(size(px(100.), px(100.)), |_, cx| cx.new(|_| Empty))
            .unwrap();
        for text in ["👋🏻 needle", "🇮🇩 needle", "e\u{301} needle"] {
            let line = LineMatch {
                text: text.into(),
                ..Default::default()
            };
            let shown = cx.update_window(window.into(), |_, window, cx| {
                let width = measure(text, window, cx).width();
                shown_text(&line, Vec::new(), width, window, cx).0
            });
            assert_eq!(shown.unwrap(), text);
        }
    }
}
