use std::{fs, os::unix::fs::symlink, time::Instant};

use super::*;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn names(entries: &[Entry]) -> Vec<&str> {
    entries.iter().map(|e| e.name.as_str()).collect()
}

#[test]
fn open_rejects_files_and_missing_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("a.txt");
    write(&file, "x");
    assert!(matches!(
        Workspace::open(&file, true),
        Err(WorkspaceError::NotADirectory(_))
    ));
    assert!(matches!(
        Workspace::open(&tmp.path().join("tidak-ada"), true),
        Err(WorkspaceError::Io { .. })
    ));
}

#[test]
fn root_listing_sorts_dirs_first_and_hides_git() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("b.rs"), "");
    write(&root.join("A.md"), "");
    write(&root.join("src/main.rs"), "");
    write(&root.join(".git/HEAD"), "ref");
    write(&root.join(".env"), "");
    let ws = Workspace::open(root, true).unwrap();
    let entries = ws.list(ws.root(), false).unwrap();
    assert_eq!(names(&entries), vec!["src", ".env", "A.md", "b.rs"]);
    assert_eq!(entries[0].kind, EntryKind::Dir);
}

#[test]
fn ignored_entries_are_listed_and_marked() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write(
        &root.join(".gitignore"),
        "node_modules/\n*.log\n!keep.log\n",
    );
    write(&root.join("node_modules/pkg/index.js"), "");
    write(&root.join("debug.log"), "");
    write(&root.join("keep.log"), "");
    write(&root.join("src/.gitignore"), "gen.rs\n");
    write(&root.join("src/gen.rs"), "");
    write(&root.join("src/lib.rs"), "");

    let ws = Workspace::open(root, true).unwrap();
    let entries = ws.list(ws.root(), false).unwrap();
    let get = |name: &str| entries.iter().find(|e| e.name == name).unwrap();
    assert!(get("node_modules").ignored, "folder di-ignore tetap tampil");
    assert!(get("debug.log").ignored);
    assert!(!get("keep.log").ignored, "negasi `!keep.log` berlaku");
    assert!(!get("src").ignored);

    // Isi folder yang di-ignore ikut di-ignore.
    let nm = get("node_modules").clone();
    let inner = ws.list(&nm.path, nm.ignored).unwrap();
    assert!(inner.iter().all(|e| e.ignored));

    // .gitignore bersarang berlaku untuk foldernya.
    let src = ws
        .list(&root.canonicalize().unwrap().join("src"), false)
        .unwrap();
    let gen_rs = src.iter().find(|e| e.name == "gen.rs").unwrap();
    let lib_rs = src.iter().find(|e| e.name == "lib.rs").unwrap();
    assert!(gen_rs.ignored);
    assert!(!lib_rs.ignored);

    // Setting respect_gitignore = false: tidak ada yang ditandai.
    let ws_off = Workspace::open(root, false).unwrap();
    assert!(
        ws_off
            .list(ws_off.root(), false)
            .unwrap()
            .iter()
            .all(|e| !e.ignored)
    );
}

#[test]
fn symlinks_outside_root_are_not_followed() {
    let outside = tempfile::tempdir().unwrap();
    write(&outside.path().join("secret.txt"), "rahasia");
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("src/lib.rs"), "");
    symlink(outside.path(), root.join("keluar")).unwrap();
    symlink(outside.path().join("secret.txt"), root.join("secret-link")).unwrap();
    symlink(root.join("src"), root.join("src-link")).unwrap();
    symlink(root.join("tidak-ada"), root.join("rusak")).unwrap();

    let ws = Workspace::open(root, true).unwrap();
    let entries = ws.list(ws.root(), false).unwrap();
    let get = |name: &str| entries.iter().find(|e| e.name == name).unwrap();
    assert_eq!(get("keluar").kind, EntryKind::ExternalSymlink);
    assert_eq!(get("secret-link").kind, EntryKind::ExternalSymlink);
    assert_eq!(get("rusak").kind, EntryKind::ExternalSymlink);
    assert_eq!(get("src-link").kind, EntryKind::Dir);
    assert!(get("src-link").is_symlink);

    // Membaca folder di luar root ditolak.
    assert!(matches!(
        ws.list(outside.path(), false),
        Err(WorkspaceError::OutsideRoot(_))
    ));
    assert!(matches!(
        ws.list(&ws.root().join("../"), false),
        Err(WorkspaceError::OutsideRoot(_))
    ));
}

#[test]
fn file_tree_rows_follow_expansion() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("src/a.rs"), "");
    write(&root.join("src/inner/b.rs"), "");
    write(&root.join("README.md"), "");
    let ws = Workspace::open(root, true).unwrap();

    let mut tree = FileTree::new(ws.root().to_path_buf());
    tree.set_children(ws.root().to_path_buf(), ws.list(ws.root(), false).unwrap());
    let rows = tree.visible_rows();
    assert_eq!(rows.len(), 2);

    let src = ws.root().join("src");
    assert!(tree.toggle(&src), "folder belum dibaca: perlu list_dir");
    tree.set_children(src.clone(), ws.list(&src, false).unwrap());
    let rows = tree.visible_rows();
    let labels: Vec<_> = rows
        .iter()
        .map(|r| (r.entry.name.as_str(), r.depth))
        .collect();
    assert_eq!(
        labels,
        vec![("src", 0), ("inner", 1), ("a.rs", 1), ("README.md", 0)]
    );
    assert!(rows[0].expanded);

    assert!(!tree.toggle(&src), "menutup tidak perlu membaca");
    assert_eq!(tree.visible_rows().len(), 2);
    assert!(!tree.toggle(&src), "dibuka lagi: sudah ada di cache");
    assert_eq!(tree.visible_rows().len(), 4);
    assert!(tree.entry(&src.join("a.rs")).is_some());
}

/// AC T3: project 50.000 file terbuka < 200 ms karena hanya root yang dibaca.
#[test]
fn opening_50k_file_project_reads_only_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    for d in 0..50 {
        let dir = root.join(format!("pkg{d:02}"));
        fs::create_dir_all(&dir).unwrap();
        for f in 0..1000 {
            fs::write(dir.join(format!("f{f:04}.ts")), "").unwrap();
        }
    }
    write(&root.join(".gitignore"), "pkg49/\n");

    let started = Instant::now();
    let ws = Workspace::open(root, true).unwrap();
    let mut tree = FileTree::new(ws.root().to_path_buf());
    tree.set_children(ws.root().to_path_buf(), ws.list(ws.root(), false).unwrap());
    let rows = tree.visible_rows();
    let elapsed = started.elapsed();

    assert_eq!(rows.len(), 51);
    assert!(
        rows.iter()
            .any(|r| r.entry.name == "pkg49" && r.entry.ignored)
    );
    assert!(
        elapsed.as_millis() < 200,
        "membuka workspace 50.000 file butuh {elapsed:?}"
    );
}

#[test]
fn relative_and_contains() {
    let tmp = tempfile::tempdir().unwrap();
    let ws = Workspace::open(tmp.path(), true).unwrap();
    let file = ws.root().join("a/b.rs");
    assert_eq!(ws.relative(&file), Path::new("a/b.rs"));
    assert!(ws.contains(&file));
    assert!(!ws.contains(&ws.root().join("../x")));
    assert!(!ws.name().is_empty());
}
