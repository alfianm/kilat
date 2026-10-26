//! Benchmark parse + highlight file Rust 10.000 baris (target < 100 ms).

use std::{fs, hint::black_box, path::Path};

use criterion::{Criterion, criterion_group, criterion_main};
use kilat_syntax::{LanguageId, highlight};

fn bench_highlight(c: &mut Criterion) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/sample-project/core/src/big.rs");
    let Ok(source) = fs::read_to_string(&path) else {
        eprintln!("fixture tidak ada: {}", path.display());
        return;
    };
    let mut group = c.benchmark_group("syntax");
    group.sample_size(20);
    group.bench_function("parse_highlight_rust_10k_lines", |b| {
        b.iter(|| highlight(LanguageId::Rust, black_box(&source)).map(|spans| spans.len()))
    });
    group.finish();
}

criterion_group!(benches, bench_highlight);
criterion_main!(benches);
