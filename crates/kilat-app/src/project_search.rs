//! Find in project (Cmd+Shift+F): panel di sidebar, hasil mengalir per file
//! begitu ditemukan, klik baris membuka file di baris dan kolomnya.

use std::{
    ops::Range,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use gpui_kit::component::{
    ActiveTheme as _, IconName, Selectable as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_search::{FileMatches, ProjectSearchOptions, SearchQuery, search_project};
use kilat_workspace::Workspace;

use crate::editor_pane::{ListTop, hold_rows};

const ROW_HEIGHT: f32 = 22.;
/// Jeda setelah ketikan terakhir sebelum pencarian dimulai.
const SEARCH_DEBOUNCE: Duration = Duration::from_millis(250);
/// Interval pengurasan hasil streaming ke UI.
const DRAIN_INTERVAL: Duration = Duration::from_millis(16);

pub enum ProjectSearchEvent {
    Open {
        path: PathBuf,
        line: u32,
        column: u32,
    },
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
    query: Entity<InputState>,
    regex: bool,
    case_sensitive: bool,
    files: Vec<FileMatches>,
    rows: Vec<ResultRow>,
    searching: bool,
    truncated: bool,
    error: Option<SharedString>,
    first_result: Option<Duration>,
    cancel: Arc<AtomicBool>,
    search_task: Option<Task<()>>,
    scroll: UniformListScrollHandle,
    list_top: ListTop,
    _subscription: Subscription,
}

impl EventEmitter<ProjectSearchEvent> for ProjectSearch {}

impl ProjectSearch {
    pub fn new(
        workspace: Option<Workspace>,
        respect_gitignore: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Cari di project"));
        let subscription = cx.subscribe_in(&query, window, Self::on_query_event);
        Self {
            workspace,
            respect_gitignore,
            query,
            regex: false,
            case_sensitive: false,
            files: Vec::new(),
            rows: Vec::new(),
            searching: false,
            truncated: false,
            error: None,
            first_result: None,
            cancel: Arc::new(AtomicBool::new(false)),
            search_task: None,
            scroll: UniformListScrollHandle::new(),
            list_top: ListTop::default(),
            _subscription: subscription,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.query.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }

    #[cfg(test)]
    pub fn files(&self) -> &[FileMatches] {
        &self.files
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
            InputEvent::PressEnter { .. } => self.start_search(Duration::ZERO, cx),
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
        // Hasil baru mulai dari baris pertama; diterapkan saat list-nya tampil.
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
        self.files.push(file);
    }

    pub(crate) fn open_row(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(row).copied() else {
            return;
        };
        let (file_ix, line) = match row {
            ResultRow::File(file_ix) => (file_ix, self.files[file_ix].lines.first()),
            ResultRow::Line(file_ix, line_ix) => (file_ix, self.files[file_ix].lines.get(line_ix)),
        };
        let Some(line) = line else {
            return;
        };
        cx.emit(ProjectSearchEvent::Open {
            path: self.files[file_ix].path.clone(),
            line: line.line,
            column: line.column,
        });
    }

    fn status(&self) -> SharedString {
        if let Some(error) = &self.error {
            return error.clone();
        }
        let lines: usize = self.files.iter().map(|file| file.lines.len()).sum();
        let more = if self.truncated { "+" } else { "" };
        let state = if self.searching { " (mencari…)" } else { "" };
        if self.files.is_empty() && !self.searching {
            if self.query_is_empty() {
                return "".into();
            }
            return "Tidak ada hasil".into();
        }
        format!("{lines}{more} hasil di {} file{state}", self.files.len()).into()
    }

    fn query_is_empty(&self) -> bool {
        self.rows.is_empty() && self.files.is_empty() && self.error.is_none() && !self.searching
    }

    fn render_row(&self, ix: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = cx.theme();
        let row = h_flex()
            .id(("project-search-row", ix))
            .debug_selector(|| format!("search-row-{ix}"))
            .h(px(ROW_HEIGHT))
            .w_full()
            .px_2()
            .gap_1()
            .text_sm()
            .hover(|style| style.bg(theme.list_hover))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_row(ix, cx)));
        match self.rows[ix] {
            ResultRow::File(file_ix) => {
                let file = &self.files[file_ix];
                let relative = self
                    .workspace
                    .as_ref()
                    .map(|ws| ws.relative(&file.path).display().to_string())
                    .unwrap_or_else(|| file.path.display().to_string());
                row.child(div().truncate().child(relative)).child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(file.lines.len().to_string()),
                )
            }
            ResultRow::Line(file_ix, line_ix) => {
                let line = &self.files[file_ix].lines[line_ix];
                let highlight = HighlightStyle {
                    background_color: Some(theme.selection),
                    font_weight: Some(FontWeight::BOLD),
                    ..Default::default()
                };
                let (text, ranges) = trim_leading(&line.text, &line.ranges);
                let styled = StyledText::new(text)
                    .with_highlights(ranges.into_iter().map(|range| (range, highlight)));
                row.pl_5()
                    .child(
                        div()
                            .flex_none()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(format!("{}", line.line + 1)),
                    )
                    .child(div().truncate().child(styled))
            }
        }
    }
}

/// Buang indentasi di depan supaya teks yang relevan terlihat, geser rentang.
fn trim_leading(text: &str, ranges: &[Range<usize>]) -> (String, Vec<Range<usize>>) {
    let trimmed = text.trim_start();
    let shift = text.len() - trimmed.len();
    let ranges = ranges
        .iter()
        .filter(|range| range.start >= shift)
        .map(|range| range.start - shift..range.end - shift)
        .collect();
    (trimmed.to_string(), ranges)
}

impl Render for ProjectSearch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let status = self.status();
        let count = self.rows.len();
        let hold = (count > 0).then(|| hold_rows(&self.scroll, &self.list_top));

        v_flex()
            .id("project-search")
            .size_full()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .child(
                v_flex()
                    .p_2()
                    .gap_1()
                    .child(Input::new(&self.query).small())
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                Button::new("project-case")
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::CaseSensitive)
                                    .selected(self.case_sensitive)
                                    .tooltip("Case-sensitive")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.case_sensitive = !this.case_sensitive;
                                        this.start_search(Duration::ZERO, cx);
                                    })),
                            )
                            .child(
                                Button::new("project-regex")
                                    .ghost()
                                    .xsmall()
                                    .label(".*")
                                    .selected(self.regex)
                                    .tooltip("Regex")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.regex = !this.regex;
                                        this.start_search(Duration::ZERO, cx);
                                    })),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .when(self.error.is_some(), |el| el.text_color(theme.danger))
                                    .when(self.error.is_none(), |el| {
                                        el.text_color(theme.muted_foreground)
                                    })
                                    .child(status),
                            ),
                    ),
            )
            .children(hold)
            .when(count > 0, |panel| {
                panel.child(
                    uniform_list(
                        "project-search-rows",
                        count,
                        cx.processor(|this, range: Range<usize>, _, cx| {
                            range.map(|ix| this.render_row(ix, cx)).collect::<Vec<_>>()
                        }),
                    )
                    .flex_1()
                    .track_scroll(&self.scroll),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::trim_leading;

    #[test]
    fn trim_shifts_ranges() {
        let (text, ranges) = trim_leading("    let x = 1;", &[4..7, 8..9]);
        assert_eq!(text, "let x = 1;");
        assert_eq!(ranges, vec![0..3, 4..5]);
    }
}
