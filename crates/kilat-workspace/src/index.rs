//! Index nama file untuk quick open (Cmd+P): dibangun sekali di background
//! dengan walker paralel `ignore`, dicari dengan fuzzy matcher `nucleo`.

use std::{
    cmp::Reverse,
    ops::Range,
    path::{Path, PathBuf},
    sync::Mutex,
};

use ignore::{WalkBuilder, WalkState};
use nucleo_matcher::{
    Config, Matcher, Utf32Str,
    pattern::{CaseMatching, Normalization, Pattern},
};

/// Batas jumlah file di index (melindungi RAM di folder raksasa).
pub const MAX_INDEXED: usize = 500_000;

#[derive(Debug, Clone, Default)]
pub struct FileIndex {
    root: PathBuf,
    /// Path relatif terhadap root, separator `/`, terurut.
    files: Vec<String>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexMatch {
    /// Path relatif terhadap root.
    pub path: String,
    pub score: u32,
    /// Rentang byte `path` yang cocok dengan query, terurut.
    pub matched: Vec<Range<usize>>,
}

impl IndexMatch {
    /// File yang ditampilkan tanpa dicari.
    pub fn unmatched(path: String) -> Self {
        Self {
            path,
            score: 0,
            matched: Vec::new(),
        }
    }
}

/// Rentang byte `path` yang cocok dengan `pattern`; huruf yang bersebelahan
/// digabung.
fn matched_ranges(path: &str, pattern: &Pattern, matcher: &mut Matcher) -> Vec<Range<usize>> {
    let (mut buf, mut indices) = (Vec::new(), Vec::new());
    let haystack = Utf32Str::new(path, &mut buf);
    pattern.indices(haystack, matcher, &mut indices);
    indices.sort_unstable();
    indices.dedup();
    // Letak setiap huruf versi nucleo. Untuk ASCII indeksnya adalah byte; selain
    // itu nucleo hanya menyimpan karakter pertama setiap grapheme, yang dicari
    // lagi di sini secara berurutan.
    let mut places: Vec<usize> = Vec::new();
    if let Utf32Str::Unicode(letters) = haystack {
        let mut chars = path.char_indices();
        places.extend(letters.iter().filter_map(|letter| {
            let (place, _) = chars.find(|(_, char)| char == letter)?;
            Some(place)
        }));
    }
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for ix in indices {
        let start = match haystack {
            Utf32Str::Ascii(_) => Some(ix as usize),
            Utf32Str::Unicode(_) => places.get(ix as usize).copied(),
        };
        let letter = start.and_then(|start| Some((start, path.get(start..)?.chars().next()?)));
        let Some((start, letter)) = letter else {
            continue;
        };
        let end = start + letter.len_utf8();
        match ranges.last_mut() {
            Some(last) if last.end == start => last.end = end,
            _ => ranges.push(start..end),
        }
    }
    ranges
}

impl FileIndex {
    /// Telusuri `root` secara paralel. File yang di-ignore (`.gitignore`,
    /// `.ignore`, exclude git) tidak dimasukkan kalau `respect_gitignore`;
    /// `.git` selalu dilewati. Symlink tidak diikuti.
    pub fn build(root: &Path, respect_gitignore: bool) -> Self {
        let files = Mutex::new(Vec::new());
        let truncated = std::sync::atomic::AtomicBool::new(false);
        WalkBuilder::new(root)
            .hidden(false)
            .follow_links(false)
            .require_git(false)
            .git_ignore(respect_gitignore)
            .git_exclude(respect_gitignore)
            .git_global(respect_gitignore)
            .ignore(respect_gitignore)
            .parents(respect_gitignore)
            .filter_entry(|entry| entry.file_name() != ".git")
            .build_parallel()
            .run(|| {
                let files = &files;
                let truncated = &truncated;
                Box::new(move |entry| {
                    let Ok(entry) = entry else {
                        return WalkState::Continue;
                    };
                    if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                        return WalkState::Continue;
                    }
                    let Ok(relative) = entry.path().strip_prefix(root) else {
                        return WalkState::Continue;
                    };
                    let Ok(mut files) = files.lock() else {
                        return WalkState::Quit;
                    };
                    if files.len() >= MAX_INDEXED {
                        truncated.store(true, std::sync::atomic::Ordering::Relaxed);
                        return WalkState::Quit;
                    }
                    files.push(relative.to_string_lossy().into_owned());
                    WalkState::Continue
                })
            });
        let mut files = files.into_inner().unwrap_or_default();
        files.sort_unstable();
        Self {
            root: root.to_path_buf(),
            files,
            truncated: truncated.into_inner(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Path relatif (`/`) ada di index.
    pub fn contains(&self, relative: &str) -> bool {
        self.files
            .binary_search_by(|file| file.as_str().cmp(relative))
            .is_ok()
    }

    /// `limit` hasil terbaik untuk `query` (fuzzy, smart-case, bonus batas
    /// path). Query kosong mengembalikan file pertama secara alfabetis.
    /// Skor sama: path lebih pendek lebih dulu.
    pub fn search(&self, query: &str, limit: usize) -> Vec<IndexMatch> {
        let query = query.trim();
        if query.is_empty() {
            return self
                .files
                .iter()
                .take(limit)
                .map(|path| IndexMatch::unmatched(path.clone()))
                .collect();
        }
        let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
        let mut matcher = Matcher::new(Config::DEFAULT.match_paths());
        let mut buf = Vec::new();
        let mut scored: Vec<(u32, usize)> = self
            .files
            .iter()
            .enumerate()
            .filter_map(|(ix, path)| {
                let score = pattern.score(Utf32Str::new(path, &mut buf), &mut matcher)?;
                Some((score, ix))
            })
            .collect();
        scored.sort_unstable_by_key(|&(score, ix)| (Reverse(score), self.files[ix].len(), ix));
        scored
            .into_iter()
            .take(limit)
            .map(|(score, ix)| IndexMatch {
                path: self.files[ix].clone(),
                score,
                matched: matched_ranges(&self.files[ix], &pattern, &mut matcher),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, time::Instant};

    use super::*;

    fn fixture_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/sample-project")
    }

    /// AC T12: `usrctrl` menemukan `UserController.php` di 5 teratas.
    #[test]
    fn usrctrl_finds_user_controller() {
        let index = FileIndex::build(&fixture_root(), true);
        assert!(index.len() > 200, "{}", index.len());
        let results = index.search("usrctrl", 5);
        assert!(
            results
                .iter()
                .any(|m| m.path.ends_with("UserController.php")),
            "{results:#?}"
        );
        assert!(
            results[0].path.ends_with("UserController.php"),
            "{results:#?}"
        );
    }

    #[test]
    fn respects_gitignore_and_skips_git() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::write(root.join(".gitignore"), "vendor/\n").unwrap();
        fs::create_dir_all(root.join("vendor/pkg")).unwrap();
        fs::write(root.join("vendor/pkg/a.php"), "").unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".git/config"), "").unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/main.rs"), "").unwrap();
        fs::write(root.join(".env"), "").unwrap();

        let index = FileIndex::build(root, true);
        let files: Vec<_> = index.search("", 100).into_iter().map(|m| m.path).collect();
        assert_eq!(files, vec![".env", ".gitignore", "src/main.rs"]);

        let all = FileIndex::build(root, false);
        assert!(
            all.search("", 100)
                .iter()
                .any(|m| m.path == "vendor/pkg/a.php")
        );
        assert!(
            all.search("", 100)
                .iter()
                .all(|m| !m.path.starts_with(".git/"))
        );
    }

    #[test]
    fn smart_case_and_limits() {
        let tmp = tempfile::tempdir().unwrap();
        for name in ["Readme.md", "readme.txt", "src/reader.rs"] {
            let path = tmp.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let index = FileIndex::build(tmp.path(), true);
        assert_eq!(index.search("readme", 10).len(), 2);
        assert_eq!(
            index.search("Readme", 10).len(),
            1,
            "huruf besar = case-sensitive"
        );
        assert_eq!(index.search("re", 1).len(), 1);
        assert!(index.search("zzzz", 10).is_empty());
    }

    /// AC T28: huruf yang cocok diketahui letaknya, juga di folder dan di nama
    /// yang tidak ASCII.
    #[test]
    fn matched_letters_have_places() {
        let index = |file: &str| FileIndex {
            files: vec![file.to_string()],
            ..Default::default()
        };
        for (file, query, expected) in [
            ("src/order.rs", "order", vec!["order"]),
            (
                "app/UserController.php",
                "usrctrl",
                vec!["Us", "rC", "tr", "l"],
            ),
            (
                "views/order/index.php",
                "order index",
                vec!["order", "index"],
            ),
            (
                "views/order/index.php",
                "index order",
                vec!["order", "index"],
            ),
            ("a/pesanän.rs", "än", vec!["än"]),
            // `é` sebagai dua karakter, seperti yang ditulis sebagian program.
            ("cafe\u{301}/日本.rs", "日", vec!["日"]),
            ("cafe\u{301}/menu.rs", "menu", vec!["menu"]),
            ("👨\u{200d}👨 a.rs", "rs", vec!["rs"]),
        ] {
            let results = index(file).search(query, 1);
            let ranges = results[0].matched.iter().cloned();
            let matched: Vec<_> = ranges.map(|range| &file[range]).collect();
            assert_eq!(matched, expected, "{file} {query}");
        }
        assert!(index("a.rs").search("", 1)[0].matched.is_empty());
    }

    /// AC T12: index 50.000 nama file < 1 detik.
    #[test]
    fn index_50k_files_under_one_second() {
        let tmp = tempfile::tempdir().unwrap();
        for d in 0..50 {
            let dir = tmp.path().join(format!("mod{d:02}"));
            fs::create_dir_all(&dir).unwrap();
            for f in 0..1000 {
                fs::write(dir.join(format!("file{f:04}.php")), "").unwrap();
            }
        }
        let started = Instant::now();
        let index = FileIndex::build(tmp.path(), true);
        let elapsed = started.elapsed();
        assert_eq!(index.len(), 50_000);
        println!("index 50.000 file: {elapsed:?}");
        assert!(elapsed.as_millis() < 1000, "index butuh {elapsed:?}");

        let started = Instant::now();
        let results = index.search("mod07file0042", 5);
        println!("cari di 50.000 file: {:?}", started.elapsed());
        assert_eq!(results[0].path, "mod07/file0042.php");
    }
}
