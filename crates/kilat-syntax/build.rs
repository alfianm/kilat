//! Compile grammar yang tidak punya crate resmi (vendored sebagai git
//! submodule di `grammars/`).

use std::path::Path;

fn main() {
    let blade = Path::new("grammars/tree-sitter-blade/src");
    let parser = blade.join("parser.c");
    let scanner = blade.join("scanner.c");
    if !parser.exists() {
        panic!(
            "grammar Blade tidak ada di {}: jalankan `git submodule update --init --recursive`",
            blade.display()
        );
    }
    println!("cargo:rerun-if-changed={}", parser.display());
    println!("cargo:rerun-if-changed={}", scanner.display());
    cc::Build::new()
        .std("c11")
        .include(blade)
        .file(&parser)
        .file(&scanner)
        .warnings(false)
        .compile("tree-sitter-blade");
}
