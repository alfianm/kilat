# Kilat

Code editor desktop ringan untuk macOS, ditulis dengan Rust + [GPUI](https://github.com/longbridge/gpui-kit)
(gpui-kit 0.8.1). Satu binary, satu proses, tanpa network call. Fokus: buka folder project,
baca/edit/simpan kode dengan syntax highlighting tree-sitter untuk 18 bahasa.

Dokumen: [PRD](docs/PRD.md) · [Technical Design](docs/TECHNICAL_DESIGN.md) · [PLAN](docs/PLAN.md) ·
[BASELINE](docs/BASELINE.md) · [BASELINE_SCROLL](docs/BASELINE_SCROLL.md)

## Kebutuhan

- macOS 14+ (Apple Silicon / arm64)
- Rust stable terbaru (`rust-toolchain.toml` memilih `stable`), edition 2024
- Xcode Command Line Tools (`xcode-select --install`). Xcode penuh tidak wajib: shader Metal
  dikompilasi saat runtime (`runtime_shaders`).
- Submodule git (grammar Blade): `git submodule update --init --recursive`

## Build

```sh
git submodule update --init --recursive
cargo build --release -p kilat-app      # binary: target/release/kilat
script/verify.sh                        # fmt + clippy -D warnings + test + release build (sama dengan CI)
```

Bundel `Kilat.app` (ad-hoc codesign, ikon, bundle id `dev.alfian.kilat`):

```sh
cargo install cargo-packager --locked   # sekali
cargo packager -p kilat-app --release   # → target/release/bundle/macos/Kilat.app
script/bundle.sh                        # alternatif tanpa cargo-packager (dipakai CI)
```

## Installer DMG

```sh
script/dmg.sh              # build + Kilat.app + DMG → target/release/bundle/dmg/Kilat-<versi>-arm64.dmg
script/dmg.sh --no-build   # pakai Kilat.app yang sudah ada
```

Buka DMG lalu seret `Kilat.app` ke `Applications`. App hanya ditandatangani ad-hoc (belum
notarisasi Apple), jadi di Mac lain yang mengunduh DMG ini macOS akan memblokir pembukaan pertama:
buka System Settings → Privacy & Security → "Open Anyway" (atau
`xattr -dr com.apple.quarantine /Applications/Kilat.app`). Notarisasi butuh Apple Developer ID.

## Install

```sh
cargo packager -p kilat-app --release
ditto target/release/bundle/macos/Kilat.app /Applications/Kilat.app
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f /Applications/Kilat.app
```

Hapus: `rm -rf /Applications/Kilat.app` (config dan log di bawah tidak ikut terhapus).

## Menjalankan

```sh
target/release/kilat path/ke/project [file ...]
open -a Kilat file.rs                 # file → tab di window yang terbuka
open -a Kilat path/ke/project         # folder → window baru
```

Dari Finder: klik kanan file → Open With → Kilat (atau double-click kalau Kilat dijadikan
default lewat Get Info → "Open with" → "Change All…"), atau seret folder ke ikon Kilat di Dock.
Tanpa argumen, window kosong terbuka; Cmd+O memilih file dan/atau folder.

- Config: `~/Library/Application Support/Kilat/` (`settings.toml`, `keymap.toml`, `drafts/`,
  `themes/<nama>.toml` atau tema VS Code `themes/<nama>.json`). Dibuat otomatis dari default saat pertama jalan; `settings.toml`
  dipantau dan diterapkan ulang tanpa restart. Override lokasi dengan `KILAT_CONFIG_DIR`.
- Log: `~/Library/Logs/Kilat/kilat.log` (level `info`). Debug: `KILAT_LOG=debug`.
  Override lokasi dengan `KILAT_LOG_DIR`.

### Keybinding default (VS Code macOS, bisa diubah di `keymap.toml`)

| Aksi | Tombol | Aksi | Tombol |
| --- | --- | --- | --- |
| Quick open | Cmd+P | Find / replace | Cmd+F / Cmd+Option+F |
| Find in project | Cmd+Shift+F | Toggle sidebar | Cmd+B / ikon di title bar |
| File baru / buka file/folder | Cmd+N / Cmd+O | Simpan / simpan semua | Cmd+S / Cmd+Option+S |
| Tutup tab / buka lagi | Cmd+W / Cmd+Shift+T | Tab berikut / sebelumnya | Cmd+Option+→ / ← |
| Ke baris | Cmd+G | Pilih kemunculan berikut | Cmd+D |
| Tambah kursor | Option+klik | Toggle komentar | Cmd+/ |
| Duplikat baris | Cmd+Shift+D | Pindah baris | Option+↑ / ↓ |
| Soft wrap | Option+Z | Undo / redo | Cmd+Z / Cmd+Shift+Z |
| Zoom | Cmd+= / Cmd+- / Cmd+0 | Settings | Cmd+, |

## Mengukur performa

```sh
script/measure.sh                                   # build release + 3 run: startup, RAM, ukuran → docs/BASELINE.md
script/measure.sh --no-build --note "catatan" DIR FILE1 FILE2 FILE3   # metrik "1 project, 3 tab"
script/perf-tests.sh                                # headless: highlight, scroll, ketik, buka+highlight → docs/BASELINE_SCROLL.md
script/scroll-bench.sh                              # scroll di app sungguhan (butuh layar aktif)
```

`measure.sh` menjalankan binary release 3 kali, menunggu baris `startup_ms=` di log, membiarkan
app idle 3 detik, mengambil RSS (`ps`) dan phys_footprint (`footprint`), mengukur ukuran binary
dan `Kilat.app`, lalu menambah satu baris ke `docs/BASELINE.md`. Fixture dibuat ulang dengan
`python3 script/gen-fixtures.py` (±200 file campuran + 1 file Rust 10.000 baris).

Hasil terakhir (MacBook arm64, layar terkunci saat diukur): startup median 183 ms, RSS 108–127 MB
dengan 3 tab (phys_footprint 68–70 MB), `Kilat.app` 27,9 MB, parse + highlight 10.000 baris 74 ms,
buka file 10.000 baris sampai ter-highlight 83 ms, frame scroll terlama 1,0 ms, latensi ketik
terlama 4,4 ms.

## Struktur crate

| Crate | Isi |
| --- | --- |
| `kilat-app` | binary `kilat`: window, sidebar (file tree / cari), tab, find bar, quick open, keymap, tema, watcher, logging |
| `kilat-config` | `settings.toml`, `keymap.toml`, lokasi config, tulis atomik, draft autosave |
| `kilat-workspace` | model workspace, file tree lazy (menghormati `.gitignore`), operasi file, watcher FSEvents, index quick open |
| `kilat-editor` | trait `EditorBackend` di atas `CodeEditor` gpui-component, highlighter kilat-syntax, operasi edit baris, muat/simpan file |
| `kilat-syntax` | registry 18 bahasa, grammar tree-sitter statis (Blade di-vendor), query, injection, pemetaan scope, bracket pair |
| `kilat-search` | find/replace dalam file (regex, case), find in project (mesin ripgrep, streaming) |
| `kilat-theme` | format tema TOML, tema bawaan "Kilat Dark", importer tema VS Code |

## Status fitur

| Fitur | Status |
| --- | --- |
| Window, sidebar (Cmd+B), status bar, log startup | ✅ T1 |
| `settings.toml` / `keymap.toml` dengan default, validasi, `schema_version` | ✅ T2 |
| File tree lazy, `.gitignore` (redup 50%), symlink keluar root tidak diikuti | ✅ T3 |
| Aksi file tree: baru, folder, ganti nama, Trash, tampilkan di Finder | ✅ T3b |
| Highlight tree-sitter 18 bahasa + injection (Blade, Vue, Markdown, HTML, PHP) | ✅ T4, T8 |
| Editor `CodeEditor` + file besar read-only + tolak non-UTF-8 | ✅ T5 |
| Tab preview/permanen, dirty, tutup/buka lagi | ✅ T6 |
| Edit, save atomik, undo/redo, draft autosave (hot exit) | ✅ T7 |
| Bracket pair colorization, tema TOML Kilat Dark, hot-reload settings | ✅ T9 |
| Find in file + replace (regex, case) | ✅ T10 |
| File watcher: reload otomatis, banner konflik | ✅ T11 |
| Quick open fuzzy (Cmd+P) | ✅ T12 |
| Find in project streaming (Cmd+Shift+F) | ✅ T13 |
| Multi-cursor (Cmd+D, Option+klik), komentar, duplikat/pindah baris, auto-indent | ✅ T14 |
| Sisa keybinding (Cmd+O, Cmd+G, zoom, Cmd+,), menu bar | ✅ T14b |
| Packaging `Kilat.app` + verifikasi metrik | ✅ T15 |
| Pemakaian harian 10 hari (G2) | ⏳ menunggu pemakaian oleh Alfian |
| Scroll diukur di app sungguhan dengan layar aktif | ⏳ T5b |
| Importer tema VS Code (`themes/<nama>.json`) | ✅ T16 |
| Buka file/folder dari Finder, `open -a Kilat`, Cmd+O untuk file | ✅ T17 |
| Tombol buka/tutup sidebar di title bar | ✅ T18 |

Di luar scope v1: LSP, terminal, git panel, AI, extension, formatter (lihat PRD).

## Lisensi

MIT, lihat [LICENSE](LICENSE). Grammar Blade (submodule) MIT © Emran Mashhadi Ramezan;
query tree-sitter yang disalin mencantumkan sumbernya di baris pertama tiap file.
