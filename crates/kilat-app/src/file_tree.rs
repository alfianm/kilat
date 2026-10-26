//! Sidebar file tree: list datar virtual di atas `kilat_workspace::FileTree`.
//! Folder dibaca di background saat pertama kali dibuka.

use std::{collections::HashSet, path::PathBuf, rc::Rc};

use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_workspace::{EntryKind, FileTree, Row, Workspace};

const ROW_HEIGHT: f32 = 22.;
const INDENT: f32 = 12.;

pub enum FileTreeEvent {
    /// Klik tunggal = `permanent: false` (tab preview); klik ganda = permanen.
    Open { path: PathBuf, permanent: bool },
}

pub struct FileTreeView {
    workspace: Option<Workspace>,
    tree: FileTree,
    rows: Rc<Vec<Row>>,
    selected: Option<PathBuf>,
    loading: HashSet<PathBuf>,
    scroll: UniformListScrollHandle,
    focus_handle: FocusHandle,
}

impl EventEmitter<FileTreeEvent> for FileTreeView {}

impl Focusable for FileTreeView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl FileTreeView {
    pub fn new(workspace: Option<Workspace>, cx: &mut Context<Self>) -> Self {
        let root = workspace
            .as_ref()
            .map(|ws| ws.root().to_path_buf())
            .unwrap_or_default();
        let mut this = Self {
            workspace,
            tree: FileTree::new(root.clone()),
            rows: Rc::new(Vec::new()),
            selected: None,
            loading: HashSet::new(),
            scroll: UniformListScrollHandle::new(),
            focus_handle: cx.focus_handle(),
        };
        if this.workspace.is_some() {
            this.load_dir(root, false, cx);
        }
        this
    }

    /// Tandai `path` sebagai entri terpilih (mengikuti tab aktif).
    pub fn select(&mut self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.selected != path {
            self.selected = path;
            cx.notify();
        }
    }

    fn load_dir(&mut self, dir: PathBuf, parent_ignored: bool, cx: &mut Context<Self>) {
        let Some(workspace) = self.workspace.clone() else {
            return;
        };
        if !self.loading.insert(dir.clone()) {
            return;
        }
        let task_dir = dir.clone();
        let task = cx
            .background_executor()
            .spawn(async move { workspace.list(&task_dir, parent_ignored) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.loading.remove(&dir);
                match result {
                    Ok(entries) => this.tree.set_children(dir, entries),
                    Err(err) => tracing::warn!("gagal membaca folder: {err}"),
                }
                this.rebuild_rows();
                cx.notify();
            });
        })
        .detach();
    }

    fn rebuild_rows(&mut self) {
        self.rows = Rc::new(self.tree.visible_rows());
    }

    /// Klik baris: folder dibuka/ditutup, file memancarkan [`FileTreeEvent::Open`].
    fn activate_row(&mut self, ix: usize, click_count: usize, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(ix).cloned() else {
            return;
        };
        let entry = row.entry;
        self.selected = Some(entry.path.clone());
        match entry.kind {
            EntryKind::Dir => {
                if self.tree.toggle(&entry.path) {
                    self.load_dir(entry.path.clone(), entry.ignored, cx);
                }
                self.rebuild_rows();
            }
            EntryKind::File => cx.emit(FileTreeEvent::Open {
                path: entry.path,
                permanent: click_count >= 2,
            }),
            EntryKind::ExternalSymlink => {
                tracing::info!(
                    path = %entry.path.display(),
                    "symlink keluar workspace atau rusak, tidak diikuti"
                );
            }
        }
        cx.notify();
    }

    fn render_row(&self, ix: usize, row: &Row, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = cx.theme();
        let entry = &row.entry;
        let selected = self.selected.as_deref() == Some(entry.path.as_path());
        let icon = match entry.kind {
            EntryKind::Dir if row.expanded => IconName::FolderOpen,
            EntryKind::Dir => IconName::Folder,
            EntryKind::File => IconName::File,
            EntryKind::ExternalSymlink => IconName::ExternalLink,
        };
        let chevron = match entry.kind {
            EntryKind::Dir if row.expanded => Some(IconName::ChevronDown),
            EntryKind::Dir => Some(IconName::ChevronRight),
            _ => None,
        };

        h_flex()
            .id(("file-tree-row", ix))
            .h(px(ROW_HEIGHT))
            .w_full()
            .pl(px(6. + INDENT * row.depth as f32))
            .pr_2()
            .gap_1()
            .text_sm()
            .when(entry.ignored, |row| row.opacity(0.5))
            .when(selected, |row| row.bg(theme.list_active))
            .hover(|style| style.bg(theme.list_hover))
            .child(
                div()
                    .w(px(14.))
                    .flex_none()
                    .when_some(chevron, |el, chevron| {
                        el.child(
                            Icon::new(chevron)
                                .xsmall()
                                .text_color(theme.muted_foreground),
                        )
                    }),
            )
            .child(Icon::new(icon).small().text_color(theme.muted_foreground))
            .child(
                div()
                    .truncate()
                    .when(entry.is_symlink, |el| el.italic())
                    .child(entry.name.clone()),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.activate_row(ix, event.click_count(), cx);
            }))
    }
}

impl Render for FileTreeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let header = self
            .workspace
            .as_ref()
            .map(|ws| ws.name().to_uppercase())
            .unwrap_or_else(|| "TIDAK ADA FOLDER".to_string());
        let rows = self.rows.clone();

        v_flex()
            .id("file-tree")
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .child(
                div()
                    .px_3()
                    .py_1p5()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(header),
            )
            .child(
                uniform_list(
                    "file-tree-rows",
                    rows.len(),
                    cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                        range
                            .filter_map(|ix| rows.get(ix).map(|row| this.render_row(ix, row, cx)))
                            .collect::<Vec<_>>()
                    }),
                )
                .flex_1()
                .track_scroll(&self.scroll),
            )
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, fs, path::PathBuf, rc::Rc};

    use gpui_kit::{AppContext as _, TestAppContext};
    use kilat_workspace::Workspace;

    use super::{FileTreeEvent, FileTreeView};

    fn names(view: &FileTreeView) -> Vec<(String, usize, bool)> {
        view.rows
            .iter()
            .map(|row| (row.entry.name.clone(), row.depth, row.entry.ignored))
            .collect()
    }

    #[gpui_kit::test]
    fn lazy_tree_expands_and_opens_files(cx: &mut TestAppContext) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::write(root.join(".gitignore"), "build/\n").unwrap();
        fs::create_dir_all(root.join("build")).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(root.join("README.md"), "# x").unwrap();
        let workspace = Workspace::open(root, true).unwrap();
        let canonical = workspace.root().to_path_buf();

        let tree = cx.new(|cx| FileTreeView::new(Some(workspace), cx));
        cx.run_until_parked();
        tree.read_with(cx, |view, _| {
            assert_eq!(
                names(view),
                vec![
                    ("build".into(), 0, true),
                    ("src".into(), 0, false),
                    (".gitignore".into(), 0, false),
                    ("README.md".into(), 0, false),
                ]
            );
            assert!(
                !view.tree.is_loaded(&canonical.join("src")),
                "folder belum dibaca"
            );
        });

        let opened: Rc<RefCell<Vec<(PathBuf, bool)>>> = Rc::default();
        let sink = opened.clone();
        cx.update(|cx| {
            cx.subscribe(&tree, move |_, event: &FileTreeEvent, _| match event {
                FileTreeEvent::Open { path, permanent } => {
                    sink.borrow_mut().push((path.clone(), *permanent));
                }
            })
            .detach();
        });

        tree.update(cx, |view, cx| view.activate_row(1, 1, cx));
        cx.run_until_parked();
        tree.read_with(cx, |view, _| {
            assert_eq!(view.rows[2].entry.name, "main.rs");
            assert_eq!(view.rows[2].depth, 1);
        });

        tree.update(cx, |view, cx| view.activate_row(2, 1, cx));
        tree.update(cx, |view, cx| view.activate_row(2, 2, cx));
        cx.run_until_parked();
        let main_rs = canonical.join("src/main.rs");
        assert_eq!(
            opened.borrow().as_slice(),
            &[(main_rs.clone(), false), (main_rs, true)]
        );

        // Tutup folder lagi.
        tree.update(cx, |view, cx| view.activate_row(1, 1, cx));
        tree.read_with(cx, |view, _| assert_eq!(view.rows.len(), 4));
    }
}
