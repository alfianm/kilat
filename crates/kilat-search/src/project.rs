//! Find in project: mesin ripgrep (`ignore` + `grep-searcher`) dengan hasil
//! dikirim per file begitu ditemukan (streaming), bisa dibatalkan.

use std::{
    hash::{BuildHasher as _, BuildHasherDefault, DefaultHasher},
    ops::Range,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

use grep_regex::RegexMatcherBuilder;
use grep_searcher::{BinaryDetection, SearcherBuilder, sinks::UTF8};
use ignore::{WalkBuilder, WalkState};

use crate::{SearchError, SearchQuery};

/// File lebih besar dari ini dilewati (bundle hasil minify, dump, dll).
pub const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;
/// Teks baris yang ditampilkan dipotong ke panjang ini.
const MAX_LINE_CHARS: usize = 400;
/// Paling banyak sekian karakter di antaranya mendahului kecocokan pertama.
const MAX_CHARS_BEFORE: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LineMatch {
    /// Baris 0-based.
    pub line: u32,
    /// Kolom 0-based kecocokan pertama, dalam unit UTF-16 (posisi kursor editor).
    pub column: u32,
    /// Teks di sekitar kecocokan pertama, tanpa indentasi, untuk ditampilkan.
    pub text: String,
    /// Rentang byte setiap kecocokan di dalam `text`; yang pertama selalu ada.
    pub ranges: Vec<Range<usize>>,
    /// Letak `text` di barisnya, dalam byte.
    pub start: usize,
    /// Hash seluruh barisnya, untuk mengenali baris yang sudah berubah.
    pub hash: u64,
}

impl LineMatch {
    /// Letak `text` di `line`, isi baris itu sekarang. `None` kalau isinya
    /// berubah sejak pencarian.
    pub fn place_in(&self, line: &str) -> Option<Range<usize>> {
        (hash_line(line) == self.hash).then(|| self.start..self.start + self.text.len())
    }
}

/// Akhir barisnya tidak ikut dihitung.
fn hash_line(line: &str) -> u64 {
    let line = line.trim_end_matches(['\n', '\r']);
    BuildHasherDefault::<DefaultHasher>::default().hash_one(line)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMatches {
    pub path: PathBuf,
    pub lines: Vec<LineMatch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectSearchOptions {
    pub respect_gitignore: bool,
    /// Berhenti setelah sekian baris cocok (seluruh project).
    pub max_matches: usize,
}

impl Default for ProjectSearchOptions {
    fn default() -> Self {
        Self {
            respect_gitignore: true,
            max_matches: 10_000,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchStats {
    pub files_matched: usize,
    pub lines_matched: usize,
    pub truncated: bool,
    pub cancelled: bool,
}

/// Cari `query` di semua file `root`. `on_file` dipanggil (dari thread
/// walker) untuk setiap file yang punya kecocokan, segera setelah file itu
/// selesai dicari. Set `cancel` untuk berhenti lebih awal.
pub fn search_project(
    root: &Path,
    query: &SearchQuery,
    options: ProjectSearchOptions,
    cancel: &AtomicBool,
    on_file: impl Fn(FileMatches) + Sync,
) -> Result<SearchStats, SearchError> {
    if query.pattern.is_empty() {
        return Ok(SearchStats::default());
    }
    let line_regex = query.compile()?;
    let matcher = RegexMatcherBuilder::new()
        .case_insensitive(!query.case_sensitive)
        .fixed_strings(!query.regex)
        .build(&query.pattern)
        .map_err(|err| SearchError::InvalidRegex(err.to_string()))?;

    let lines_matched = AtomicUsize::new(0);
    let files_matched = AtomicUsize::new(0);
    let truncated = AtomicBool::new(false);
    let respect = options.respect_gitignore;

    WalkBuilder::new(root)
        .hidden(false)
        .follow_links(false)
        .require_git(false)
        .git_ignore(respect)
        .git_exclude(respect)
        .git_global(respect)
        .ignore(respect)
        .parents(respect)
        .max_filesize(Some(MAX_FILE_BYTES))
        .filter_entry(|entry| entry.file_name() != ".git")
        .build_parallel()
        .run(|| {
            let mut searcher = SearcherBuilder::new()
                .binary_detection(BinaryDetection::quit(b'\0'))
                .line_number(true)
                .build();
            let matcher = matcher.clone();
            let line_regex = &line_regex;
            let on_file = &on_file;
            let lines_matched = &lines_matched;
            let files_matched = &files_matched;
            let truncated = &truncated;
            Box::new(move |entry| {
                if cancel.load(Ordering::Relaxed) || truncated.load(Ordering::Relaxed) {
                    return WalkState::Quit;
                }
                let Ok(entry) = entry else {
                    return WalkState::Continue;
                };
                if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                    return WalkState::Continue;
                }
                let mut lines = Vec::new();
                let result = searcher.search_path(
                    &matcher,
                    entry.path(),
                    UTF8(|line_number, text| {
                        if let Some(found) = line_match(line_regex, line_number, text) {
                            lines.push(found);
                        }
                        let total = lines_matched.fetch_add(1, Ordering::Relaxed) + 1;
                        if total >= options.max_matches {
                            truncated.store(true, Ordering::Relaxed);
                            return Ok(false);
                        }
                        Ok(!cancel.load(Ordering::Relaxed))
                    }),
                );
                if result.is_err() || lines.is_empty() {
                    return WalkState::Continue;
                }
                files_matched.fetch_add(1, Ordering::Relaxed);
                on_file(FileMatches {
                    path: entry.into_path(),
                    lines,
                });
                WalkState::Continue
            })
        });

    Ok(SearchStats {
        files_matched: files_matched.into_inner(),
        lines_matched: lines_matched.into_inner().min(options.max_matches),
        truncated: truncated.into_inner(),
        cancelled: cancel.load(Ordering::Relaxed),
    })
}

fn line_match(regex: &regex::Regex, line_number: u64, text: &str) -> Option<LineMatch> {
    let text = text.trim_end_matches(['\n', '\r']);
    let mut ranges = regex
        .find_iter(text)
        .map(|found| found.range())
        .filter(|range| !range.is_empty())
        .peekable();
    let first = ranges.peek()?.start;
    let column = text[..first].encode_utf16().count() as u32;

    // Kecocokan pertama selalu ikut, juga kalau letaknya di indentasi.
    let indent = text.len() - text.trim_start().len();
    let start = text[..first]
        .char_indices()
        .nth_back(MAX_CHARS_BEFORE - 1)
        .map_or(0, |(ix, _)| ix)
        .max(indent.min(first));
    let end = text[start..]
        .char_indices()
        .nth(MAX_LINE_CHARS)
        .map_or(text.len(), |(ix, _)| start + ix);
    let ranges = ranges
        .take_while(|range| range.start < end)
        .map(|range| range.start - start..range.end.min(end) - start)
        .collect();
    Some(LineMatch {
        line: line_number.saturating_sub(1) as u32,
        column,
        text: text[start..end].to_string(),
        ranges,
        start,
        hash: hash_line(text),
    })
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        sync::Mutex,
        time::{Duration, Instant},
    };

    use super::*;

    fn collect(root: &Path, query: &SearchQuery) -> (Vec<FileMatches>, SearchStats) {
        let found = Mutex::new(Vec::new());
        let cancel = AtomicBool::new(false);
        let stats = search_project(
            root,
            query,
            ProjectSearchOptions::default(),
            &cancel,
            |file| found.lock().unwrap().push(file),
        )
        .unwrap();
        let mut found = found.into_inner().unwrap();
        found.sort_by(|a, b| a.path.cmp(&b.path));
        (found, stats)
    }

    #[test]
    fn finds_lines_with_columns_and_respects_gitignore() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::write(root.join(".gitignore"), "vendor/\n").unwrap();
        fs::create_dir_all(root.join("vendor")).unwrap();
        fs::write(root.join("vendor/lib.php"), "needle\n").unwrap();
        fs::write(
            root.join("a.rs"),
            "satu\n  let needle = 1; // NEEDLE\nnope\n",
        )
        .unwrap();
        fs::write(root.join("b.txt"), "héllo needle\n").unwrap();
        fs::write(root.join("bin.dat"), b"needle\0\x01\x02").unwrap();

        let (found, stats) = collect(root, &SearchQuery::literal("needle"));
        let names: Vec<_> = found
            .iter()
            .map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            vec!["a.rs", "b.txt"],
            "vendor di-ignore, biner dilewati"
        );
        let a = &found[0].lines[0];
        assert_eq!((a.line, a.column), (1, 6));
        assert_eq!(a.ranges.len(), 2, "needle + NEEDLE (case-insensitive)");
        let b = &found[1].lines[0];
        assert_eq!(b.column, 6, "kolom UTF-16: é dihitung satu");
        assert_eq!(stats.files_matched, 2);

        let mut case = SearchQuery::literal("NEEDLE");
        case.case_sensitive = true;
        let (found, _) = collect(root, &case);
        assert_eq!(found.len(), 1);

        let regex = SearchQuery {
            pattern: r"let \w+ =".into(),
            regex: true,
            case_sensitive: true,
        };
        let (found, _) = collect(root, &regex);
        assert_eq!(found[0].lines[0].column, 2);

        let no_ignore = ProjectSearchOptions {
            respect_gitignore: false,
            ..ProjectSearchOptions::default()
        };
        let count = AtomicUsize::new(0);
        search_project(
            root,
            &SearchQuery::literal("needle"),
            no_ignore,
            &AtomicBool::new(false),
            |_| {
                count.fetch_add(1, Ordering::Relaxed);
            },
        )
        .unwrap();
        assert_eq!(count.into_inner(), 3);
    }

    /// AC T25: teksnya diambil di sekitar kecocokan pertama tanpa memotong
    /// karakter, dan rentangnya tetap menunjuk kecocokan yang sama.
    #[test]
    fn shown_text_surrounds_the_first_match() {
        let far = "é".repeat(5000);
        let cases = [
            // (baris, teks yang ditampilkan, kecocokan di dalamnya, kolom)
            (
                "\t  let needle = 1;".to_string(),
                "let needle = 1;".to_string(),
                vec!["needle"],
                7,
            ),
            (
                format!("{far}needle{far}"),
                format!("{}needle{}", "é".repeat(200), "é".repeat(194)),
                vec!["needle"],
                5000,
            ),
            (
                format!("needle{}needle{far}", "é".repeat(390)),
                format!("needle{}need", "é".repeat(390)),
                vec!["needle", "need"],
                0,
            ),
        ];
        let regex = SearchQuery::literal("needle").compile().unwrap();
        for (line, text, matched, column) in cases {
            let found = line_match(&regex, 1, &format!("{line}\r\n")).unwrap();
            assert_eq!((found.text.as_str(), found.column), (&*text, column));
            let ranges = found.ranges.into_iter();
            let shown: Vec<_> = ranges.map(|range| &found.text[range]).collect();
            assert_eq!(shown, matched);
        }

        // Kecocokan yang dimulai di indentasi tetap utuh.
        let indented = SearchQuery::literal("  let").compile().unwrap();
        let found = line_match(&indented, 1, "      let x;\n").unwrap();
        assert_eq!((found.text.as_str(), found.column), ("  let x;", 4));
        assert_eq!(&found.text[found.ranges[0].clone()], "  let");
    }

    /// AC T26: baris dikenali lagi di isi file yang sekarang, kecuali kalau
    /// berubah, juga di luar bagian yang ditampilkan.
    #[test]
    fn changed_lines_are_not_found_again() {
        let regex = SearchQuery::literal("needle").compile().unwrap();
        let far = "é".repeat(500);
        for line in ["\t  let needle = 1;", &format!("{far}needle{far}")] {
            let found = line_match(&regex, 1, &format!("{line}\n")).unwrap();
            for end in ["", "\n", "\r\n"] {
                let place = found.place_in(&format!("{line}{end}")).unwrap();
                assert_eq!(line[place], found.text);
            }
            for changed in [
                format!(" {line}"),
                format!("{line} "),
                line.replace("needle", "noodle"),
            ] {
                assert_eq!(found.place_in(&changed), None, "{changed}");
            }
        }
    }

    #[test]
    fn invalid_regex_and_empty_query() {
        let tmp = tempfile::tempdir().unwrap();
        let regex = SearchQuery {
            pattern: "(".into(),
            regex: true,
            case_sensitive: false,
        };
        assert!(
            search_project(
                tmp.path(),
                &regex,
                ProjectSearchOptions::default(),
                &AtomicBool::new(false),
                |_| {}
            )
            .is_err()
        );
        assert_eq!(collect(tmp.path(), &SearchQuery::default()).0.len(), 0);
    }

    #[test]
    fn limit_and_cancel_stop_early() {
        let tmp = tempfile::tempdir().unwrap();
        for i in 0..50 {
            fs::write(tmp.path().join(format!("f{i}.txt")), "x\nx\nx\n").unwrap();
        }
        let options = ProjectSearchOptions {
            respect_gitignore: true,
            max_matches: 10,
        };
        let stats = search_project(
            tmp.path(),
            &SearchQuery::literal("x"),
            options,
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap();
        assert!(stats.truncated);
        assert!(stats.lines_matched <= 10);

        let cancel = AtomicBool::new(true);
        let stats = search_project(
            tmp.path(),
            &SearchQuery::literal("x"),
            ProjectSearchOptions::default(),
            &cancel,
            |_| {},
        )
        .unwrap();
        assert!(stats.cancelled);
        assert_eq!(stats.files_matched, 0);
    }

    /// AC T13: hasil pertama < 100 ms di project 50.000 file.
    #[test]
    fn first_result_under_100ms_in_50k_files() {
        let tmp = tempfile::tempdir().unwrap();
        for d in 0..50 {
            let dir = tmp.path().join(format!("pkg{d:02}"));
            fs::create_dir_all(&dir).unwrap();
            for f in 0..1000 {
                let body = if f % 100 == 7 {
                    "fn handler() {\n    // TODO: rapikan\n}\n"
                } else {
                    "fn other() {\n    let x = 1;\n}\n"
                };
                fs::write(dir.join(format!("f{f:04}.rs")), body).unwrap();
            }
        }
        let started = Instant::now();
        let first = Mutex::new(None::<Duration>);
        let stats = search_project(
            tmp.path(),
            &SearchQuery::literal("TODO"),
            ProjectSearchOptions::default(),
            &AtomicBool::new(false),
            |_| {
                let mut first = first.lock().unwrap();
                first.get_or_insert(started.elapsed());
            },
        )
        .unwrap();
        let total = started.elapsed();
        let first = first.into_inner().unwrap().expect("ada hasil");
        println!(
            "50.000 file: hasil pertama {first:?}, selesai {total:?}, {} file cocok",
            stats.files_matched
        );
        assert_eq!(stats.files_matched, 500);
        assert!(
            first < Duration::from_millis(100),
            "hasil pertama {first:?}"
        );
    }
}
