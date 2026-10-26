# Kilat

Code editor desktop ringan untuk macOS, ditulis dengan Rust + [GPUI](https://github.com/longbridge/gpui-kit).
Satu binary, satu proses, tanpa network call. Target: RAM idle < 150 MB, startup < 300 ms,
syntax highlighting tree-sitter setara VS Code.

Dokumen: [PRD](docs/PRD.md) · [Technical Design](docs/TECHNICAL_DESIGN.md) · [PLAN](docs/PLAN.md) · [BASELINE](docs/BASELINE.md)

## Kebutuhan

- macOS 14+ (Apple Silicon / arm64)
- Rust stable terbaru (`rust-toolchain.toml` memilih `stable`), edition 2024
- Xcode Command Line Tools (`xcode-select --install`). Xcode penuh tidak wajib: shader Metal
  dikompilasi saat runtime (`runtime_shaders`).

## Build

```sh
cargo build --release -p kilat-app      # binary: target/release/kilat
script/verify.sh                        # fmt + clippy -D warnings + test + release build (sama dengan CI)
```

## Menjalankan

```sh
target/release/kilat path/ke/project
```

- Config: `~/Library/Application Support/Kilat/` (`settings.toml`, `keymap.toml`, `drafts/`).
  Dibuat otomatis dari default saat pertama jalan. Override lokasi dengan `KILAT_CONFIG_DIR`.
- Log: `~/Library/Logs/Kilat/kilat.log` (level `info`). Debug: `KILAT_LOG=debug`.
  Override lokasi dengan `KILAT_LOG_DIR`.

## Mengukur performa

```sh
script/measure.sh                                   # build release + ukur dengan tests/fixtures/sample-project
script/measure.sh --no-build --note "catatan" DIR FILE1 FILE2 FILE3
```

Script menjalankan binary release, menunggu baris `startup_ms=` di log, membiarkan app idle
3 detik, mengambil RSS (`ps`) dan phys_footprint (`footprint`), mengukur ukuran binary dan
`Kilat.app`, lalu menambahkan satu baris ke [`docs/BASELINE.md`](docs/BASELINE.md).
Fixture dibuat ulang dengan `python3 script/gen-fixtures.py`.

## Struktur crate

| Crate | Isi |
| --- | --- |
| `kilat-app` | binary `kilat`: window, root view, keymap, dispatch action, logging |
| `kilat-config` | `settings.toml`, `keymap.toml`, lokasi config, tulis atomik |
| `kilat-workspace` | model workspace, file tree lazy (menghormati `.gitignore`) |
| `kilat-editor` | trait `EditorBackend` di atas `CodeEditor` gpui-component |
| `kilat-syntax` | registry bahasa, grammar tree-sitter, query, bracket colorizer |
| `kilat-search` | find in file, find in project |
| `kilat-theme` | tema TOML ("Kilat Dark") |

## Status fitur

Lihat checklist di [docs/PLAN.md](docs/PLAN.md).

| Fitur | Status |
| --- | --- |
| Window + sidebar + status bar, log startup | ✅ T1 |

## Lisensi

MIT, lihat [LICENSE](LICENSE).
