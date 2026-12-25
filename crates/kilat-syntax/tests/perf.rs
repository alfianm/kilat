//! Test performa: binary test terpisah supaya tidak berebut CPU dengan unit
//! test lain yang berjalan paralel.

use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

use kilat_syntax::{LanguageId, highlight};

/// Batas waktu kedua AC di bawah: 100 ms. CI menaikkannya lewat
/// `KILAT_PERF_LIMIT_MS` karena runner GitHub lebih lambat daripada Mac asli.
fn limit() -> Duration {
    let ms = std::env::var("KILAT_PERF_LIMIT_MS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100);
    Duration::from_millis(ms)
}

/// AC T4: parse + highlight file Rust 10.000 baris < 100 ms (juga diukur oleh
/// `cargo bench -p kilat-syntax`). Ambil terbaik dari 5 run supaya tidak
/// terganggu beban mesin.
#[test]
fn highlight_10k_lines_under_100ms() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/sample-project/core/src/big.rs");
    let source = fs::read_to_string(&path).unwrap();
    assert_eq!(source.lines().count(), 10_000);
    highlight(LanguageId::Rust, "fn warmup() {}").unwrap();

    let mut best = Duration::MAX;
    for _ in 0..5 {
        let started = Instant::now();
        let spans = highlight(LanguageId::Rust, &source).unwrap();
        best = best.min(started.elapsed());
        assert!(spans.len() > 10_000);
    }
    println!("parse + highlight 10.000 baris: {best:?}");
    assert!(best < limit(), "parse + highlight 10.000 baris: {best:?}");
}

/// Bracket colorization dihitung ulang di background setelah edit; harus
/// cukup cepat untuk file 10.000 baris.
#[test]
fn brackets_10k_lines_under_100ms() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/sample-project/core/src/big.rs");
    let source = fs::read_to_string(&path).unwrap();
    kilat_syntax::brackets(LanguageId::Rust, "fn warmup() {}").unwrap();

    let mut best = Duration::MAX;
    for _ in 0..5 {
        let started = Instant::now();
        let result = kilat_syntax::brackets(LanguageId::Rust, &source).unwrap();
        best = best.min(started.elapsed());
        assert!(result.pairs.len() > 3_000);
        assert!(result.unmatched.is_empty());
    }
    println!("brackets 10.000 baris: {best:?}");
    assert!(best < limit(), "brackets 10.000 baris: {best:?}");
}

/// Rincian waktu parse snapshot (dokumen utama + lapisan injection).
#[test]
fn snapshot_parse_breakdown() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/sample-project/core/src/big.rs");
    let source = fs::read_to_string(&path).unwrap();
    kilat_syntax::SyntaxSnapshot::parse(LanguageId::Rust, "fn w() {}", None).unwrap();
    let mut best_snapshot = Duration::MAX;
    let mut best_plain = Duration::MAX;
    for _ in 0..3 {
        let started = Instant::now();
        let snapshot =
            kilat_syntax::SyntaxSnapshot::parse(LanguageId::Rust, &source, None).unwrap();
        best_snapshot = best_snapshot.min(started.elapsed());
        let started = Instant::now();
        kilat_syntax::parse(LanguageId::Rust, &source).unwrap();
        best_plain = best_plain.min(started.elapsed());
        drop(snapshot);
    }
    println!("snapshot (utama + injection): {best_snapshot:?}, tree utama saja: {best_plain:?}");
}
