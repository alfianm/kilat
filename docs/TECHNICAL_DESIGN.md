# Technical Design: Kilat

Oct 27, 2026 · @Alfian maulana

Kilat adalah satu binary Rust, satu process, tanpa JS runtime dan tanpa subprocess: GPUI untuk rendering, tree-sitter untuk highlighting, rope untuk buffer teks. Semua kerja berat (parse, search, index) jalan di background executor GPUI, UI thread hanya layout dan input. Kebutuhan produk dan scope ada di PRD.md; task per iterasi ada di PLAN.md.

## Arsitektur

```
 ┌──────────────┐  path,event  ┌──────────────────┐ Buffer entity ┌──────────────────┐ elemen baris ┌──────────────────┐
 │ Disk         │ ───────────▶ │ kilat-workspace  │ ────────────▶ │ kilat-editor     │ ───────────▶ │ GPUI Kit + Metal │
 │ file sumber  │              │ file tree lazy   │               │ Buffer: rope+tree│              │ layout baris     │
 │ .gitignore   │              │ watcher + reload │               │ file, undo, draft│              │ CodeEditor elem. │
 │ FSEvents     │              │ index quick open │               │ trait EditorBack.│              │ input + keymap   │
 └──────────────┘              └────────▲─────────┘               └────────▲─────────┘              └────────▲─────────┘
                                hasil stream                        span highlight                    warna, keymap
                               ┌────────┴─────────┐               ┌────────┴─────────┐              ┌────────┴─────────┐
                               │ kilat-search     │               │ kilat-syntax     │              │ kilat-theme/cfg  │
                               │ mesin ripgrep    │               │ parse tree-sitter│              │ tema TOML        │
                               │ find file/project│               │ injection Blade/ │              │ settings + keymap│
                               │ hasil streaming  │               │ Vue, scope+brckt │              │ draft autosave   │
                               └──────────────────┘               └──────────────────┘              └──────────────────┘
 ┌────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
 │ Background executor GPUI: parse, search, index, dan watcher berjalan di luar UI thread                              │
 └────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

Alur utama berjalan kiri ke kanan: disk → workspace → editor → GPUI. Tiga crate pendukung menyuplai hasil ke crate di atasnya, dan semua kerja beratnya dijalankan di background executor supaya UI thread hanya mengurus layout dan input.

## Stack dan versi

Per 27 Oktober 2026; cek ulang saat mulai, ekosistem ini bergerak mingguan.

| Lapisan | Pilihan | Catatan |
| --- | --- | --- |
| UI framework | GPUI lewat `gpui-kit = "0.7"` | [GPUI Kit](https://github.com/longbridge/gpui-kit) mem-pin snapshot `gpui-pre` yang cocok dan re-export GPUI, `gpui-base`, `gpui-component`; satu dependency di `Cargo.toml` |
| GPUI upstream | `gpui-pre` 0.3.x, snapshot mingguan dari repo Zed | Rilis 0.3.9 pada 12 Oktober 2026 ([docs.rs](https://docs.rs/crate/gpui-pre-platform/0.3.9)); masih pre-1.0 dan sering breaking antar versi, jadi pin exact dan upgrade terjadwal |
| Editor core | `CodeEditor` dari `gpui-component` (fitur `tree-sitter` + `tree-sitter-<lang>`) | Diklaim stabil sampai 200K baris dengan tree-sitter highlighting; ini jalur tercepat ke MVP, lihat ADR-2 untuk fallback custom element |
| Highlighting | `tree-sitter` + grammar statis per bahasa | Query `highlights.scm` / `injections.scm` diambil dari repo grammar resmi atau nvim-treesitter, disimpan di `crates/kilat-syntax/queries/<lang>/` |
| Text buffer | Rope (bawaan editor gpui-component; `ropey` kalau custom) | Posisi internal byte offset, konversi ke grapheme hanya saat render |
| File tree & search | `ignore`, `grep-searcher`, `grep-regex`, `notify` (FSEvents), `nucleo` | Semua dari ekosistem ripgrep/helix, sudah teruji di project besar |
| Config & tema | `serde`, `toml`, `directories` | File di `~/Library/Application Support/Kilat/` |
| Logging | `tracing` + `tracing-appender` | Rotasi harian ke file, level `info`; `debug` lewat env `KILAT_LOG` |

## Struktur crate (Cargo workspace)

- `kilat-app`: binary; `gpui_kit::application()`, window, root view, keymap, dispatch action.
- `kilat-workspace`: model project (root path, file tree lazy, watcher, index quick open).
- `kilat-editor`: adapter di atas `CodeEditor` gpui-component; satu trait `EditorBackend` supaya implementasi bisa diganti (ADR-2).
- `kilat-syntax`: registry bahasa, bundle grammar, loader query, pemetaan capture → scope tema, bracket colorizer.
- `kilat-search`: find in file, find in project (streaming hasil), replace.
- `kilat-theme`: parser tema TOML, importer tema VS Code (stretch).
- `kilat-config`: `settings.toml`, `keymap.toml`, autosave draft, migrasi versi config.

Pertimbangkan satu workspace Cargo bersama dengan project HTTP client GPUI kamu, atau minimal crate `gpui-common` yang dibagi: dock layout, tema, dan keymap loader sama persis di kedua app.

## Threading dan alur data

1. Buka file: `kilat-workspace` membaca file di background, deteksi bahasa dari ekstensi dan shebang, buat `Buffer` entity, parse awal tree-sitter di background, lalu kirim ke UI.
2. Ketik: edit masuk ke rope di UI thread (O(log n)), `InputEdit` dikirim ke parser. File < 2.000 baris: parse sinkron (< 2 ms). Lebih besar: parse di background, highlight lama tetap tampil sampai tree baru siap, supaya tidak flicker.
3. Render: hanya baris terlihat + 20 baris buffer yang di-layout; span highlight diambil dari query cursor tree-sitter untuk rentang byte yang terlihat saja, bukan seluruh file.
4. Simpan: tulis ke file sementara di folder yang sama lalu `rename` atomik; mtime disimpan untuk deteksi konflik dengan perubahan dari luar.
5. Watcher: event FSEvents di-debounce 50 ms; buffer yang tidak dirty di-reload otomatis, yang dirty menampilkan pemberitahuan "berubah di disk" di bawah kode.

## Model data inti

- `Workspace { root: PathBuf, tree: FileTree, buffers: Vec<Entity<Buffer>>, active: Option<BufferId> }`
- `Buffer { path: Option<PathBuf>, rope: Rope, language: LanguageId, tree: Option<tree_sitter::Tree>, dirty: bool, disk_mtime: Option<SystemTime>, undo: UndoStack }`
- `Language { id, grammar: fn() -> tree_sitter::Language, highlights: Query, injections: Option<Query>, brackets: Option<Query>, indents: Option<Query>, extensions: Vec<&str>, line_comment: Option<&str> }`

## Budget memori

Angka perkiraan, wajib diukur di task T1 dengan hello-world GPUI Kit sebelum disetujui.

- Baseline GPUI + Metal + font system: 40–70 MB.
- 18 grammar tree-sitter statis: 15–25 MB (bisa dikurangi dengan lazy `dlopen` di v1.1 kalau perlu).
- Buffer, tree, dan index untuk 3 file terbuka di project 5.000 file: < 20 MB.
- Sisa headroom ke target 150 MB: 35–75 MB. Kalau baseline ternyata > 90 MB, target direvisi ke 200 MB, bukan dipaksakan.

## Keamanan

- Nol network call di v1; tidak ada dependency HTTP di `Cargo.lock` (dicek di CI dengan `cargo deny`).
- File tree tidak mengikuti symlink keluar dari root workspace secara default.
- Tidak ada eksekusi shell dari konten file atau nama file. Formatter eksternal (v1.1) dipanggil dengan `Command::new(bin).args([...])` tanpa shell, path binary wajib absolut di `settings.toml`.
- Folder draft autosave dibuat dengan permission `0700`.
- `cargo audit` dan `cargo deny` jalan di CI; dependency baru butuh justifikasi di PR.

## Testing

- `kilat-syntax`: golden test per bahasa, fixture file → daftar span `(byte_range, scope)` yang diharapkan; gagal kalau query berubah tanpa update fixture.
- `kilat-editor`: `#[gpui::test]` untuk input, multi-cursor, undo/redo, autosave.
- `kilat-search`: unit test regex, case, dan ignore rules.
- Benchmark `criterion`: parse + highlight file 10.000 baris, target < 100 ms; jalan di CI dan gagal kalau regresi > 20%.
- CI: GitHub Actions `macos-14` (arm64): `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo build --release`, cek ukuran binary < 30 MB.

## Build dan distribusi

- Profil release: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
- Bundling `.app` dengan `cargo-packager`; ad-hoc codesign cukup untuk pemakaian pribadi. Developer ID + notarization hanya kalau dibagikan ke tim SMKARIER.
- Versi config disimpan di `settings.toml` (`schema_version = 1`) supaya migrasi ke depan tidak merusak file user.

## Keputusan arsitektur (ADR)

Hanya lima keputusan yang mahal diubah; sisanya boleh diputuskan di tengah jalan lewat log keputusan di PLAN.md.

**ADR-1. GPUI lewat `gpui-kit`, bukan `gpui-pre` langsung dan bukan Tauri/Electron/egui.**
Alasan: `gpui-kit` sudah membawa dock layout, tab, tree, input, tema, dan code editor yang dipakai produksi di Longbridge Pro, jadi 60–70% UI non-editor tidak perlu ditulis dari nol. Ditolak: Tauri/Electron karena WebView mengulang masalah memori Antigravity; egui/iced karena text rendering untuk editor kode jauh lebih lemah; `gpui-pre` polos karena kamu akan menulis ulang komponen yang sudah ada di kit. Risiko: dependency ganda (kit + snapshot GPUI) yang sama-sama sering breaking; mitigasi di ADR-5.

**ADR-2. Editor v1 memakai `CodeEditor` gpui-component di balik trait `EditorBackend`; custom element hanya kalau budget gagal.**
Alasan: editor custom (rope + virtual scroll + text layout + multi-cursor + tree-sitter) adalah 4–6 minggu kerja sendiri, dan itu sebelum highlighting benar. Memakai komponen yang ada membawa MVP ke pemakaian harian dalam 2–3 minggu. Trait `EditorBackend` (open, edit, cursor, highlight spans, scroll) membatasi radius ledakan kalau nanti diganti: workspace, search, tema, dan config tidak ikut berubah. Ditolak: langsung custom element karena risiko project mati sebelum dipakai; wrap `editor` crate milik Zed karena tidak dipublikasikan sebagai crate dan menarik separuh workspace Zed. Pemicu migrasi ke custom: RAM idle > 200 MB atau input latency > 16 ms yang tidak bisa diperbaiki di sisi kit dalam 1 minggu.

**ADR-3. Tree-sitter dengan grammar di-link statis, bukan TextMate/Syntect dan bukan grammar dinamis.**
Alasan: tree-sitter memberi injection (Blade, Vue, Markdown) dan bracket pairing yang benar secara struktural; Syntect (regex TextMate) salah di nested language dan lebih lambat di file besar. Statis supaya tidak ada download, tidak ada folder grammar yang bisa rusak, dan binary tetap satu file. Ditolak: grammar dinamis via `dlopen` karena menambah permukaan serangan dan masalah codesign di macOS; ditunda ke v1.1 hanya kalau ukuran binary > 30 MB.

**ADR-4. Satu process, tanpa plugin host, tanpa network, di v1.**
Alasan: inilah sumber utama "ringan". Setiap subprocess (LSP, extension host, updater) menambah 50–300 MB dan membuat angka idle tidak bisa dijanjikan. Ditolak: extension system berbasis WASM atau JS (`gpui-shell`) karena memerlukan API stabil yang belum ada; LSP di v1 karena memaksa process manager dan UI diagnostics sebelum editor dasarnya matang. LSP masuk v2 sebagai opt-in per bahasa dengan budget terpisah.

**ADR-5. Versi GPUI dan kit di-pin exact, upgrade terjadwal 4–6 minggu sekali sebagai task tersendiri.**
Alasan: `gpui-pre` dirilis mingguan dan pre-1.0; `gpui-kit` mengikutinya. Tanpa jadwal, setiap `cargo update` bisa menghabiskan satu sesi kerja untuk memperbaiki API yang berubah. Ditolak: tracking git `main` karena build tidak reproducible; tidak pernah upgrade karena akan terkunci di API lama saat fitur v2 dibutuhkan.

**ADR-6 (ditunda, bukan keputusan).** Format tema: TOML sendiri vs. kompatibel penuh tema VS Code. Diputuskan setelah T9 selesai dan terlihat seberapa banyak scope TextMate yang bisa dipetakan rapi.

## Lampiran

**A. Struktur repo**

```
kilat/
├── Cargo.toml                 # workspace, profil release
├── deny.toml                  # cargo-deny: lisensi + larangan crate network
├── crates/
│   ├── kilat-app/             # binary, window, root view, keymap
│   ├── kilat-workspace/
│   ├── kilat-editor/
│   ├── kilat-syntax/
│   │   └── queries/<lang>/    # highlights.scm, injections.scm, brackets.scm, indents.scm
│   ├── kilat-search/
│   ├── kilat-theme/
│   │   └── themes/kilat-dark.toml
│   └── kilat-config/
├── docs/
│   ├── PLAN.md                # sumber kebenaran (plan-build-loop)
│   ├── BASELINE.md            # hasil pengukuran per commit
│   └── agents/                # memory per agent
├── tests/fixtures/<lang>/     # file contoh + golden span
└── .github/workflows/ci.yml
```

**B. Dependencies awal** (versi dicek saat T1; `gpui-kit` menentukan versi GPUI)

```toml
[workspace.dependencies]
gpui-kit = { version = "0.7", features = ["tree-sitter"] }
tree-sitter = "0.25"
tree-sitter-rust = "0.24"
tree-sitter-typescript = "0.23"
tree-sitter-php = "0.24"
tree-sitter-html = "0.23"
tree-sitter-json = "0.24"
ropey = "1"
ignore = "0.4"
grep-searcher = "0.1"
grep-regex = "0.1"
notify = "8"
nucleo = "0.5"
serde = { version = "1", features = ["derive"] }
toml = "0.9"
directories = "6"
tracing = "0.1"
tracing-appender = "0.2"
anyhow = "1"
thiserror = "2"

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
```

Catatan: beberapa grammar (Blade, Vue, Dockerfile) tidak punya crate resmi yang rapi; untuk itu vendorkan grammar sebagai git submodule di `crates/kilat-syntax/grammars/` dan compile lewat `build.rs` dengan crate `cc`. Angka versi di atas perkiraan dari ekosistem saat ini; `cargo add` akan memberi versi stabil terbaru saat T1.

**C. Template `settings.toml`**

```toml
schema_version = 1

[editor]
font_family = "JetBrains Mono"
font_size = 14.0
line_height = 1.5
tab_size = 4
insert_spaces = true
soft_wrap = false

[theme]
name = "kilat-dark"
bracket_colors = ["#FFD700", "#DA70D6", "#179FFF"]

[files]
respect_gitignore = true
max_highlight_bytes = 5_000_000
autosave_draft_secs = 5
```

**D. Referensi**

- [GPUI Kit](https://github.com/longbridge/gpui-kit): repo, arsitektur tiga lapis, contoh `example-editor`
- [gpui-pre di docs.rs](https://docs.rs/crate/gpui-pre-platform/0.3.9): snapshot mingguan GPUI dan daftar fitur platform
- [Zed](https://github.com/zed-industries/zed): referensi implementasi editor di GPUI, query tree-sitter per bahasa di `crates/languages/src/<lang>/`
