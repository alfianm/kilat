//! Sidebar file tree: list datar virtual di atas `kilat_workspace::FileTree`.
//! Folder dibaca di background saat pertama kali dibuka.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    rc::Rc,
};

use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, WindowExt as _, h_flex,
    input::{Input, InputState},
    menu::ContextMenuExt as _,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_workspace::{EntryKind, FileTree, Row, Workspace};

use crate::{DeleteEntry, NewFile, NewFolder, RenameEntry, RevealInFinder};

const ROW_HEIGHT: f32 = 22.;
const INDENT: f32 = 12.;

pub enum FileTreeEvent {
    /// Klik tunggal = `permanent: false` (tab preview); klik ganda = permanen.
    Open { path: PathBuf, permanent: bool },
    /// File/folder diganti nama: tab yang terbuka ikut pindah.
    Renamed { from: PathBuf, to: PathBuf },
    /// File/folder dipindah ke Trash: tab di dalamnya ditutup.
    Trashed(PathBuf),
}

/// Operasi yang menunggu nama dari dialog.
#[derive(Clone)]
pub(crate) enum NameOp {
    NewFile { dir: PathBuf },
    NewFolder { dir: PathBuf },
    Rename { path: PathBuf },
}

pub struct FileTreeView {
    workspace: Option<Workspace>,
    tree: FileTree,
    rows: Rc<Vec<Row>>,
    pub(crate) selected: Option<PathBuf>,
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

    /// Path berubah di disk (watcher): baca ulang folder yang terdampak dan
    /// sudah dimuat. Perubahan `.gitignore` membaca ulang semua folder.
    pub fn on_disk_change(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let Some(workspace) = self.workspace.clone() else {
            return;
        };
        if paths
            .iter()
            .any(|path| path.file_name().is_some_and(|name| name == ".gitignore"))
        {
            workspace.rules().invalidate();
            self.refresh(cx);
            return;
        }
        let mut dirs: Vec<PathBuf> = paths
            .iter()
            .filter_map(|path| path.parent().map(Path::to_path_buf))
            .filter(|dir| self.tree.is_loaded(dir))
            .collect();
        dirs.sort();
        dirs.dedup();
        for dir in dirs {
            let parent_ignored = self
                .tree
                .entry(&dir)
                .map(|entry| entry.ignored)
                .unwrap_or(false);
            self.load_dir(dir, parent_ignored, cx);
        }
    }

    /// Baca ulang semua folder yang sudah dimuat.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        for dir in self.tree.loaded_dirs() {
            let parent_ignored = self
                .tree
                .entry(&dir)
                .map(|entry| entry.ignored)
                .unwrap_or(false);
            self.load_dir(dir, parent_ignored, cx);
        }
    }

    /// Folder tujuan file/folder baru: entri terpilih kalau folder, induknya
    /// kalau file, selain itu root.
    fn target_dir(&self) -> Option<PathBuf> {
        let workspace = self.workspace.as_ref()?;
        let Some(selected) = self.selected.as_ref() else {
            return Some(workspace.root().to_path_buf());
        };
        match self.tree.entry(selected) {
            Some(entry) if entry.is_dir() => Some(entry.path.clone()),
            _ => selected
                .parent()
                .map(Path::to_path_buf)
                .filter(|dir| workspace.contains(dir))
                .or_else(|| Some(workspace.root().to_path_buf())),
        }
    }

    pub fn new_file(&mut self, _: &NewFile, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dir) = self.target_dir() {
            self.prompt_name("File baru", "", NameOp::NewFile { dir }, window, cx);
        }
    }

    fn new_folder(&mut self, _: &NewFolder, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dir) = self.target_dir() {
            self.prompt_name("Folder baru", "", NameOp::NewFolder { dir }, window, cx);
        }
    }

    fn rename_entry(&mut self, _: &RenameEntry, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.selected.clone() else {
            return;
        };
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.prompt_name("Ganti nama", &name, NameOp::Rename { path }, window, cx);
    }

    fn delete_entry(&mut self, _: &DeleteEntry, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(workspace), Some(path)) = (self.workspace.clone(), self.selected.clone()) else {
            return;
        };
        let name = workspace.relative(&path).display().to_string();
        let answer = window.prompt(
            PromptLevel::Warning,
            &format!("Pindahkan {name} ke Trash?"),
            Some("File bisa dipulihkan dari Trash."),
            &["Pindahkan ke Trash", "Batal"],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            let _ = this.update_in(cx, |this, window, cx| {
                match workspace.move_to_trash(&path) {
                    Ok(()) => {
                        tracing::info!(path = %path.display(), "dipindah ke Trash");
                        this.selected = None;
                        this.reload_parent(&path, cx);
                        cx.emit(FileTreeEvent::Trashed(path.clone()));
                    }
                    Err(err) => window.push_notification(err.to_string(), cx),
                }
            });
        })
        .detach();
    }

    fn reveal_in_finder(&mut self, _: &RevealInFinder, _: &mut Window, cx: &mut Context<Self>) {
        let path = self
            .selected
            .clone()
            .or_else(|| self.workspace.as_ref().map(|ws| ws.root().to_path_buf()));
        if let Some(path) = path {
            cx.reveal_path(&path);
        }
    }

    fn prompt_name(
        &mut self,
        title: &'static str,
        initial: &str,
        op: NameOp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(initial.to_string()));
        input.update(cx, |input, cx| input.focus(window, cx));
        let view = cx.weak_entity();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let input = input.clone();
            let view = view.clone();
            let op = op.clone();
            dialog
                .title(title)
                .child(Input::new(&input))
                .show_cancel(true)
                .on_ok(move |_, window, cx| {
                    let name = input.read(cx).value().trim().to_string();
                    let op = op.clone();
                    let _ = view.update(cx, |this, cx| this.apply_name_op(op, &name, window, cx));
                    true
                })
        });
    }

    pub(crate) fn apply_name_op(
        &mut self,
        op: NameOp,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(workspace) = self.workspace.clone() else {
            return;
        };
        let result = match &op {
            NameOp::NewFile { dir } => workspace.create_file(dir, name),
            NameOp::NewFolder { dir } => workspace.create_dir(dir, name),
            NameOp::Rename { path } => workspace.rename(path, name),
        };
        let path = match result {
            Ok(path) => path,
            Err(err) => {
                window.push_notification(err.to_string(), cx);
                return;
            }
        };
        tracing::info!(path = %path.display(), "operasi file selesai");
        if let Some(parent) = path.parent()
            && parent != workspace.root()
            && !self.tree.is_expanded(parent)
        {
            self.tree.toggle(parent);
        }
        self.reload_parent(&path, cx);
        self.selected = Some(path.clone());
        match op {
            NameOp::NewFile { .. } => cx.emit(FileTreeEvent::Open {
                path,
                permanent: true,
            }),
            NameOp::NewFolder { .. } => {}
            NameOp::Rename { path: from } => {
                if from.parent() != path.parent() {
                    self.reload_parent(&from, cx);
                }
                cx.emit(FileTreeEvent::Renamed { from, to: path });
            }
        }
        cx.notify();
    }

    /// Baca ulang folder induk `path`.
    fn reload_parent(&mut self, path: &Path, cx: &mut Context<Self>) {
        let Some(parent) = path.parent() else {
            return;
        };
        let parent_ignored = self
            .tree
            .entry(parent)
            .map(|entry| entry.ignored)
            .unwrap_or(false);
        self.tree.invalidate(parent);
        self.load_dir(parent.to_path_buf(), parent_ignored, cx);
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
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                    if let Some(row) = this.rows.get(ix) {
                        this.selected = Some(row.entry.path.clone());
                        cx.notify();
                    }
                }),
            )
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

        let focus = self.focus_handle.clone();
        v_flex()
            .id("file-tree")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::new_file))
            .on_action(cx.listener(Self::new_folder))
            .on_action(cx.listener(Self::rename_entry))
            .on_action(cx.listener(Self::delete_entry))
            .on_action(cx.listener(Self::reveal_in_finder))
            .context_menu(move |menu, _, _| {
                menu.action_context(focus.clone())
                    .menu("File Baru…", Box::new(NewFile))
                    .menu("Folder Baru…", Box::new(NewFolder))
                    .separator()
                    .menu("Ganti Nama…", Box::new(RenameEntry))
                    .menu("Pindahkan ke Trash", Box::new(DeleteEntry))
                    .separator()
                    .menu("Tampilkan di Finder", Box::new(RevealInFinder))
            })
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
            cx.subscribe(&tree, move |_, event: &FileTreeEvent, _| {
                if let FileTreeEvent::Open { path, permanent } = event {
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

    #[gpui_kit::test]
    fn disk_changes_refresh_loaded_folders(cx: &mut TestAppContext) {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("a.txt"), "").unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let root = workspace.root().to_path_buf();
        let tree = cx.new(|cx| FileTreeView::new(Some(workspace), cx));
        cx.run_until_parked();

        fs::write(root.join("b.txt"), "").unwrap();
        tree.update(cx, |view, cx| {
            view.on_disk_change(&[root.join("b.txt")], cx)
        });
        cx.run_until_parked();
        tree.read_with(cx, |view, _| {
            let names: Vec<_> = view.rows.iter().map(|row| row.entry.name.clone()).collect();
            assert_eq!(names, vec!["a.txt", "b.txt"]);
        });

        // .gitignore berubah → aturan dibaca ulang, entri ditandai ignored.
        fs::write(root.join(".gitignore"), "b.txt\n").unwrap();
        tree.update(cx, |view, cx| {
            view.on_disk_change(&[root.join(".gitignore")], cx)
        });
        cx.run_until_parked();
        tree.read_with(cx, |view, _| {
            let b = view
                .rows
                .iter()
                .find(|row| row.entry.name == "b.txt")
                .unwrap();
            assert!(b.entry.ignored);
        });
    }
}
