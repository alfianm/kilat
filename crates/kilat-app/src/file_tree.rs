//! Sidebar file tree: list datar virtual di atas `kilat_workspace::FileTree`.
//! Folder dibaca di background saat pertama kali dibuka.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    rc::Rc,
};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputState},
    menu::ContextMenuExt as _,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use kilat_syntax::detect;
use kilat_theme::Theme as KilatThemeData;
use kilat_workspace::{Entry, EntryKind, FileTree, Row, Workspace};

use crate::{
    DeleteEntry, NewFile, NewFolder, RenameEntry, RevealInFinder,
    editor_pane::{ListTop, hold_rows},
    language_mark::{LanguageMark, language_mark},
    theme::{self, hsla},
};

const ROW_HEIGHT: f32 = 28.;
/// Jarak menjorok per tingkat folder.
const INDENT: f32 = 16.;
/// Dari tepi baris ke kotak tanda di tingkat teratas.
const ROW_PADDING: f32 = 7.;
/// Sisi kotak berisi tanda bahasa atau ikon.
const LEAD_SIZE: f32 = 20.;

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
    /// `None` selama barisnya belum ditahan.
    list_top: Option<ListTop>,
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
            list_top: None,
            focus_handle: cx.focus_handle(),
        };
        if this.workspace.is_some() {
            this.load_dir(root, false, cx);
        }
        this
    }

    /// Mulai sekarang barisnya diam di layar saat daftar Terbuka di atasnya
    /// berubah. Belum berlaku selama tree masih kosong.
    pub fn start_holding_rows(&mut self) {
        if self.list_top.is_none() && !self.rows.is_empty() {
            self.list_top = Some(ListTop::default());
        }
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
        let name_input = input.clone();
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
                    // Ditutup di sini, bukan lewat `true` yang mengembalikan
                    // fokus 250 ms kemudian: file baru sudah terbuka saat itu.
                    window.close_dialog(cx);
                    let _ = view.update(cx, |this, cx| this.apply_name_op(op, &name, window, cx));
                    false
                })
        });
        // Sesudah dialog dibuka: dialog mengambil fokus, dan mengembalikannya
        // ke pemilik sebelumnya saat ditutup.
        name_input.update(cx, |input, cx| input.focus(window, cx));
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

    /// Klik `path` di tree; folder yang belum dibaca selesai dimuat di background.
    #[cfg(test)]
    pub(crate) fn click(&mut self, path: &Path, cx: &mut Context<Self>) {
        let ix = self.rows.iter().position(|row| row.entry.path == path);
        self.activate_row(ix.unwrap(), 1, cx);
    }

    fn render_row(
        &self,
        ix: usize,
        row: &Row,
        theme: &KilatThemeData,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let entry = &row.entry;
        let colors = &theme.colors;
        let selected = self.selected.as_deref() == Some(entry.path.as_path());
        let (name_color, hover) = if selected {
            (colors.strong, colors.row_active)
        } else {
            (colors.foreground, colors.row_hover)
        };
        let lead_box = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(LEAD_SIZE))
            .debug_selector(|| format!("tree-lead-{ix}"));
        let lead_box = match lead(entry, row.expanded, theme) {
            Lead::Icon(icon) => {
                lead_box.child(Icon::new(icon).small().text_color(hsla(colors.muted)))
            }
            Lead::Mark(mark) => lead_box
                .font_family(cx.theme().mono_font_family.clone())
                .font_weight(FontWeight::BOLD)
                .text_xs()
                .text_color(hsla(mark.color))
                .child(mark.text),
        };

        // Baris bisa diklik selebar sidebar; hanya latarnya yang mulai 8 px dari
        // tepi.
        div()
            .id(("file-tree-row", ix))
            .group("file-tree-row")
            .pl_2()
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
            .child(
                h_flex()
                    .debug_selector(|| format!("tree-row-{ix}"))
                    .relative()
                    .h(px(ROW_HEIGHT))
                    .pl(px(ROW_PADDING + INDENT * row.depth as f32))
                    .pr_2()
                    .rounded_l_md()
                    .text_sm()
                    .text_color(hsla(name_color))
                    .when(selected, |el| el.bg(hsla(colors.row_active)))
                    .group_hover("file-tree-row", |style| style.bg(hsla(hover)))
                    .children((0..row.depth).map(|level| {
                        div()
                            .debug_selector(|| format!("tree-guide-{ix}-{level}"))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(px(ROW_PADDING + LEAD_SIZE / 2. + INDENT * level as f32))
                            .w(px(1.))
                            .bg(hsla(colors.guide))
                    }))
                    .child(
                        // Yang redup hanya tanda dan namanya, supaya garis
                        // indentasi tidak putus di baris yang di-ignore.
                        h_flex()
                            .min_w_0()
                            .gap(px(7.))
                            .when(entry.ignored, |el| el.opacity(0.5))
                            .child(lead_box)
                            .child(
                                div()
                                    .truncate()
                                    .when(entry.is_symlink, |el| el.italic())
                                    .child(entry.name.clone()),
                            ),
                    ),
            )
    }

    /// Judul bagian dengan tombol File baru dan Folder baru.
    fn render_header(&self, cx: &mut Context<Self>) -> Div {
        let header = h_flex()
            .flex_none()
            .h(px(28.))
            .mt_3()
            .pl_4()
            .pr_2()
            .text_xs()
            .text_color(cx.theme().muted_foreground);
        if self.workspace.is_none() {
            return header.child("Tidak ada folder");
        }
        let button = |id: &'static str, icon: IconName, label: &'static str| {
            Button::new(id)
                .ghost()
                .small()
                .icon(icon)
                .text_color(cx.theme().muted_foreground)
                .accessibility_label(label)
                .debug_selector(|| id.into())
        };
        header
            .child(div().flex_1().child("File"))
            .child(
                button("tree-new-file", IconName::FilePlus, "File baru")
                    .tooltip_with_action("File baru", &NewFile, None)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.new_file(&NewFile, window, cx)
                    })),
            )
            .child(
                button("tree-new-folder", IconName::FolderPlus, "Folder baru")
                    .tooltip("Folder baru")
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.new_folder(&NewFolder, window, cx)
                    })),
            )
    }
}

/// Isi kotak di depan nama.
#[derive(Debug, PartialEq, Eq)]
enum Lead {
    Icon(IconName),
    Mark(LanguageMark),
}

fn lead(entry: &Entry, expanded: bool, theme: &KilatThemeData) -> Lead {
    match entry.kind {
        EntryKind::Dir if expanded => Lead::Icon(IconName::FolderOpen),
        EntryKind::Dir => Lead::Icon(IconName::Folder),
        EntryKind::ExternalSymlink => Lead::Icon(IconName::ExternalLink),
        EntryKind::File => Lead::Mark(language_mark(detect(&entry.path), theme)),
    }
}

impl Render for FileTreeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self.render_header(cx);
        let hold = self
            .list_top
            .as_ref()
            .map(|top| hold_rows(&self.scroll, top));
        let theme = theme::active(cx);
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
            .bg(cx.theme().sidebar)
            .child(header)
            .children(hold)
            .child(
                uniform_list(
                    "file-tree-rows",
                    rows.len(),
                    cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                        range
                            .filter_map(|ix| Some(this.render_row(ix, rows.get(ix)?, &theme, cx)))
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

    use gpui_kit::{
        AppContext as _, Modifiers, MouseButton, TestAppContext, assets::IconName, point, px, size,
    };
    use kilat_syntax::LanguageId;
    use kilat_theme::{DEFAULT_THEME, Theme};
    use kilat_workspace::{Entry, EntryKind, Workspace};

    use super::{FileTreeEvent, FileTreeView, Lead, lead};
    use crate::language_mark::language_mark;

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

    /// AC T22: baris 28 px, kotak tanda 20 px yang menjorok 16 px per tingkat,
    /// dan satu garis indentasi di bawah ikon setiap folder induk.
    #[gpui_kit::test]
    fn rows_follow_the_agreed_layout(cx: &mut TestAppContext) {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("src/api")).unwrap();
        fs::write(tmp.path().join("src/api/client.rs"), "").unwrap();
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let root = workspace.root().to_path_buf();
        cx.update(gpui_kit::init);
        let (tree, vcx) = cx.add_window_view(|_, cx| FileTreeView::new(Some(workspace), cx));
        vcx.run_until_parked();
        for dir in ["src", "src/api"] {
            tree.update(vcx, |tree, cx| tree.click(&root.join(dir), cx));
            vcx.run_until_parked();
        }

        let rows =
            ["tree-row-0", "tree-row-1", "tree-row-2"].map(|id| vcx.debug_bounds(id).unwrap());
        let leads =
            ["tree-lead-0", "tree-lead-1", "tree-lead-2"].map(|id| vcx.debug_bounds(id).unwrap());
        for (depth, (row, lead)) in rows.iter().zip(leads).enumerate() {
            assert_eq!(row.size.height, px(28.));
            assert_eq!(row.origin.y, rows[0].origin.y + px(28.) * depth as f32);
            assert_eq!(row.origin.x, px(8.));
            assert_eq!(lead.size, size(px(20.), px(20.)));
            assert_eq!(lead.origin.x, row.origin.x + px(7. + 16. * depth as f32));
            assert_eq!(lead.center().y, row.center().y);
        }

        assert!(vcx.debug_bounds("tree-guide-0-0").is_none());
        assert!(vcx.debug_bounds("tree-guide-1-1").is_none());
        for (id, row, level) in [
            ("tree-guide-1-0", 1, 0),
            ("tree-guide-2-0", 2, 0),
            ("tree-guide-2-1", 2, 1),
        ] {
            let guide = vcx.debug_bounds(id).unwrap();
            assert_eq!(guide.size, size(px(1.), px(28.)), "{id}");
            assert_eq!(guide.origin.y, rows[row].origin.y, "{id}");
            assert_eq!(guide.origin.x, leads[level].center().x, "{id}");
        }
    }

    /// Baris bisa diklik sampai tepi kiri sidebar, di luar latarnya yang
    /// membulat. Klik kanan yang meleset membuat menu konteks menyasar entri lain.
    #[gpui_kit::test]
    fn rows_react_up_to_the_left_edge(cx: &mut TestAppContext) {
        let tmp = tempfile::tempdir().unwrap();
        for name in ["a.txt", "b.txt"] {
            fs::write(tmp.path().join(name), "").unwrap();
        }
        let workspace = Workspace::open(tmp.path(), true).unwrap();
        let root = workspace.root().to_path_buf();
        cx.update(gpui_kit::init);
        let (tree, vcx) = cx.add_window_view(|_, cx| FileTreeView::new(Some(workspace), cx));
        vcx.run_until_parked();
        for (row, name, button) in [
            ("tree-row-0", "a.txt", MouseButton::Left),
            ("tree-row-1", "b.txt", MouseButton::Right),
        ] {
            let edge = point(px(1.), vcx.debug_bounds(row).unwrap().center().y);
            vcx.simulate_mouse_down(edge, button, Modifiers::none());
            vcx.simulate_mouse_up(edge, button, Modifiers::none());
            let selected = tree.read_with(vcx, |tree, _| tree.selected.clone());
            assert_eq!(selected, Some(root.join(name)));
        }
    }

    /// AC T22: folder buka/tutup dan symlink keluar root punya ikon sendiri;
    /// file memakai tanda bahasanya.
    #[test]
    fn entries_are_told_apart_by_their_lead() {
        let theme = Theme::builtin(DEFAULT_THEME).unwrap();
        let lead = |kind, expanded| {
            let entry = Entry {
                path: PathBuf::from("/p/main.rs"),
                name: "main.rs".into(),
                kind,
                ignored: false,
                is_symlink: false,
            };
            lead(&entry, expanded, &theme)
        };
        assert_eq!(lead(EntryKind::Dir, true), Lead::Icon(IconName::FolderOpen));
        assert_eq!(lead(EntryKind::Dir, false), Lead::Icon(IconName::Folder));
        assert_eq!(
            lead(EntryKind::ExternalSymlink, false),
            Lead::Icon(IconName::ExternalLink)
        );
        assert_eq!(
            lead(EntryKind::File, false),
            Lead::Mark(language_mark(LanguageId::Rust, &theme))
        );
    }

    /// Tanpa folder terbuka tidak ada tempat membuat file, jadi tombolnya
    /// tidak ditampilkan.
    #[gpui_kit::test]
    fn no_buttons_without_a_workspace(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (_, vcx) = cx.add_window_view(|_, cx| FileTreeView::new(None, cx));
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("tree-new-file").is_none());
        assert!(vcx.debug_bounds("tree-new-folder").is_none());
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
