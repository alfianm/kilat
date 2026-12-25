# PLAN: Kilat, code editor ringan berbasis GPUI

> Sumber kebenaran untuk pekerjaan ini. Baca seluruhnya sebelum mengerjakan task apa pun. Update di iterasi yang sama saat ada keputusan atau perubahan.

Status: disetujui (2026-12-23)
Keterangan: v1 (T1–T19) dan tampilan baru (T20–T31) selesai dibangun; menunggu G2 (pemakaian harian) dan T5b (ukur scroll di layar aktif)
Terakhir diupdate: 2026-12-24

## Goal

Kilat adalah code editor desktop native (Rust + GPUI) untuk macOS yang mengganti Antigravity untuk kerja harian buka-edit-save: RAM idle < 150 MB, startup < 300 ms, syntax highlighting tree-sitter setara VS Code. Berhasil berarti dipakai 10 hari kerja berturut-turut tanpa balik ke VS Code untuk edit biasa. Latar belakang dan requirement lengkap di PRD.md; stack dan ADR di TECHNICAL_DESIGN.md.

## Scope

**Termasuk**
- Buka folder sebagai workspace; file tree lazy yang menghormati `.gitignore`
- Tab multi-file dengan preview/permanen dan dirty indicator
- Syntax highlighting tree-sitter untuk 18 bahasa (PHP, Blade, JS, TS, TSX, Vue, HTML, CSS, JSON, YAML, TOML, Markdown, Rust, Go, Python, SQL, Shell, Dockerfile) dengan injection
- Bracket pair colorization 3 warna + highlight pasangan di kursor
- Editing dasar: multi-cursor sederhana, undo/redo, auto-indent, comment toggle, duplicate/move line
- Find in file + replace; find in project (ripgrep); quick open fuzzy
- File watcher dengan reload otomatis dan banner konflik
- Satu tema gelap bawaan (TOML) dan `settings.toml` + `keymap.toml`

**Tidak termasuk** (sengaja ditunda atau di luar tanggung jawab)
- LSP, autocomplete, go-to-definition (v2)
- Terminal, git panel, debugger, extension system, fitur AI
- Formatter (v1.1 lewat binary eksternal)
- Linux dan Windows (v1.2)
- Collaboration, remote dev, settings sync, importer tema VS Code (stretch T16)

## Constraint & konvensi

- Stack & versi: Rust stable terbaru, edition 2024; `gpui-kit = "0.7"` di-pin exact lewat `Cargo.lock`; `tree-sitter` 0.25; target macOS 14+ arm64.
- Pola yang wajib diikuti: Cargo workspace dengan crate `kilat-app`, `kilat-workspace`, `kilat-editor`, `kilat-syntax`, `kilat-search`, `kilat-theme`, `kilat-config`; editor hanya diakses lewat trait `EditorBackend`; kerja berat lewat `cx.background_executor()`; `anyhow` di binary, `thiserror` di library crate; tidak ada `unwrap()` di luar test.
- Keamanan & data: nol network call (dicek `cargo deny`); save atomik temp + rename; tidak ada eksekusi shell dari konten atau nama file; symlink keluar root workspace tidak diikuti; folder draft `0700`.
- UI: komponen dari `gpui-component`; keybinding default VS Code macOS; viewport minimum 1280x800.
- Testing: golden test span highlight per bahasa; `#[gpui::test]` untuk perilaku editor; benchmark `criterion` parse 10.000 baris < 100 ms; CI `macos-26`: fmt, clippy `-D warnings`, test, release build, cek binary < 30 MB.
- Lain-lain: upgrade `gpui-kit`/`gpui-pre` hanya lewat task `U-n` tiap 4–6 minggu; semua angka performa dicatat di `docs/BASELINE.md` dengan tanggal dan commit.
- Perintah verifikasi (level dasar): `script/verify.sh` (fmt, clippy, test, build release); selama iterasi `SKIP_RELEASE=1 script/verify.sh`. Level perf: `script/perf-tests.sh`, ditambah `script/measure.sh` di T31. Gambar uji tampilan (T20): `cargo test -p kilat-app -- --ignored ui_shots` menulis `target/ui-shots/*.png`.
- Efek samping verifikasi: build memakai CPU penuh; `script/measure.sh` membuka dan menutup window Kilat; `script/perf-tests.sh` menulis baris baru ke `docs/BASELINE_SCROLL.md`.
- Git: commit otomatis per task: tidak

## Keputusan arsitektur

Ringkasan; alasan lengkap dan alternatif yang ditolak ada di TECHNICAL_DESIGN.md.

1. **GPUI lewat `gpui-kit`**: UI non-editor sudah tersedia dan dipakai produksi. Ditolak: Tauri/Electron (memori), egui/iced (text rendering), `gpui-pre` polos (tulis ulang komponen).
2. **Editor v1 = `CodeEditor` gpui-component di balik trait `EditorBackend`**: MVP 2–3 minggu, bukan 6–8. Ditolak: custom element sejak awal (risiko project mati). Pemicu migrasi: RAM idle > 200 MB atau latency > 16 ms yang tidak teratasi dalam 1 minggu.
3. **Tree-sitter, grammar statis**: injection dan bracket benar secara struktural; satu binary. Ditolak: Syntect (nested language), grammar dinamis (codesign, permukaan serangan).
4. **Satu process, tanpa plugin host, tanpa network**: sumber utama "ringan". Ditolak: extension WASM/JS dan LSP di v1.
5. **Pin exact + upgrade terjadwal**: `gpui-pre` rilis mingguan dan pre-1.0. Ditolak: tracking git `main`, atau tidak pernah upgrade.
6. **Navigasi satu kolom, tanpa title bar, tab bar, dan status bar** (2026-12-23, menggantikan tata letak ala VS Code di PRD): ruang di luar kolom kiri sepenuhnya untuk kode. Ditolak: tab mendatar + status bar ("Usulan pertama"), karena aksen, tree tanpa ikon, kolom cari di judul, dan kerapatannya tidak cocok menurut user.
7. **Warna baru masuk format tema sebagai field opsional**: tema TOML user dan tema VS Code yang sudah ada tetap terbaca. Ditolak: warna ditulis langsung di kode (tema lain jadi campur aduk) dan field wajib (tema user berhenti terbaca).

## Tampilan "Arah baru" (acuan T20–T31)

Arah dipilih user pada 2026-12-23 dari [kanvas Mockup UI Kilat](https://claude.ai/artifact/L22P1CcMgzoXAjt288yjw6#artboard-Arah-Baru) (hanya bisa dibuka pemiliknya). Nilai di bawah ini yang mengikat; kanvas dipakai untuk melihat susunannya.

- **Susunan:** kolom kiri berisi nama folder, Cari file, Cari di project, Terbuka, dan File. Isi title bar, tab bar, dan status bar pindah ke baris atas 44 px: tombol window dan nama folder di kiri; nama file, folder, posisi kursor, dan bahasa di kanan.
- **Tanda menyala:** file aktif ditandai kotak kecil berwarna aksen di belakang tanda bahasanya, di daftar Terbuka, baris atas, dan palet. Baris aktif di daftar Terbuka sewarna halaman kode.
- **Warna Kilat Dark yang berubah:** `sidebar` #1B1E24, `muted` #9AA1AE, `gutter` #8C94A3, `gutter_active` #E6EAF2, `accent` #D6E4FF.
- **Warna baru:** `strong` #E6EAF2 (nama file aktif, judul), `row_active` #23272F, `row_hover` #262A32, `raised` #3A404D (baris terpilih di palet, pemberitahuan), `field_border` #747C91, `match` #434A59, `match_text` #F0F2F5, `guide` #343A45. Tulisan di atas aksen memakai `sidebar`. `muted` tidak dipakai di atas `raised` (hanya 4,0:1); folder di baris terpilih palet memakai `foreground`, seperti di mockup.
- **Ukuran:** baris 28 px dengan teks 14 px; kode 14 px dengan tinggi baris 21 px (bawaan editor); judul bagian 28 px dengan teks 12 px; sidebar awal 272 px dan tetap bisa digeser; tanda 20 px di baris, 22 px di baris atas; kolom nomor baris 44 px + jarak 20 px; palet 640 px atau lebar window dikurangi 24 px, 56 px dari atas, baris 32 px.
- **Tanda bahasa** (warna mengikuti scope sintaks tema): PHP `$` keyword, Blade `@` tag, Rust `&` constant, Python `>>` type, Go `:=` operator, TypeScript `TS` function, TSX `<>` function, Vue `V` string, JSON `{}` type, Markdown `#` foreground, Dockerfile `≡` function, lainnya `*` muted. Usulan, belum ada di mockup: JavaScript `JS` type, HTML `</` tag, CSS `::` function, YAML `:` operator, TOML `[]` constant, SQL `%` keyword, Shell `>_` string.
- **Perilaku baru yang ikut dari mockup:** "Terakhir dibuka" dan `:baris` di Cmd+P; panah, Enter, dan warna sintaks di hasil pencarian project; tombol File baru dan Folder baru di sidebar; tombol "Buka lagi file yang ditutup"; tombol "Simpan" di pemberitahuan draft.
- **Tidak termasuk:** mengetik nama file baru langsung di tree (tetap lewat dialog yang ada); pilihan aksen lain, ikon file, dan ukuran Rapat (di kanvas hanya pembanding); tema terang; mengurutkan file terbuka dengan drag.
- **Risiko:** (1) Per 2026-12-23 folder `target/` tidak ada, sebagian dependency tidak ada di cache Cargo, dan Rust di mesin ini (1.100.1, 2026-11-25) lebih baru dari saat T19. Jalankan `script/verify.sh` pada kode sekarang sebelum T20; kalau merah, perbaiki terpisah dulu. (2) `Kilat.app` 28,0 MB dari batas 30 MB: jangan menambah crate atau font ke binary. (3) Saat sidebar disembunyikan, daftar file terbuka ikut tersembunyi; berpindah file lewat Cmd+P atau Cmd+Option+→/←.

## Task list

Urut berdasarkan dependensi. Satu task = satu sesi fokus, 1–5 file, AC bisa dijawab ya/tidak. Gate G1 setelah T4, gate G2 setelah T11.

- [x] **T1. Scaffold workspace Cargo + hello-world GPUI Kit + pengukuran baseline**
  - Selesai: window 1280x800 + sidebar (resizable dock kiri, Cmd+B) + status bar; `startup_ms` di log; `script/measure.sh` → `docs/BASELINE.md` (startup median 187 ms, RSS 86,3 MB, binary 10 MB); CI `.github/workflows/ci.yml` ditulis (belum pernah jalan di GitHub: repo belum di-push)
  - AC: `cargo run --release` membuka window kosong dengan dock layout; log mencetak waktu startup dalam ms
  - AC: RAM idle (Activity Monitor, Real Memory) dan ukuran binary dicatat di `docs/BASELINE.md`
  - AC: CI GitHub Actions `macos-14` hijau: fmt, clippy `-D warnings`, test, release build
  - Depends on: -
- [x] **T2. `kilat-config`: loader `settings.toml` + `keymap.toml` dengan default dan `schema_version`**
  - Selesai: loader generik (tidak ada → dibuat atomik dari template; rusak/skema lebih baru → `LoadStatus::Invalid` + log error, default dipakai, file user tidak disentuh); validasi/clamp nilai; keymap = override per nama aksi di atas tabel PRD Lampiran A; 16 unit test + test keystroke default ter-parse GPUI; app memuat config saat start dan menerapkan font editor
  - AC: file tidak ada → dibuat dari default; file rusak → error jelas di log, app tetap jalan dengan default
  - AC: unit test untuk 3 kasus (tidak ada, valid, rusak)
  - Depends on: T1
- [x] **T3. `kilat-workspace`: model workspace + file tree lazy yang menghormati `.gitignore`**
  - Selesai: `Workspace::open` hanya kanonikalisasi root; `list_dir` per folder di background executor; `FileTree` (expand/collapse + baris datar) dirender dengan `uniform_list`; entri di-ignore `opacity(0.5)`; symlink keluar root/rusak = `ExternalSymlink` (tidak bisa dibuka/expand). Test: 50.000 file < 200 ms, ignore + negasi + `.gitignore` bersarang, symlink, `#[gpui::test]` expand + event buka file (klik tunggal = preview, ganda = permanen)
  - AC: project 50.000 file terbuka < 200 ms karena hanya root yang dibaca
  - AC: entri yang di-ignore tetap tampil dengan opacity 50%; symlink keluar root tidak diikuti
  - Depends on: T1
- [x] **T3b. Aksi file tree: new file, new folder, rename, delete (ke Trash), reveal in Finder** (ditambahkan saat review T3: ada di PRD tapi tidak punya task)
  - AC: nama divalidasi `validate_file_name`; delete memindah ke Trash (bukan hapus permanen); tree ter-refresh setelah aksi
  - Depends on: T3, T7
  - Selesai: menu konteks klik kanan di sidebar (File Baru, Folder Baru, Ganti Nama, Pindahkan ke Trash, Tampilkan di Finder) + Cmd+N; dialog nama `InputState`; operasi di `kilat-workspace` (cek root + nama, tidak pernah menimpa, `create_new`); Trash via crate `trash` metode NSFileManager; reveal via `App::reveal_path`; rename memindahkan tab terbuka (termasuk isi folder), Trash menutup tabnya. Test: ops + `#[gpui::test]` new/rename lewat window dengan `Root`
- [x] **T4. `kilat-syntax`: language registry + bundle 6 grammar pertama (Rust, TypeScript, TSX, PHP, HTML, JSON)**
  - Selesai: registry statis (ekstensi, nama file, shebang, komentar, grammar, query); query resmi disalin ke `crates/kilat-syntax/queries/<lang>/`; engine highlight sendiri dengan injection (PHP → HTML terbukti); pemetaan capture → 12 scope sesuai tabel PRD; golden test `tests/fixtures/<lang>/*.golden` (regenerasi `KILAT_UPDATE_GOLDEN=1`); bench criterion 77 ms (median), test `tests/perf.rs` 76 ms
  - AC: `Language::detect(path)` benar untuk semua ekstensi di tabel bahasa
  - AC: golden test span highlight per bahasa dari fixture di `tests/fixtures/<lang>/`
  - AC: benchmark parse + highlight 10.000 baris Rust < 100 ms
  - Depends on: T1
- [x] **G1. Gate: baseline RAM idle ≤ 90 MB; kalau lebih, revisi target di PRD sebelum lanjut**
  - Lulus: RSS idle T1 86,3 MB (phys_footprint 44 MB) ≤ 90 MB → target 150 MB tetap. Grammar belum di-link ke binary app sampai T5; diukur ulang di T5
  - Depends on: T1, T4
- [x] **T5. `kilat-editor`: trait `EditorBackend` + implementasi atas `CodeEditor`, mode read-only**
  - Selesai: trait `EditorBackend` + `CodeEditorBackend` (`EditorState`/`Editor` gpui-component); bahasa kilat-syntax didaftarkan ke `LanguageRegistry` (query sama dengan golden test); `load_file` di background (deteksi bahasa + shebang, > 5 MB read-only plain + banner, non-UTF-8 ditolak dengan pesan, batas keras 64 MB); klik tree / argumen CLI membuka file. Scroll 10.000 baris headless (CoreText asli): max 0,48 ms/frame release, 2,4 ms debug (`docs/BASELINE_SCROLL.md`). RSS dengan 3 file: 99,8 MB
  - AC: klik file di tree → isi tampil dengan highlight dari T4
  - AC: scroll file 10.000 baris tanpa frame > 16 ms (dicatat dari log frame time)
  - Depends on: T3, T4
- [ ] **T5b. Ukur scroll 10.000 baris di app sungguhan dengan layar aktif (`script/scroll-bench.sh`)** (ditunda: layar Mac terkunci selama eksekusi otonom, macOS hanya memberi 1 frame ke window; AC T5 dipenuhi lewat pengukuran headless `script/perf-tests.sh`)
  - AC: baris `scroll-bench (app)` di `docs/BASELINE_SCROLL.md` tanpa frame > 16 ms
  - Depends on: T5
- [x] **T6. Tab bar: preview vs permanen, dirty indicator, close/reopen**
  - Selesai: tab bar sendiri (italic = preview, `●` = dirty, tombol tutup); preview bersih diganti preview berikutnya, klik ganda di tree/tab = permanen; tab baru disisipkan setelah tab aktif; Cmd+W / Cmd+Shift+T (stack 20 path) / Cmd+Alt+→/←; root window punya focus handle sehingga keybinding global tetap jalan saat semua tab tertutup. Test: model preview/close/reopen + keystroke `cmd-w`/`cmd-shift-t` lewat keymap sungguhan
  - AC: klik tunggal = tab preview (italic, diganti preview berikutnya); klik ganda = permanen
  - AC: Cmd+W tutup, Cmd+Shift+T buka kembali tab terakhir
  - Depends on: T5
- [x] **T7. Editing dasar + save atomik + undo/redo + autosave draft**
  - Selesai: file biasa bisa diedit (file besar tetap read-only); Cmd+S / Cmd+Alt+S menulis lewat `atomic_write` (temp + `sync_all` + `rename`), mtime disimpan dan dicek (konflik → prompt Timpa/Batal); dirty + versi per dokumen; edit pada tab preview menjadikannya permanen; draft ditulis 5 detik setelah perubahan terakhir ke `drafts/` (0700, file 0600, nama = FNV-1a path), dipulihkan + banner saat file dibuka lagi, dihapus setelah save/"Jangan Simpan"; tutup tab dirty → prompt Simpan/Jangan Simpan/Batal; quit = hot exit (draft di-flush). Test gpui: crash → draft dipulihkan, undo/redo 100 langkah per langkah, Cmd+S + prompt lewat keymap sungguhan
  - AC: Cmd+S menulis lewat file temp + `rename`; mtime disimpan di buffer
  - AC: `kill -9` saat ada perubahan → draft dipulihkan saat file dibuka lagi
  - AC: undo/redo 100 langkah konsisten (gpui::test)
  - Depends on: T5
- [x] **T8. Injection + 12 grammar sisanya (Blade, Vue, JS, CSS, YAML, TOML, Markdown, Go, Python, SQL, Shell, Dockerfile)**
  - Selesai: 18 bahasa + 2 bahasa tersembunyi untuk injeksi (`markdown_inline`, `php_only`); Blade di-vendor (git submodule v0.12.3, `build.rs` + `cc`); query Vue/Blade ditulis sendiri; injeksi Blade (php_only, JS/CSS, Alpine/Livewire), Vue (script/style mengikuti `lang`, ekspresi template sebagai TS), Markdown (code fence, inline, front matter), Dockerfile (RUN → bash); alias bahasa didaftarkan ke registry editor. Golden test 18 bahasa + test AC injeksi Blade/Vue/Markdown. Binary release 27,1 MB
  - AC: file Blade: PHP, HTML, dan JS di `<script>` berwarna sesuai bahasanya masing-masing
  - AC: Vue SFC: template, script TS, style berwarna sesuai; golden test tiap bahasa
  - Depends on: T4
- [x] **T9. Bracket pair colorization + format tema TOML + tema "Kilat Dark"**
  - Selesai: `kilat_syntax::brackets` (pasangan dari `brackets.scm` di semua lapisan injeksi, kedalaman, kurung tanpa pasangan dari node MISSING/ERROR; 79 ms untuk 10.000 baris) dihitung di background (debounce 120 ms) dan dipasang sebagai `TextDecoration` (menimpa warna syntax); pasangan di kursor diberi background; format tema TOML `kilat-theme` + tema bawaan Kilat Dark (One Dark) + tema user di `<config>/themes/<nama>.toml`; tema dipetakan ke warna UI dan `HighlightTheme` gpui-component; `settings.toml` dipantau (polling 1 detik) → tema, warna kurung, font diterapkan ulang tanpa restart. Test: kedalaman/string/komentar/unmatched/generic/injeksi, warna per kedalaman di pane, hot-reload lewat gpui test
  - AC: 3 warna bergilir per kedalaman; kurung di dalam string/komentar tidak diwarnai
  - AC: kurung tanpa pasangan merah + underline; ganti tema di `settings.toml` berlaku tanpa restart
  - Depends on: T5, T8
- [x] **T10. Find in file + replace**
  - Selesai: find bar sendiri di atas editor (Cmd+F, Cmd+Alt+F dengan kolom ganti) memakai `kilat-search` (literal/regex crate `regex`, case-sensitive opsional, batas 100.000 hasil): semua hasil di-highlight live (lapisan dekorasi `Search`, hasil aktif warna berbeda), Enter/Shift+Enter navigasi memutar, toggle regex (Cmd+Alt+R) dan case (Cmd+Alt+C), ganti satu (mendukung `$1`) dan ganti semua (satu langkah undo), Esc menutup. Test: unit kilat-search + gpui test alur lengkap + Cmd+F lewat keymap sungguhan
  - AC: live highlight semua hasil; Enter/Shift+Enter navigasi; toggle regex dan case; replace one/all
  - Depends on: T7
- [x] **T11. File watcher: reload otomatis dan banner konflik**
  - Selesai: `kilat_workspace::watch` (notify/FSEvents rekursif, debounce 50 ms, `.git/` diabaikan; latensi 64 ms di unit test) → tree membaca ulang folder yang sudah dimuat (perubahan `.gitignore` membaca ulang aturan) dan editor membandingkan mtime: buffer bersih dimuat ulang di background (kursor dipertahankan; end-to-end 74 ms di gpui test dengan watcher sungguhan), buffer dirty/file dihapus → banner Muat ulang / Pertahankan; save milik Kilat sendiri tidak memicu konflik
  - AC: ubah file dari terminal → buffer bersih reload < 200 ms
  - AC: buffer dirty → banner "file berubah di disk" dengan pilihan reload/keep
  - Depends on: T7
- [ ] **G2. Gate: Kilat dipakai 10 hari kerja berturut-turut tanpa balik ke VS Code untuk edit biasa**
  - Menunggu pemakaian harian oleh Alfian (tidak bisa dikerjakan oleh agen). Eksekusi otonom lanjut ke T12.
  - Depends on: T6, T9, T10, T11
- [x] **T12. Quick open (Cmd+P) dengan index background + fuzzy `nucleo`**
  - Selesai: `FileIndex` (walker paralel `ignore`, menghormati `.gitignore`, `.git` dilewati, batas 500.000 file) dibangun di background saat workspace dibuka: 50.000 file 107 ms, pencarian 22 ms; fuzzy `nucleo-matcher` dengan bonus path + smart case; overlay Cmd+P (panah/Ctrl+N/P, Enter, Esc); index ditandai basi dari event watcher dan dibangun ulang saat Cmd+P. Test: `usrctrl` → `UserController.php` peringkat 1, alur Cmd+P lewat keymap sungguhan
  - AC: index 50.000 nama file < 1 s di background, UI tidak freeze
  - AC: query `usrctrl` menemukan `UserController.php` di 5 hasil teratas
  - Depends on: T3
- [x] **T13. Find in project (Cmd+Shift+F) dengan hasil streaming**
  - Selesai: `kilat_search::search_project` (walker paralel `ignore` + `grep-searcher`/`grep-regex`, menghormati `.gitignore`, file biner/> 10 MB dilewati, batas 10.000 baris, bisa dibatalkan) melaporkan hasil per file; 50.000 file: hasil pertama 5,5 ms, selesai 0,94 dtk. Panel CARI di sidebar (toggle EXPLORER/CARI), debounce 250 ms, toggle case/regex, hasil dikelompokkan per file dengan highlight; klik membuka file di baris + kolom (UTF-16) tepat lewat `open_at`. Test: unit kilat-search + gpui test alur Cmd+Shift+F
  - AC: hasil pertama tampil < 100 ms di project 50.000 file; hormati `.gitignore`
  - AC: klik hasil membuka file di baris dan kolom tepat
  - Depends on: T6, T12
- [x] **T14. Multi-cursor sederhana + aksi edit (Cmd+D, comment toggle, duplicate/move line, auto-indent)**
  - Selesai: operasi baris murni di `kilat_editor::ops` (toggle komentar baris/blok sesuai bahasa, duplikat, pindah baris, kata di kursor, kemunculan berikut) diterapkan sebagai satu langkah undo; Cmd+D (pilih kata → tambah kursor di kemunculan berikut), Cmd+/, Cmd+Shift+D, Option+↑/↓, Option+Z diikat di konteks editor kode (`Input && mode == editor`). Option+klik (tambah kursor), Esc (kembali ke satu kursor), dan auto-indent memakai perilaku bawaan `EditorState`. Test gpui per aksi lewat keystroke sungguhan
  - AC: setiap aksi punya gpui::test; Esc kembali ke satu kursor
  - Depends on: T7
- [x] **T14b. Sisa keybinding Lampiran A PRD: Cmd+O, Cmd+G, zoom, Cmd+, + menu bar** (ditambahkan saat review T14: ada di tabel keybinding PRD tapi tidak punya task)
  - AC: setiap aksi di `keymap::DEFAULT_BINDINGS` terpetakan ke aksi GPUI (test); Cmd+O membuka folder di window baru; Cmd+G `baris[:kolom]`; Cmd+=/Cmd+-/Cmd+0 zoom font editor; Cmd+, membuka `settings.toml`
  - Depends on: T14
  - Selesai: semua 27 aksi default terpetakan (test memastikan); menu bar macOS Kilat/File/Edit/View/Go; Cmd+O lewat dialog folder sistem → window baru; dialog Ke Baris; zoom 8–40 px; test gpui zoom + ke baris + parser `baris:kolom`
- [x] **T15. Packaging `.app`, profiling pass, dan verifikasi semua metrik PRD**
  - Selesai: `Kilat.app` lewat cargo-packager 0.11.8 (`[package.metadata.packager]`, ikon petir buatan `script/make-icon.py`, bundle id `dev.alfian.kilat`, ad-hoc codesign, terbukti terbuka lewat `open`); fallback `script/bundle.sh` dipakai CI. Metrik (docs/BASELINE.md, docs/BASELINE_SCROLL.md): `.app` 27,9 MB (< 30), startup median 183–208 ms (run pertama binary yang sudah pernah diluncurkan 237 ms), RSS idle 3 tab 108–127 MB (< 150; footprint 68–70 MB), parse+highlight 10.000 baris 74 ms, buka file 10.000 baris sampai ter-highlight 83 ms (< 100), frame scroll terlama 1,0 ms, latensi ketik terlama 4,4 ms (< 16). Profiling menemukan highlighter gpui-component menunda parse awal 150 ms → diganti highlighter kilat-syntax (lihat log)
  - AC: `.app` < 30 MB; startup < 300 ms; RAM idle sesuai target yang disetujui di G1
  - AC: hasil pengukuran dicatat di `docs/BASELINE.md` dengan tanggal dan commit
  - Depends on: T9, T10, T11, T13, T14
- [x] **T16 (stretch). Importer tema VS Code (`tokenColors` → scope Kilat)**
  - Selesai: `kilat_theme::import_vscode` (JSON/JSONC: komentar + koma menggantung) memetakan `colors` ke warna UI dan `tokenColors` ke 12 scope Kilat (kandidat scope TextMate per scope, selector awalan terpanjang, selector bertingkat dilewati); tema user `<config>/themes/<nama>.json` dipakai lewat `theme.name`. Test: One Dark Pro dan GitHub Dark (fixture resmi, MIT) terimpor dengan warna yang benar; scope tanpa aturan → foreground tanpa panic
  - AC: One Dark Pro dan GitHub Dark terimpor; scope yang tidak terpetakan jatuh ke foreground tanpa panic
  - Depends on: T9
- [x] **T17. Buka file/folder dari Finder (double-click, Open With, `open -a Kilat`) dan Cmd+O untuk file** (permintaan Alfian setelah v1: membuka satu file tanpa folder)
  - AC: file dari Finder/`open -a` terbuka sebagai tab di window aktif (atau window baru tanpa folder); folder membuka workspace di window baru dan window kosong ditutup; satu proses; Cmd+O memilih file dan/atau folder (bisa banyak); `Kilat.app` terdaftar di "Open With" tanpa merebut app default
  - Selesai: `open.rs` (URL `file://` → path dengan percent-decode, registry window, routing); `Application::on_open_urls` → channel → `open_paths` (URL yang datang sebelum window pertama dikumpulkan dulu supaya tidak ada window kosong ekstra); `CFBundleDocumentTypes` di `assets/Info.plist` (rank Alternate) digabung oleh cargo-packager dan `script/bundle.sh`. Test: parsing URL + routing gpui (file → window yang ada, folder → window baru, window kosong ditutup). Diuji di `/Applications/Kilat.app`: cold launch `open -a Kilat "…/halo dunia.rs"`, lalu file kedua dan folder ke proses yang sama
  - Depends on: T14b, T15
- [x] **T18. Tombol buka/tutup sidebar di title bar** (permintaan Alfian: sidebar hanya bisa lewat Cmd+B/menu)
  - AC: ikon panel kiri di samping tombol window membuka/menutup sidebar (sama dengan Cmd+B), tooltip menampilkan shortcut; drag dan double-click title bar tetap seperti macOS
  - Selesai: title bar digambar sendiri (`TitleBar` gpui-component, `appears_transparent`, judul di tengah); tombol ikon Lucide `panel-left` (seperti ikon sidebar Finder/Xcode) dengan latar halus saat sidebar terbuka. Test gpui: klik tombol menutup/membuka sidebar, Cmd+B tetap jalan. Dicek di app sungguhan: klik CGEvent membuka/menutup sidebar, double-click tombol tidak memperbesar window, double-click area kosong tetap zoom
  - Depends on: T1, T14b
- [x] **T19. Installer DMG** (permintaan Alfian)
  - AC: satu perintah menghasilkan DMG berisi `Kilat.app` + shortcut `/Applications`, tanpa unduhan saat build
  - Selesai: `script/dmg.sh` (hdiutil, format ULFO/lzfse, `hdiutil verify`), DMG 8,1 MB untuk app 28 MB; dicek dengan mount read-only: codesign app di dalamnya valid dan binary sama dengan versi terpasang
  - Depends on: T15
- [x] **T20. Gambar uji tampilan tanpa merekam layar** (S)
  - AC1: satu perintah menggambar window utama dengan `tests/fixtures/sample-project` pada 640×400, 1280×800, dan 1920×1080 ke `target/ui-shots/*.png`, tanpa membuka window dan tanpa izin rekam layar
  - AC2: hanya menambah dev-dependency `gpui-pre-platform`/`gpui-pre-apple` 0.3.10 (sudah ada di `Cargo.lock`) dengan fitur `test-support`; hasil `cargo tree -e normal -p kilat-app` sama sebelum dan sesudah
  - Catatan: percobaan. Kalau tidak jalan dalam anggaran S, berhenti dan laporkan; task lain tetap bisa dikerjakan dan tampilannya dicek user di aplikasi
  - Verifikasi: dasar
  - Depends on: -
  <details><summary>4 verifikasi lulus · review lulus · 4 file</summary><pre>
  - Bukti: {"head":"d294d5664b83cd6b03b76524b62f32ffe7b75757","checks":{"script/verify.sh":{"outcome":"pass","result":"Kondisi akhir: fmt, clippy, 152 test, dan build release lulus. Dua putaran sebelumnya gagal hanya di test waktu kilat-syntax saat mesin sibuk; dicatat di daftar flaky","at":"2026-12-22T23:23:34Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"AC1 pada kondisi akhir: tiga PNG tertulis berukuran 2x window, dan isinya sama untuk enam nilai SEED","at":"2026-12-22T23:23:34Z"},"cargo tree --locked -e normal,features -p kilat-app":{"outcome":"pass","result":"AC2 pada kondisi akhir: keluaran sama persis dengan sebelum T20, 6224 baris","at":"2026-12-22T23:23:35Z"},"cargo deny --offline check bans licenses sources":{"outcome":"pass","result":"bans, licenses, sources ok pada kondisi akhir","at":"2026-12-22T23:23:35Z"}},"review":{"tree":"449cd656d87a09198a13e2fa08766c4d9aa46f11","verdict":"pass","note":"Reviewer terpisah, review awal dan re-review 1/2: AC1 dan AC2 lulus, 152 test hijau, tanpa blocker; tree akhir dikonfirmasi","files":["Cargo.lock","crates/kilat-app/Cargo.toml","crates/kilat-app/src/main.rs","crates/kilat-app/src/ui_shots.rs"],"at":"2026-12-22T23:24:11Z"}}
  </pre></details>

  - Durasi: dev 14m, review 9m42s; total 24m (terukur 1426s) — aktif ~1447s, jeda 0s, tidak diketahui 0s
- [x] **T21. Warna Arah baru di tema** (S)
  - AC1: tema `kilat-dark` memuat semua warna di acuan; kolom kiri, tulisan redup, dan nomor baris di aplikasi memakainya
  - AC2: tema TOML tanpa warna baru dan tema VS Code (fixture One Dark Pro, GitHub Dark) tetap terbaca; warna baru jatuh ke `foreground`, `line_highlight`, `selection`, `muted`, atau `border` tema itu (test)
  - AC3: test kontras Kilat Dark: tulisan antarmuka ≥ 4,5:1; garis kolom isian dan tanda bahasa ≥ 3:1
  - Verifikasi: dasar
  - Depends on: -
  <details><summary>2 verifikasi lulus · review lulus · 6 file</summary><pre>
  - Bukti: {"head":"32bb343d8be59c22b8397e4bd3dcff69ba98e545","checks":{"script/verify.sh":{"outcome":"pass","result":"Kompilasi segar di kondisi akhir: fmt, clippy, 156 test, dan build release lulus dalam satu putaran","at":"2026-12-23T00:26:51Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"Diulang karena putaran sebelumnya memakai binary basi; tiga gambar ditulis baru ke folder kosong dan sama persis dengan gambar reviewer","at":"2026-12-23T00:26:51Z"}},"review":{"tree":"3fae55559d1590f9916bc18491f81b5c0a952bc5","verdict":"pass","note":"Reviewer terpisah: AC1-AC3 lulus, tanpa blocker, 156 test hijau di worktree bersih. Diminta mencatat nomor baris tema VS Code dan alasan dua file tambahan","files":["crates/kilat-app/src/theme.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-editor/src/backend.rs","crates/kilat-theme/src/lib.rs","crates/kilat-theme/src/vscode.rs","crates/kilat-theme/themes/kilat-dark.toml"],"at":"2026-12-23T00:26:52Z"}}
  </pre></details>

  - Durasi: dev 13m, review 13m; total 25m (terukur 1529s) — aktif ~781s, jeda 0s, tidak diketahui 1141s
- [x] **T22. Tree dengan tanda bahasa dan garis indentasi** (M)
  - AC1: 18 bahasa dan "lainnya" punya tanda 1–2 karakter dengan warna dari scope tema (test untuk semua bahasa terdaftar)
  - AC2: baris 28 px dengan teks 14 px, ikon folder buka/tutup tanpa chevron, garis indentasi per tingkat, file aktif `row_active`; entri di-ignore tetap 50% dan symlink keluar root tetap bisa dibedakan
  - AC3: judul bagian "File" punya tombol File baru dan Folder baru yang menjalankan aksi yang sama dengan menu konteks; menu konteks tidak berubah
  - AC4: tema VS Code tanpa `editor.selectionBackground` memakai warna seleksi bawaan VS Code (gelap #264F78, terang #ADD6FF), jadi tulisan di baris aktif tetap terbaca (test)
  - Verifikasi: dasar
  - Depends on: T21
  <details><summary>2 verifikasi lulus · review lulus · 9 file</summary><pre>
  - Bukti: {"head":"61876b93d8be33e72bfeab954491fa1317c8452a","checks":{"script/verify.sh":{"outcome":"pass","result":"Tree akhir, mesin tenang: fmt, clippy, 166 test, dan build release lulus dalam satu putaran","at":"2026-12-23T03:11:21Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"Empat gambar digambar ulang pada tree akhir; warna, redup 50%, dan sorotan sampai tepi kiri diperiksa dari piksel","at":"2026-12-23T03:11:22Z"}},"review":{"tree":"e4a0d804701a094899e8d27fc4a694a158d7a501","verdict":"pass","note":"Review awal: 0 blocker, 2 Seharusnya (strip 8 px, test AC4) sudah diperbaiki. Re-review 1/2 dan konfirmasi tree akhir: AC1-AC4 lulus, tanpa temuan","files":["crates/kilat-app/src/assets.rs","crates/kilat-app/src/file_tree.rs","crates/kilat-app/src/language_mark.rs","crates/kilat-app/src/main.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/theme.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-theme/src/lib.rs","crates/kilat-theme/src/vscode.rs"],"at":"2026-12-23T03:11:51Z"}}
  </pre></details>

  - Durasi: dev 20m, review 7m56s, perbaikan 17m, re-review 30m; total 1j14m (terukur 4497s) — aktif ~1101s, jeda 0s, tidak diketahui 3540s
- [x] **T23. Baris atas 44 px menggantikan title bar dan status bar** (M)
  - AC1: kiri berisi tombol window, nama folder, dan tombol sidebar; kanan berisi tanda menyala, nama file, titik belum disimpan, folder, "Baris x, kolom y" yang mengikuti kursor, bahasa, dan "hanya baca" untuk file read-only
  - AC2: menggeser area kosong memindahkan window dan klik ganda mengikuti setelan macOS; klik tombol tidak memicu keduanya; klik posisi kursor membuka Ke Baris
  - AC3: saat sidebar disembunyikan, tombol window dan tombol sidebar pindah ke kanan tanpa tumpang tindih; layar penuh tidak menyisakan ruang kosong untuk tombol window
  - AC4: di lebar 640 px, posisi kursor dan bahasa hilang lebih dulu sebelum nama file terpotong
  - AC5: mengetik di file 10.000 baris: frame terlama window penuh < 16 ms (lewat alat T20, atau `script/scroll-bench.sh` kalau T20 tidak jalan)
  - AC6: lebar awal sidebar 272 px, tetap bisa digeser, dan tidak berubah saat window diubah ukurannya selama kode masih mendapat 360 px
  - AC7: Ke Baris langsung menerima ketikan; sesudah Enter, ketikan berikutnya masuk ke editor di posisi itu
  - Verifikasi: dasar + perf
  - Depends on: T21
  <details><summary>3 verifikasi lulus · review lulus · 11 file</summary><pre>
  - Bukti: {"head":"d782a532c6db883b9bad28f2e9e8945bd298a3ad","checks":{"script/verify.sh":{"outcome":"pass","result":"Kode akhir: fmt, clippy, 178 test, dan build release lulus dalam satu putaran; diulang Reviewer dengan hasil sama","at":"2026-12-23T07:04:01Z"},"script/perf-tests.sh":{"outcome":"pass","result":"Kode akhir, ketik di window penuh 1920x1080: 200 frame, p50 2,7 ms, p99 8,8 ms, maks 9,0 ms (batas 16 ms). Satu putaran sebelumnya berhenti di batas buka + highlight 100 ms karena mesin sibuk","at":"2026-12-23T07:04:01Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"Lima gambar uji tergambar; identik dengan yang direview di putaran awal","at":"2026-12-23T07:04:02Z"}},"review":{"tree":"be36cb23857508250eb33b286ea8eed2579f7774","verdict":"pass","note":"Reviewer terpisah, re-review 1/2: blocker klik ganda tertutup, AC1-AC7 terpenuhi, 178 test dan perf lulus, tanpa blocker baru","files":["crates/kilat-app/src/editor_pane.rs","crates/kilat-app/src/frame_time.rs","crates/kilat-app/src/main.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/theme.rs","crates/kilat-app/src/top_bar.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-theme/src/lib.rs","crates/kilat-theme/src/vscode.rs","docs/BASELINE_SCROLL.md","script/perf-tests.sh"],"at":"2026-12-23T07:04:02Z"}}
  </pre></details>

  - Durasi: dev 38m, review 11m, perbaikan 30m, re-review 9m56s; total 1j28m (terukur 5330s) — aktif ~2014s, jeda 0s, tidak diketahui 9160s
- [x] **T24. Daftar Terbuka di sidebar menggantikan tab bar** (M)
  - AC1: satu baris per file: tanda, nama (miring = preview), titik belum disimpan, tombol tutup saat disorot; nama kembar diberi nama foldernya; baris aktif menyala dan sewarna halaman
  - AC2: klik mengaktifkan, klik ganda menjadikan permanen, menutup file yang belum disimpan tetap bertanya; test Cmd+W, Cmd+Shift+T, dan Cmd+Option+→/← yang ada tetap lulus
  - AC3: tinggi maksimal 40% sidebar, selebihnya digulir, dan baris aktif selalu terlihat
  - AC4: saat daftar bertambah atau berkurang, baris tree tetap di tempatnya di layar selama tree bisa digulir; klik ganda selalu membuka file yang pertama diklik (test dua klik di titik yang sama)
  - Verifikasi: dasar
  - Depends on: T22, T23
  <details><summary>3 verifikasi lulus · review lulus · 7 file</summary><pre>
  - Bukti: {"head":"f2138bca837fae40d86f58f7dac132a6debb47ef","checks":{"script/verify.sh":{"outcome":"pass","result":"Kondisi akhir: fmt, clippy, 188 test, dan build release lulus. Putaran pertama gagal hanya di dua test waktu kilat-syntax (155 dan 160 ms, batas 100 ms) saat mesin sibuk","at":"2026-12-23T08:29:42Z"},"typing_frame_time":{"outcome":"pass","result":"p50 3,8 ms, p99 10,1 ms, maks 12,1 ms (batas 16 ms); putaran pertama 30,2 ms saat mesin sibuk. Dibanding sebelum T24: instruksi CPU +0,7%, frame terlama 8,56 dan 8,57 ms","at":"2026-12-23T08:29:42Z"},"ui_shots":{"outcome":"pass","result":"Enam gambar uji terbentuk dan pemeriksaan pikselnya lulus, termasuk terbuka.png yang baru","at":"2026-12-23T08:29:42Z"}},"review":{"tree":"a6c65a839e0e6918b9d2c2a90fc47872ba5159e7","verdict":"pass","note":"Review independen: 2 blocker di putaran awal, tertutup di re-review 1/2 dengan test; uji acak 1.593 pemeriksaan posisi tanpa pelanggaran; tree akhir dikonfirmasi","files":["crates/kilat-app/src/editor_pane.rs","crates/kilat-app/src/editor_pane/open_files.rs","crates/kilat-app/src/file_tree.rs","crates/kilat-app/src/frame_time.rs","crates/kilat-app/src/project_search.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/ui_shots.rs"],"at":"2026-12-23T08:29:43Z"}}
  </pre></details>

  - Durasi: dev 40m, review 15m, perbaikan 8m24s, re-review 16m; total 1j19m (terukur 4774s) — aktif ~1621s, jeda 0s, tidak diketahui 3423s
- [x] **T25. Cari di project sebagai halaman** (M)
  - AC1: baris "Cari file" dan "Cari di project" di atas daftar Terbuka sama dengan Cmd+P dan Cmd+Shift+F; pilihan EXPLORER/CARI hilang
  - AC2: kolom isian, pilihan huruf besar dan regex, serta jumlah ("21 hasil di 7 file") ada di baris atas; hasil mengisi halaman dan sidebar tidak berubah; Esc kembali ke file semula beserta kursor dan fokusnya
  - AC3: hasil dikelompokkan per file (tanda, nama, folder, jumlah), nomornya sejajar dengan nomor baris kode, dan baris panjang dipotong di sekitar kecocokan
  - AC4: panah memindahkan pilihan; Enter dan klik membuka file di baris dan kolom tepat (test T13 disesuaikan dan lulus)
  - AC5: kalau elemen yang memegang fokus hilang dari layar (sidebar disembunyikan, file diganti atau ditutup, tombol find bar di balik halaman pencarian), fokus pindah ke halaman yang tampil; pintasan dan ketikan tetap bekerja
  - Verifikasi: dasar
  - Depends on: T22, T23
  <details><summary>3 verifikasi lulus · review lulus · 10 file</summary><pre>
  - Bukti: {"head":"0783829734cf702d90a534e4d533df3e74a21329","checks":{"script/verify.sh":{"outcome":"pass","result":"VERIFY OK: fmt, clippy, 205 test lulus, 0 gagal, 3 diabaikan; release 28,2 MiB","at":"2026-12-23T12:06:16Z"},"cargo test --release -p kilat-app typing_frame_time -- --ignored":{"outcome":"pass","result":"200 frame: p50 2,7 ms, p99 9,0 ms, max 15,0 ms (batas 16 ms)","at":"2026-12-23T12:06:16Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"Gambar uji dibuat; cari-1280x800.png diperiksa, sesuai mockup","at":"2026-12-23T12:06:16Z"}},"review":{"tree":"f14b178df6b72abee3d71cb3188645f2dc7ac522","verdict":"pass","note":"Re-review 3 (disetujui user), reviewer terpisah: AC1-AC5 lulus, tanpa blocker, verify.sh lulus, 4.904 langkah acak tanpa fokus hilang. Dua catatan masuk Kandidat","files":["crates/kilat-app/src/assets.rs","crates/kilat-app/src/editor_pane.rs","crates/kilat-app/src/editor_pane/open_files.rs","crates/kilat-app/src/frame_time.rs","crates/kilat-app/src/main.rs","crates/kilat-app/src/project_search.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/top_bar.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-search/src/project.rs"],"at":"2026-12-23T12:06:17Z"}}
  </pre></details>

  - Durasi: dev 1j15m, review 19m, perbaikan 27m, re-review 52m; total 2j53m (terukur 10380s) — aktif ~1862s, jeda 1672s, tidak diketahui 8617s
- [x] **T26. Warna sintaks di hasil pencarian** (M)
  - AC1: warna tiap baris hasil sama dengan di editor, karena dihitung dari seluruh isi file di background, hanya untuk file yang terlihat di layar
  - AC2: teks hasil tampil dulu tanpa warna; menggulir 10.000 hasil: frame terlama < 16 ms
  - AC3: file di atas `max_highlight_bytes`, file tanpa bahasa, dan baris yang isinya berubah sejak pencarian tampil tanpa warna
  - Verifikasi: dasar + perf
  - Depends on: T25
  <details><summary>3 verifikasi lulus · review lulus · 10 file</summary><pre>
  - Bukti: {"head":"dafb259a7a22c0249d214838562e06b0ec2b6509","checks":{"script/verify.sh":{"outcome":"pass","result":"213 lulus, 0 gagal, 4 diabaikan; fmt, clippy, dan build release lulus","at":"2026-12-23T23:57:36Z"},"script/perf-tests.sh":{"outcome":"pass","result":"Mesin tenang, kode yang sama: gulir hasil maks 10,25 ms (06:04) dan 10,31 ms (Reviewer), ketik 8,34 ms, highlight 74 ms. Dua ulangan sesudahnya gagal di batas waktu kilat-syntax dan kilat-editor karena sesi lain memakai CPU penuh","at":"2026-12-23T23:57:36Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"1 lulus; gambar cari-640x400 dan cari-1280x800 dilihat","at":"2026-12-23T23:57:37Z"}},"review":{"tree":"97a9ca0e40f2d9d9ca0daadfa5c7d286bdc960fa","verdict":"pass","note":"Re-review 2/2: 0 blocker, AC1-AC3 lulus. Sisa hanya saran kecil: teks dengan emoji tertentu bisa melebihi kolom sampai 9 px tanpa tanda potong, batas GPUI","files":["crates/kilat-app/src/frame_time.rs","crates/kilat-app/src/main.rs","crates/kilat-app/src/project_search.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/search_colors.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-editor/src/backend.rs","crates/kilat-search/src/project.rs","docs/BASELINE_SCROLL.md","script/perf-tests.sh"],"at":"2026-12-23T23:57:37Z"}}
  </pre></details>

  - Durasi: dev 1j47m, review 24m, perbaikan 17m, re-review 29m; total 2j57m (terukur 10620s) — aktif ~19s, jeda 0s, tidak diketahui 39028s
- [x] **T27. Cari dan ganti di baris atas** (S)
  - AC1: Cmd+F dan Cmd+Option+F mengganti isi baris atas tanpa menggeser kode di lebar 1280 px; di 640 px kolom ganti turun ke baris kedua
  - AC2: hasil aktif berlatar aksen, hasil lain `match`; "1 dari 21", "Tidak ada hasil", dan pesan regex salah terlihat
  - AC3: test T10 (Enter, Shift+Enter, regex, huruf besar, ganti satu dan semua, Esc) tetap lulus
  - Verifikasi: dasar
  - Depends on: T23
  <details><summary>2 verifikasi lulus · review lulus · 10 file</summary><pre>
  - Bukti: {"head":"07fbcbd2cb667d052af6d64f1ba8cbc3436fbdc0","checks":{"script/verify.sh":{"outcome":"pass","result":"VERIFY OK: fmt, clippy, test workspace (app 106, editor 22), build release","at":"2026-12-24T02:29:19Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"lulus pada kode yang sama; gambar 1280 dan 640 px cocok dengan mockup","at":"2026-12-24T02:29:19Z"}},"review":{"tree":"540181bca3fe56de2b03431d60e925e7736af5d2","verdict":"pass","note":"Review awal 1 blocker, lalu 2 re-review, akhirnya tanpa temuan (tree 8bb3dfe8; sesudahnya hanya CLAUDE.md di-commit). Reviewer tidak menjalankan test karena batas beban laptop","files":["crates/kilat-app/src/assets.rs","crates/kilat-app/src/editor_pane.rs","crates/kilat-app/src/find_bar.rs","crates/kilat-app/src/project_search.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/top_bar.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-editor/src/backend.rs","crates/kilat-editor/src/highlighter.rs","crates/kilat-editor/src/lib.rs"],"at":"2026-12-24T02:29:19Z"}}
  </pre></details>

  - Durasi: dev 46m, review 3m, perbaikan 6m, re-review 3m; total 58m (terukur 3480s) — aktif ~745s, jeda 0s, tidak diketahui 6516s
- [x] **T28. Palet Cari file** (M)
  - AC1: tiap baris berisi tanda, nama, dan folder dengan huruf yang cocok ditebalkan; baris terpilih `raised` dengan tanda menyala; latar diredupkan dan klik di luar menutup; tidak terpotong di 640×400
  - AC2: kolom kosong menampilkan sampai 8 file "Terakhir dibuka" di window itu tanpa file aktif; kalau belum ada, daftar file seperti sekarang
  - AC3: `:16` atau `:16:5` menuju baris itu; Cmd+G dan klik posisi kursor membuka palet dengan `:` terisi, menggantikan dialog Ke Baris
  - AC4: test `usrctrl` (T12) dan batas waktu index 50.000 file tetap lulus
  - Verifikasi: dasar
  - Depends on: T22, T23
  <details><summary>3 verifikasi lulus · review lulus · 5 file</summary><pre>
  - Bukti: {"head":"4d21810ea6bcdb9f7dc9924e4b528242efd5260c","checks":{"script/verify.sh":{"outcome":"pass","result":"fmt, clippy, test workspace (app 116 lulus, index 50.000 dan usrctrl lulus), build release 29.711.280 byte","at":"2026-12-24T02:53:38Z"},"ui_shots":{"outcome":"pass","result":"4 gambar palet di 1280x800 dan 640x400 cocok dengan mockup","at":"2026-12-24T02:53:38Z"},"uji rusak":{"outcome":"pass","result":"11 kerusakan disengaja tertangkap; berurutan, batas 60 detik dan 2 GB","at":"2026-12-24T02:53:38Z"}},"review":{"tree":"6f6518f0a5b3705d433b772fa5262589275fe4d1","verdict":"pass","note":"Review awal 0 blocker 4 temuan, re-review 1 satu temuan, re-review 2 tanpa temuan; reviewer hanya membaca","files":["crates/kilat-app/src/editor_pane/open_files.rs","crates/kilat-app/src/quick_open.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-workspace/src/index.rs"],"at":"2026-12-24T02:53:38Z"}}
  </pre></details>

  - Durasi: dev 11m, review 2m, perbaikan 6m, re-review 3m; total 22m (terukur 1320s) — aktif ~1454s, jeda 0s, tidak diketahui 0s
- [x] **T29. Pemberitahuan di bawah kode** (S)
  - AC1: pesan gagal buka, berubah atau dihapus di disk, draft dipulihkan, dan file besar tampil di bawah kode, tidak menutupinya, dan paling tinggi separuh halaman
  - AC2: "Muat ulang dari disk" dan "Pertahankan perubahan" bekerja seperti tombol sekarang (test T11 lulus); pemberitahuan draft punya tombol "Simpan"
  - Verifikasi: dasar
  - Depends on: T21
  <details><summary>3 verifikasi lulus · review lulus · 6 file</summary><pre>
  - Bukti: {"head":"ecb0becd756282ec625e476e37697f1819206a90","checks":{"script/verify.sh":{"outcome":"pass","result":"fmt, clippy, 243 test workspace, dan build release lulus di tree f5c70f71","at":"2026-12-24T03:45:26Z"},"cargo test -p kilat-app ui_shots -- --ignored":{"outcome":"pass","result":"gambar pemberitahuan 1280x800 dan 640x400 dibuat dan diperiksa","at":"2026-12-24T03:45:26Z"},"uji rusak":{"outcome":"pass","result":"12 kerusakan sengaja, semua tertangkap test","at":"2026-12-24T03:45:27Z"}},"review":{"tree":"f5c70f71710b89f94657549fd057ca2747acd750","verdict":"pass","note":"review awal dan 2 re-review independen: 0 blocker, tanpa temuan tersisa","files":["crates/kilat-app/src/assets.rs","crates/kilat-app/src/editor_pane.rs","crates/kilat-app/src/editor_pane/notices.rs","crates/kilat-app/src/editor_pane/open_files.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/ui_shots.rs"],"at":"2026-12-24T03:45:27Z"}}
  </pre></details>

  - Durasi: dev 9m, review 7m, perbaikan 10m, re-review 7m; total 33m (terukur 1980s) — aktif ~1101s, jeda 0s, tidak diketahui 1395s
- [x] **T30. Halaman kosong** (S)
  - AC1: tanpa folder: petir Kilat menyala, "Buka folder untuk mulai", contoh `open -a Kilat <folder>`, dan tombol "Buka folder atau file…" yang sama dengan Cmd+O; sidebar tidak tampil
  - AC2: ada folder tanpa file terbuka: "Belum ada file yang terbuka", petunjuk Cmd+P, dan "Buka lagi file yang ditutup" hanya kalau ada yang bisa dibuka lagi
  - Verifikasi: dasar
  - Depends on: T23
  <details><summary>3 verifikasi lulus · review lulus · 6 file</summary><pre>
  - Bukti: {"head":"41e91ad9c39fc7b109c01e8c9d1800fb63538619","checks":{"script/verify.sh":{"outcome":"pass","result":"VERIFY OK: fmt, clippy, 249 test, build release. Putaran sebelumnya gagal hanya di dua test waktu kilat-syntax saat mesin sibuk; sendirian lulus (91 dan 97 ms, batas 100 ms)","at":"2026-12-24T05:10:50Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"4 gambar halaman awal di 1280x800 dan 640x400 cocok dengan mockup","at":"2026-12-24T05:10:50Z"},"uji rusak":{"outcome":"pass","result":"14 kerusakan sengaja pada versi awal dan perbaikan pertama tertangkap test; perbaikan kedua dibuktikan lewat dua test yang gagal di kode lama","at":"2026-12-24T05:10:50Z"}},"review":{"tree":"5062757447ba333f84d2de0f47d5f01ea07767df","verdict":"pass","note":"Reviewer terpisah. Review awal 6 saran; re-review 1 menemukan 2 blocker (tarikan pertama sidebar melompat, tombol buka lagi tertinggal), keduanya diperbaiki; re-review 2 lulus tanpa blocker","files":["crates/kilat-app/src/assets.rs","crates/kilat-app/src/editor_pane.rs","crates/kilat-app/src/editor_pane/empty_page.rs","crates/kilat-app/src/find_bar.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/ui_shots.rs"],"at":"2026-12-24T05:10:51Z"}}
  </pre></details>

  - Durasi: dev 17m, review 10m, perbaikan 14m, re-review 11m; total 52m (terukur 3120s) — aktif ~1762s, jeda 0s, tidak diketahui 3101s
- [x] **T31. Penutup: ukuran kode bawaan, pengukuran ulang, dokumentasi** (S)
  - AC1: config baru memakai `font_size = 14.0`; `settings.toml` yang sudah ada tidak diubah
  - AC2: startup < 300 ms, RSS < 150 MB, frame < 16 ms, dan `Kilat.app` < 30 MB, dicatat di `docs/BASELINE.md`
  - AC3: tata letak di PRD serta README (title bar, tab) sesuai tampilan baru; kode tampilan lama yang tidak terpakai sudah hilang
  - Verifikasi: dasar + perf
  - Depends on: T24, T26, T27, T28, T29, T30
  <details><summary>4 verifikasi lulus · review lulus · 14 file</summary><pre>
  - Bukti: {"head":"41e91ad9c39fc7b109c01e8c9d1800fb63538619","checks":{"script/verify.sh":{"outcome":"pass","result":"VERIFY OK: fmt, clippy, 250 test, build release pada tree 21379f5. Sesudahnya hanya README, BASELINE, dan BASELINE_SCROLL yang berubah","at":"2026-12-24T10:23:18Z"},"cargo test -p kilat-app -- --ignored ui_shots":{"outcome":"pass","result":"20 dari 23 gambar sama persis dengan sebelum dua warna dihapus; 3 gambar cari-* hanya beda urutan file hasil","at":"2026-12-24T10:23:18Z"},"script/perf-tests.sh":{"outcome":"pass","result":"12:39 lulus: highlight 91 ms, frame terlama 15,2 ms (batas 16). Putaran 12:38 gagal (20,4 ms) saat CPU melambat; keduanya dicatat di BASELINE_SCROLL.md","at":"2026-12-24T10:23:18Z"},"script/measure.sh":{"outcome":"pass","result":"5 putaran ditetapkan di awal, layar terkunci seperti Oktober: median 187 ms, RSS 129 MB, app 28,3 MB. Layar aktif: 1 dari 4 putaran di bawah 300 ms","at":"2026-12-24T10:23:18Z"}},"review":{"tree":"03a719e9499673f2ec5d2bcd0bcb98ff28ffec41","verdict":"pass","note":"Re-review 1: blocker bukti startup (skrip berhenti di putaran lulus), dijawab dengan 5 putaran yang ditetapkan di awal. Re-review 2 oleh reviewer baru pada tree f2a55ab: lanjut, AC2 terpenuhi dengan catatan; sesudahnya hanya kalimat README dan BASELINE sesuai permintaannya","files":["README.md","crates/kilat-app/src/assets.rs","crates/kilat-app/src/editor_pane.rs","crates/kilat-app/src/editor_pane/empty_page.rs","crates/kilat-app/src/find_bar.rs","crates/kilat-app/src/root.rs","crates/kilat-app/src/theme.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-config/src/settings.rs","crates/kilat-editor/src/file.rs","docs/BASELINE.md","docs/BASELINE_SCROLL.md","docs/PRD.md","docs/TECHNICAL_DESIGN.md"],"at":"2026-12-24T10:23:19Z"}}
  </pre></details>

  - Durasi: dev 28m, review 11m, perbaikan 37m, re-review 8m; total 1j24m (terukur 5040s) — aktif ~654s, jeda 0s, tidak diketahui 18085s
- [x] **T32. Warna kurung di editor** (S)
  - AC1: di contoh semua bahasa dan di setiap posisi gulir, setiap kurung berpasangan tergambar dengan warna kedalamannya, dan kurung tanpa pasangan dengan merah
  - AC2: di luar kurung itu warna token tidak berubah; di dalam hasil pencarian tetap hanya gaya hasil yang berlaku; pasangan di kursor tetap berlatar
  - AC3: saat teks diubah, kurung yang sudah berwarna tetap benar sebelum letaknya dihitung ulang
  - AC4: batas kecepatan di `script/perf-tests.sh` tetap lolos
  - Verifikasi: dasar + perf
  - Depends on: T27
  <details><summary>2 verifikasi lulus · review lulus · 4 file</summary><pre>
  - Bukti: {"head":"e327f9d595b964eb254ce0eb29c04b9f87ab4889","checks":{"script/verify.sh":{"outcome":"pass","result":"VERIFY OK, 252 lulus. Tiga putaran sebelumnya gagal hanya di tes batas 100 ms kilat-syntax saat CPU penuh","at":"2026-12-24T12:16:49Z"},"script/perf-tests.sh":{"outcome":"pass","result":"Maks: gulir 0,94 ms; ketik 4,30 ms; window penuh 8,89 ms; gulir hasil 10,04 ms; highlight 82,5 ms","at":"2026-12-24T12:16:49Z"}},"review":{"tree":"1edcfe8cbdf6b093a59e9c78265f6660ad3e811c","verdict":"pass","note":"Re-review 1/2 lanjut, tree akhir dikonfirmasi tanpa temuan; kurung Blade tercatat di Kandidat","files":["crates/kilat-app/src/search_colors.rs","crates/kilat-app/src/ui_shots.rs","crates/kilat-editor/src/backend.rs","crates/kilat-editor/src/highlighter.rs"],"at":"2026-12-24T12:16:49Z"}}
  </pre></details>

  - Durasi: dev 37m, review 15m, perbaikan 16m, re-review 7m; total 1j15m (terukur 4500s) — aktif ~333s, jeda 0s, tidak diketahui 4955s
- [ ] **U-1. Upgrade `gpui-kit` + `gpui-pre` ke versi terbaru (ulangi tiap 4–6 minggu sebagai U-2, U-3, ...)**
  - Terjadwal (bukan bagian v1): per 2026-10-27 Kilat sudah memakai versi terbaru (`gpui-kit` 0.8.1 / `gpui-pre` 0.3.10). Jalankan `script/verify.sh` + `script/perf-tests.sh` + gambar uji `ui_shots` setelah upgrade (warna nomor baris dari T21 bergantung pada urutan render library dan hanya dijaga `ui_shots`)
  - AC: semua test hijau; benchmark tidak regresi > 20%; breaking change dicatat di log keputusan
  - Depends on: T5

## Test flaky yang diketahui

Gagal tanpa perubahan kode terkait, lalu lulus saat dijalankan ulang sendirian. Kalau gagal lagi, ulangi sekali lalu laporkan.

- 2026-12-23 `highlight_10k_lines_under_100ms` dan `brackets_10k_lines_under_100ms`: melewati batas 100 ms saat mesin sibuk (100–138 ms; highlight sendirian 76–87 ms). Jangan menjalankan perintah lain bersamaan dengan `script/verify.sh`. Area: `kilat-syntax`.
- 2026-12-23 `external_change_is_reported_quickly`: 2,75 detik dari batas 200 ms saat review T21; sendirian lulus dengan 65 ms. Area: `kilat-workspace`.
- 2026-12-23 `typing_frame_time` dan `search_frame_time`: 16,5 dan 24 ms dari batas 16 ms sesudah kompilasi panjang, karena MacBook Air ini tanpa kipas dan CPU turun dari 3,1 ke 2 GHz; setelah 90 detik tanpa beban 8,3 dan 10,5 ms. Area: `kilat-app`.
- 2026-12-24 `scroll_frame`: "buka + highlight" 100,1 ms dari batas 100 ms dan ketik 22,8 ms dari batas 16 ms saat sesi lain memakai CPU penuh (Playwright, compile Swift); di mesin tenang 84,6 dan 4,2 ms. Area: `kilat-editor`.

## Kandidat task

Usulan yang belum diputuskan: naik jadi task, digabung, atau ditolak.

- 2026-12-23 (dari perencanaan T20, T20, dan T31, Reviewer): Perawatan: dependency `tracing` di `kilat-syntax` dan `EditorBackend::set_language` tidak dipakai; bench scroll masih 13 px; dokumen lama tidak cocok dengan kode (gpui-kit 0.7 di TECHNICAL_DESIGN, "10 warna" dan index sekali bangun di PRD); Log keputusan T1–T19 perlu dipadatkan (dokumen ini lewat 300 baris)
- 2026-12-24 (dari perencanaan T20 dan T31, Reviewer): Pengaturan, bug lama: `font_size` yang diubah saat Kilat terbuka tidak diikuti Cmd+0 dan Cmd+= sampai Kilat dibuka ulang, dan `editor.line_height` dibaca tetapi tidak berpengaruh. Usul: perbarui `base_font_size` di `reload_settings`
- 2026-12-23 (dari T20, Reviewer): Reviewer T20: urutan tab saat membuka beberapa file sekaligus (argumen CLI, Finder, Cmd+O) mengikuti urutan selesai dimuat, bukan urutan yang diminta. Relevan untuk daftar Terbuka di T24
- 2026-12-23 (dari T20 dan T21, Reviewer): Batas waktu di `kilat-syntax/tests/perf.rs` dan `external_change_is_reported_quickly` gagal saat mesin sibuk. Usul: periksa hanya di build release lewat `script/perf-tests.sh`, seperti `scroll_frame.rs`
- 2026-12-23 (dari T22, Reviewer): Importer tema VS Code: `guide` jatuh ke `border` (One Dark Pro 1,13:1), dan tema terang tanpa `editor.foreground` mendapat #D4D4D4. Usul: `tree.indentGuidesStroke`, bawaan menurut `type`, `tokenColors` tanpa scope
- 2026-12-23 (dari T23, T25, dan T30, Reviewer): Ketikan hilang atau salah tempat, bug lama. Huruf yang diketik sebelum file pilihan palet tampil masuk ke file lama (0–81 ms di log app). Fokus tertinggal di window: setelah klik area kosong baris atas, di file yang dibuka setelah semua file ditutup dengan find bar tampil (sejak T30 juga lewat tombol "Buka lagi file yang ditutup"), dan sesudah berpindah file dari kode selama find bar tampil. Usul: kembalikan fokus ke editor
- 2026-12-23 (dari T23 dan T30, Reviewer): Klik berulang: penjaga klik ganda baris atas juga menahan klik sah di tombol yang sama dalam 0,5 detik (posisi, Esc, posisi lagi), sedangkan Cmd+O atau tombol buka folder yang ditekan dua kali pelan membuka dua dialog. Usul: tahan hanya tekanan yang mendarat di tempat lain; satu dialog buka pada satu waktu
- 2026-12-23 (dari T24 dan T30, Reviewer): Sidebar: saat disembunyikan, 5 px di tepi kiri masih bisa ditarik dan mengubah lebarnya; garis pembatas 1 px memutus baris aktif dari halaman kode, tidak ada di mockup (usul `with_handle_appearance`); folder pada nama kembar dibatasi separuh baris walaupun masih ada ruang, dan di sidebar 160 px hampir hilang (usul: batas separuh hanya kalau keduanya tidak muat)
- 2026-12-23 (dari T25 dan T26, Reviewer): Hasil pencarian dan warnanya tidak diperbarui saat file berubah, hilang di setiap ketikan, dan urutan filenya bisa berubah. Usul: cari ulang lewat watcher, tahan hasil lama, urutkan menurut path
- 2026-12-23 (dari T25, Reviewer): Cmd+W di halaman pencarian menutup file aktif di daftar Terbuka yang sedang tidak tampil, bukan halamannya, seperti sebelum T25. Putuskan bersama user
- 2026-12-23 (dari T25, Reviewer): Membuka hasil yang jauh di kanan (misalnya kolom 606) tidak menggulir editor ke samping: kursornya benar, tetapi di luar layar. Sudah ada sebelum T25
- 2026-12-24 (dari T26, Reviewer): Kinerja: `kilat_syntax::brackets` kuadratik di file yang gagal diurai (JS 2 MB: 21 detik) dan menahan warna hasil lain; usul `HashSet`. Baris penuh token lambat di editor (SQL 70 ms per layar), karena GPUI membuat font per warna
- 2026-12-24 (dari T27, Reviewer): Mengubah query lalu segera menekan Enter di kolom ganti bisa mengganti hasil query lama, karena pencarian barunya belum selesai. Perilaku lama, paling mungkin di file besar; belum diuji. Usul: tunggu pencarian selesai
- 2026-12-24 (dari T29, Reviewer): Pemberitahuan, perilaku lama: gagal memuat ulang dari disk hanya masuk log, status file besar tidak dihitung ulang saat dimuat ulang, dan pesan gagal buka tetap tampil di file lain. Usul: tampilkan gagalnya, hapus pesan di `activate`
- 2026-12-24 (dari T32): Prioritas tinggi, bug lama (T9): di Blade, `kilat_syntax::brackets` memasangkan satu `(` dengan setiap `)` sesudahnya di tingkat yang sama, misalnya dua `@include(...)` di dalam `@section('content')`. Satu kurung jadi punya 2–3 warna yang berebut, dan kedalaman kurung di antaranya ikut salah. 17 bahasa lain bersih; contoh Blade di `tests/fixtures` tidak memuat kasus ini. Usul: pasangkan dengan penutup terdekat

## Log keputusan

Diisi selama implementasi. Format: tanggal, task, keputusan, alasan.

- 2026-10-27 (planning): plan dibuat dari PRD dan Technical Design; status draft, belum disetujui.
- 2026-10-27 (T1): `gpui-kit` dipin `=0.8.1` (terbaru di crates.io, bukan 0.7 seperti di dokumen); ini mem-pin `gpui-pre =0.3.10`. Semua dependency workspace dipin exact di `[workspace.dependencies]`.
- 2026-10-27 (T1): "dock layout" = `h_resizable` sidebar kiri + area editor + `StatusBar`, bukan `DockArea`. Alasan: `DockArea` membawa drag/drop panel dan persistensi layout yang tidak dibutuhkan, dan perilaku tab preview/permanen (T6) lebih mudah dikontrol dengan `TabBar` sendiri.
- 2026-10-27 (T1): log ke satu file `~/Library/Logs/Kilat/kilat.log` (bukan rotasi harian); file > 10 MB dipindah ke `kilat.log.old` saat startup. Override folder lewat `KILAT_LOG_DIR`, config lewat `KILAT_CONFIG_DIR` (dipakai measure.sh dan test).
- 2026-10-27 (T1): `startup_ms` = `main()` sampai callback frame pertama (`on_next_frame`). `measure.sh` menjalankan 3 run, mencatat median + run pertama (cold) + `wall_ms` dari launch; RSS dari `ps` dan phys_footprint dari `footprint`. Run pertama setelah build selalu lebih lambat (cache dingin + verifikasi codesign).
- 2026-10-27 (T1): pengukuran dilakukan saat layar Mac terkunci dan ada sesi lain yang mengompilasi project lain (CPU dibagi); angka startup bisa lebih baik di kondisi normal. Verifikasi visual (screenshot) tidak bisa dilakukan selama layar terkunci.
- 2026-10-27 (T1): `cargo-deny` melarang crate klien HTTP/TLS (`reqwest`, `hyper`, `rustls`, `ureq`, ...). `gpui-pre-http-client` tetap ada di graph karena dependency wajib `gpui-pre`, tapi hanya berisi trait tanpa implementasi; Kilat tidak memakainya.
- 2026-10-27 (T1): wrapper `rtk` di mesin ini meringkas output cargo dan bisa melaporkan exit 0 walau build gagal; verifikasi lokal memakai `script/verify.sh` (cek exit code asli tiap langkah).
- 2026-10-27 (T1): `clippy::unwrap_used`/`expect_used` = deny di workspace (diizinkan di test lewat `clippy.toml`). `use gpui_kit::*` membawa macro `test` GPUI, jadi modul test di `kilat-app` memakai import eksplisit.
- 2026-10-27 (G1): baseline T1 RSS idle 86,3 MB (≤ 90 MB) → target 150 MB dipertahankan.
- 2026-10-27 (T2): format `keymap.toml` = tabel `[bindings]` `nama_aksi = "keystroke"` (string kosong menonaktifkan); template berisi semua default sebagai komentar. Aksi yang belum diimplementasi tidak dipasang sampai task-nya. Option+klik (tambah kursor) adalah gesture mouse, tidak ada di keymap.
- 2026-10-27 (T2): sub-tabel `settings.toml` memakai `deny_unknown_fields` (salah ketik nama field = file dianggap rusak, dilaporkan di log) supaya typo tidak diam-diam diabaikan; nilai di luar rentang di-clamp dengan peringatan.
- 2026-10-27 (T2): `schema_version` lebih baru dari yang didukung = file dianggap tidak valid (default dipakai, file tidak diubah); hook `migrate()` disiapkan untuk versi berikutnya.
- 2026-10-27 (T2): ketersediaan font dicek di background lewat `all_font_names()`; JetBrains Mono tidak terpasang di mesin ini sehingga fallback Menlo aktif. `tempfile` dipakai hanya sebagai dev-dependency.
- 2026-10-27 (T2): utilitas `kilat_config::fsutil::atomic_write` (temp di folder yang sama + `sync_all` + `rename`, permission lama dipertahankan) dipakai bersama untuk config dan nanti save file (T7).
- 2026-10-27 (T3): `.gitignore` diterapkan walau folder bukan repo git (beda dengan default crate `ignore`), ditambah `.git/info/exclude` dan excludes global git user. `.git` dan `.DS_Store` tidak pernah ditampilkan di tree.
- 2026-10-27 (T3): file tree dirender sendiri (list datar + `uniform_list`), bukan `tree::Tree` gpui-component, karena `TreeState` butuh seluruh item di depan (bertentangan dengan lazy load) dan butuh kontrol opacity/preview.
- 2026-10-27 (T3): `#[gpui::test]` diaktifkan lewat dev-dependency `gpui-pre` dengan fitur `test-support`, bukan `gpui-kit/test-support`: fitur kit memaksa resolver memilih `gpui-fast 0.1.12` yang mem-pin `taffy =0.15.0` dan bentrok dengan lock `gpui-pre`.
- 2026-10-27 (T3): nama file baru/rename divalidasi `kilat_workspace::path::validate_file_name` (satu komponen, tanpa `/`/NUL, bukan `.`/`..`); aksi new/rename/delete di tree dijadwalkan bersama T6/T7 (PRD: aksi minimal file tree).
- 2026-10-27 (T4): `tree-sitter` dipin `=0.26.13` (sama dengan yang dipakai gpui-component 0.8.1) supaya `tree_sitter::Language` dari kilat-syntax bisa didaftarkan ke `LanguageRegistry` editor. Grammar: rust 0.24.2, typescript 0.23.2, php 0.25.1, html 0.23.2, json 0.24.8.
- 2026-10-27 (T4): query TypeScript/TSX = `highlights.scm` resmi TS + JS 0.23.1 (versi JS yang cocok dengan grammar TS 0.23.2; TSX ditambah `highlights-jsx.scm`). Pola TS ditaruh lebih dulu karena aturan prioritas "match pertama menang untuk range identik".
- 2026-10-27 (T4): engine highlight kilat-syntax meniru aturan prioritas highlighter gpui-component (range identik: match pertama menang; overlap: capture belakangan menimpa; injection menimpa induk) supaya golden span = warna di editor. Query resmi tree-sitter-rust punya typo regex konstanta (`$'`), jadi `MAX_ITEMS` berwarna type, bukan constant; dibiarkan apa adanya (query resmi tidak diubah).
- 2026-10-27 (T4): `@attribute` (atribut HTML, `#[derive]` Rust) dipetakan ke scope constant (oranye di palet One Dark); `@variable.builtin` (this/self) ke keyword; `@label` tanpa warna.
- 2026-10-27 (T4): `brackets.scm` ditulis sendiri per bahasa (format Zed `("(" @open ")" @close)`); grammar resmi tidak menyediakannya. HTML tidak punya pasangan kurung token. Profil dev memakai `opt-level = 3` untuk tree-sitter, grammar, dan kilat-syntax supaya test performa bermakna.
- 2026-10-27 (T5): trait `EditorBackend` berisi operasi yang dipakai app (set_text, text, bahasa, read-only, kursor, scroll, soft wrap, fokus, elemen, langganan perubahan); `CodeEditorBackend` membungkus `Entity<EditorState>`. Flag read-only disimpan di backend karena `EditorState` tidak punya getter publik.
- 2026-10-27 (T5): virtual scrolling, parse inkremental (sinkron ≤ 2 ms lalu background, debounce 150 ms), dan rope disediakan `EditorState` gpui-component; Kilat tidak menduplikasinya (ADR-2).
- 2026-10-27 (T5): `load_file`: batas keras 64 MB (ditolak dengan pesan), > `max_highlight_bytes` dibuka read-only sebagai plain text dengan banner, non-UTF-8 ditolak dengan banner error. Bahasa dideteksi dari path lalu shebang baris pertama.
- 2026-10-27 (T5): AC frame scroll diukur headless (`script/perf-tests.sh`: `TestAppContext::build_with_text_system` + text system CoreText asli, `harness = false` karena platform macOS wajib di main thread) karena layar terkunci menghentikan frame di app sungguhan. `script/scroll-bench.sh` (env `KILAT_SCROLL_BENCH`, `ZED_MEASUREMENTS=1`) disiapkan untuk pengukuran in-app (T5b).
- 2026-10-27 (T5): `kilat <folder> [file...]` membuka file dari argumen sebagai dokumen (dipakai measure.sh untuk metrik "3 tab"). Tab aktif disinkronkan ke seleksi file tree.
- 2026-10-27 (T6): tab bar digambar sendiri (bukan `TabBar` gpui-component) untuk label italic, indikator dirty, tombol tutup, dan deteksi klik ganda. Tab dibuka ulang (Cmd+Shift+T) selalu permanen; path yang sudah tidak ada dilewati. Konfirmasi menutup tab dirty ditangani di T7 (butuh save).
- 2026-10-27 (T7): `DraftStore` ada di kilat-config (sesuai pembagian crate di Technical Design). Format draft: header `kilat-draft 1` + path + isi; nama file hash FNV-1a 64-bit (stabil antar versi Rust, tidak butuh crate hash). Path berisi newline tidak di-draft (dicatat di log).
- 2026-10-27 (T7): quit tidak menanyakan "simpan?"; semua dokumen dirty di-flush sebagai draft (hot exit) dan dipulihkan saat file dibuka lagi. Konfirmasi hanya saat menutup tab dirty.
- 2026-10-27 (T7): Cmd+Z/Cmd+Shift+Z dipetakan ke aksi `Undo`/`Redo` gpui-component (keymap Kilat bisa meng-override); riwayat undo milik `EditorState` (maks 1000 transaksi). Test kill -9 disimulasikan di gpui test (window dibuang tanpa save/flush) karena app tidak bisa diketik dari luar saat layar terkunci.
- 2026-10-27 (T3b): crate `trash` 5.2.9 dipakai dengan `DeleteMethod::NsFileManager` (default crate menjalankan `osascript` ke Finder: subprocess + butuh izin Automation). Konsekuensi: "Put Back" Finder kadang tidak tersedia (bug macOS), file tetap bisa diseret keluar dari Trash. Test Trash sungguhan ditandai `#[ignore]` (saat dijalankan sekali di pengembangan, satu file kosong `kilat-trash-test.txt` masuk Trash user).
- 2026-10-27 (T3b): dokumen dilacak dengan ID internal (bukan path) untuk event perubahan/draft, supaya rename tidak memutus pelacakan dirty.
- 2026-10-27 (T8): grammar: javascript 0.25.0, css 0.25.0, yaml 0.7.2, toml-ng 0.7.0, md 0.5.4 (fitur `parser` dimatikan supaya tidak menarik tree-sitter 0.27 yang bentrok `links = "tree-sitter"`), go 0.25.0, python 0.25.0, sequel 0.3.11 (SQL), bash 0.25.1. Dockerfile memakai `tree-sitter-containerfile` 0.9.2 karena `tree-sitter-dockerfile` 0.2.0 masih API tree-sitter 0.20. Vue memakai `tree-sitter-vue-next` 0.1.0 (API `tree-sitter-language`).
- 2026-10-27 (T8): Blade: tidak ada crate resmi → git submodule `crates/kilat-syntax/grammars/tree-sitter-blade` (EmranMR, MIT, tag v0.12.3, ABI 15) di-compile `build.rs` dengan `cc` (=1.2.67, versi 1.2.x dipaksa `tree-sitter-sequel`). Satu-satunya `unsafe` di workspace: deklarasi FFI `tree_sitter_blade` (modul kecil dengan `#[allow(unsafe_code)]`).
- 2026-10-27 (T8): query Vue (nvim-treesitter) dan injeksi HTML-nya memakai predikat Neovim (`#lua-match?`, `#gsub!`) yang tidak dievaluasi binding Rust, jadi query Vue ditulis ulang. Pola `envoy` Blade (`#has-ancestor?`) dibuang. Capture Markdown diganti ke nama tema editor (`title`, `link_uri`, `link_text`, `emphasis`, `emphasis.strong`).
- 2026-10-27 (T8): `.env` dan dotfile shell (`.bashrc`, `.zshrc`, ...) dideteksi sebagai Shell; `Dockerfile.*` sebagai Dockerfile; `Cargo.lock`/`Pipfile`/`poetry.lock` sebagai TOML.
- 2026-10-27 (T9): warna kurung memakai `TextDecorationCollection` gpui-component (dekorasi aplikasi menang atas syntax highlight), dua lapisan: pasangan di kursor (background warna selection) lalu warna kurung. Unmatched hanya dilaporkan untuk ()[]{} yang MISSING pasangannya atau berada di node ERROR (bukan `<`/`>` yang juga operator).
- 2026-10-27 (T9): hot-reload `settings.toml` memakai polling mtime+ukuran tiap 1 detik (tanpa dependency watcher); `HighlightTheme` dibangun lewat format JSON publiknya karena field gaya di gpui-component privat. Format tema Kilat tetap TOML sendiri (ADR-6 belum diputuskan; importer VS Code = T16).
- 2026-10-27 (T10): panel Search bawaan `EditorState` tidak punya toggle regex, jadi find bar ditulis sendiri. gpui-component mengikat Cmd+F (Search) dan Cmd+Shift+F (Replace) di konteks `Input`; binding Kilat untuk find/replace/find_in_project didaftarkan ulang di konteks `Input` supaya menang (binding belakangan menang pada kedalaman konteks yang sama).
- 2026-10-27 (T11): `notify` 8.2.1 (hanya fitur `macos_fsevent`) dan `async-channel` 2.5.0 sudah ada di graph dependency GPUI, jadi tidak menambah crate baru. Hanya root workspace yang dipantau; file yang dibuka dari luar workspace (argumen CLI) tidak di-reload otomatis, tetapi konflik tetap tertangkap saat save (cek mtime).
- 2026-10-27 (T11): "Pertahankan" tidak memperbarui mtime yang tercatat, sehingga Cmd+S berikutnya tetap menampilkan prompt Timpa/Batal (tidak menimpa diam-diam).
- 2026-10-27 (T12): memakai `nucleo-matcher` 0.3.1 (inti crate `nucleo`) langsung, bukan `nucleo` 0.5, karena `nucleo` membawa thread pool sendiri; pencarian dijalankan di background executor GPUI per ketikan. File yang di-ignore tidak masuk index quick open (seperti `search.exclude` VS Code), walau tetap terlihat redup di sidebar.
- 2026-10-27 (T13): hasil find in project dialirkan lewat buffer bersama yang dikuras UI tiap 16 ms selama pencarian (bukan channel yang membangunkan task dari thread walker): update UI ter-batch dan deterministik di scheduler test GPUI. Untuk alasan yang sama watcher file bisa dimatikan lewat `MainWindowInit::watch_files` di test (aktif di app).
- 2026-10-27 (T13): panel find in project menggantikan isi sidebar (tab EXPLORER/CARI) seperti VS Code; satu baris hasil per baris file (semua kecocokan di baris itu di-highlight), klik menuju kecocokan pertama.
- 2026-10-27 (T14): `EditorState` tidak mengekspos daftar seleksi, jadi Cmd+D melacak seleksi yang ditambahkannya sendiri per dokumen (reset kalau seleksi aktif bukan salah satunya). Operasi baris (komentar/duplikat/pindah) bekerja pada seleksi aktif saja (multi-cursor sederhana sesuai PRD). Toggle komentar di bahasa tanpa komentar baris (HTML/CSS/Vue/Markdown/Blade) membungkus per baris dengan komentar blok.
- 2026-10-27 (T15): highlighter editor diganti dari adapter tree-sitter gpui-component ke `KilatHighlighter` (seam publik `InputHighlighter` + `set_highlighter_factory`, ADR-2 tetap: editor tetap `CodeEditor`). Alasan: adapter bawaan menunda parse awal file > 2 ms dengan debounce tetap 150 ms (buka file 10.000 baris ~200 ms sampai berwarna). Highlighter Kilat: file ≤ 64 KB parse inkremental sinkron, file besar parse background tanpa jeda saat dibuka dan debounce 30 ms saat mengetik, query dikompilasi di task pembaca file (`kilat_syntax::prepare`). Efek samping baik: warna editor = golden test (satu engine). Folding dimatikan (bukan scope PRD).
- 2026-10-27 (T15): profiling menemukan siklus `Rc` task↔state di highlighter yang membuat instance lama tetap mem-parse (2× parse saat buka file); diperbaiki dengan `Weak`.
- 2026-10-27 (T15): run pertama binary yang baru di-build selalu ~1,1–1,2 dtk (verifikasi code signature macOS untuk binary 28 MB yang belum pernah dijalankan); run berikutnya 183–237 ms. Dicatat sebagai `first_ms` di BASELINE.
- 2026-10-27 (T15): job `cargo-deny` CI dipindah ke `ubuntu-latest` (action Docker), job utama tetap `macos-14` dan sekarang juga membangun `Kilat.app` lewat `script/bundle.sh` + cek ukuran < 30 MB.
- 2026-10-27 (T16, ADR-6 diputuskan): format tema tetap TOML Kilat; tema VS Code didukung lewat importer (bukan format utama) karena pemetaan TextMate → 12 scope bersifat lossy (gaya per-bahasa dan selector bertingkat hilang). Fixture: One Dark Pro dari repo Binaryify/OneDark-Pro, GitHub Dark dari paket VSIX resmi di Open VSX (diekstrak, tanpa menjalankan kode). Warna kurung tetap dari `settings.toml` (default #FFD700/#DA70D6/#179FFF) walau tema VS Code punya `editorBracketHighlight.*`.
- 2026-10-27 (akhir): pengukuran akhir di f9b898e: startup median 186 ms, RSS 127 MB (footprint 69 MB) dengan 3 tab, `Kilat.app` 28,0 MB; headless: highlight 10.000 baris 74 ms, buka+highlight 92 ms (margin ke 100 ms tipis, bervariasi 83–92 ms karena CPU dibagi proses lain), scroll terlama 1,2 ms, ketik terlama 4,8 ms.
- 2026-10-27 (T17): dokumen didaftarkan dengan rank `Alternate` untuk `public.text`/`public.source-code`/turunannya plus `public.data` (supaya `.vue`, `.toml`, `.env` yang tidak punya UTI teks tetap muncul di "Open With"); konsekuensinya Kilat juga ditawarkan untuk file biner, yang ditolak dengan pesan non-UTF-8 seperti biasa. Folder (`public.folder`, role Viewer) untuk drop ke ikon Dock. Nama aksi keymap tetap `open_folder` (kompatibel dengan `keymap.toml` lama) walau Cmd+O sekarang juga menerima file.
- 2026-10-27 (T17): file yang dibuka dari luar workspace tetap tidak dipantau watcher (sama dengan argumen CLI, lihat T11); konflik tertangkap saat save. Window tanpa folder tidak punya Cmd+P / find in project.
- 2026-10-27 (T18): tombol sidebar ditaruh di title bar (konvensi macOS: Finder, Xcode, Notes), bukan di status bar: percobaan pertama di status bar menghasilkan ikon 12 px yang mudah terlewat. Konsekuensi: title bar sistem diganti `TitleBar` gpui-component (judul window tetap diset untuk menu Window/Mission Control). `Button` gpui-component tidak menghentikan propagasi mouse, jadi tombol dibungkus elemen yang menghentikan mouse down supaya klik tidak menggeser window dan double-click tidak memicu zoom.
- 2026-10-27 (T19): DMG dibuat dengan `hdiutil` langsung, bukan format `dmg` cargo-packager, karena cargo-packager mengunduh script `create-dmg` dari GitHub saat build dan mengatur jendela lewat AppleScript Finder (butuh izin Automation). Tanpa background/posisi ikon kustom. App tetap ad-hoc signed tanpa notarisasi (butuh Apple Developer ID), jadi Gatekeeper memblokir pembukaan pertama di Mac lain.
- 2026-12-23 (T20): T20 cukup memakai `gpui-pre-apple`. Platform macOS dari `current_platform` hanya bisa dibuat di main thread, sedangkan test di dalam crate berjalan di thread lain; `AppleTextSystem` dan `MetalHeadlessRenderer` bisa dibuat di sana
- 2026-12-23 (T20): Temuan T20 untuk T23: lebar sidebar dibagi proporsional, jadi ikut melebar saat window diperbesar (240 px di 1280, 360 px di 1920). `resizable_panel()` punya opsi `.fixed()` untuk menahannya di 272 px
- 2026-12-23 (T21): Dua file di luar story: `kilat-editor/src/backend.rs`, karena gpui-component 0.8.1 mengabaikan `editor.line_number` sehingga gayanya dipasang ulang di `prepaint`; `ui_shots.rs`, karena hanya gambar uji yang menangkapnya
- 2026-12-23 (T21): Nomor baris kini mengikuti tema: tanpa `gutter` tetap `muted`; tema VS Code memakai `editorLineNumber.foreground`, jadi lebih redup (GitHub Dark 1,7:1, One Dark Pro 1,8:1), sama seperti di VS Code
- 2026-12-23 (T21): Untuk T23, T24, T28: di tema VS Code, `sidebar` di atas `accent` hanya 1,6:1 (One Dark Pro) dan 2,5:1 (GitHub Dark). Pilih `sidebar` atau `foreground` yang lebih kontras untuk tanda menyala
- 2026-12-23 (T21): Untuk T25, T27: `error` di atas `background` hanya 4,38:1 (di `sidebar` 5,22:1). Sampai T28, folder di baris terpilih Cmd+P masih 3,76:1 (sebelum T21 2,60:1)
- 2026-12-23 (T22): T22 menyentuh dua file di luar story: `kilat-app/src/theme.rs` (pembaca tema Kilat, karena `row_active`, `guide`, dan `strong` tidak ada di tema gpui-component) dan `kilat-theme/src/lib.rs` (hanya test; `contrast` ada di sana)
- 2026-12-23 (T22): Dialog nama file (T22): input difokuskan sesudah `open_alert_dialog`, dan `on_ok` menutup dialog sendiri lalu mengembalikan `false`. Urutan lama: nama yang diketik tidak masuk, dan fokus direbut 250 ms setelah file baru terbuka
- 2026-12-23 (T22): Baris tree (T22): klik berlaku selebar sidebar, latarnya mulai 8 px dari tepi. Entri di-ignore hanya meredupkan tanda dan nama, supaya garis indentasi tidak putus
- 2026-12-23 (T22): Tanda Blade dan HTML memakai scope `tag` dari tema (#E06C75 di Kilat Dark) sesuai daftar acuan, bukan #E67C85 seperti di mockup (T22)
- 2026-12-23 (T22): Temuan T22 untuk T23: sampai lebar sidebar menjadi 272 px, nama panjang lebih sering terpotong daripada sebelumnya karena jorokan per tingkat naik dari 12 ke 16 px
- 2026-12-23 (T23): Baris atas (T23): `TitleBar` gpui-component tetap menangani geser dan klik ganda; isinya `absolute` supaya bebas dari jarak bawaannya, dan tombolnya menahan mouse down
- 2026-12-23 (T23): Klik ganda di tombol baris atas dihitung sekali (T23): sesudah klik pertama tombolnya pindah atau tertutup dialog, jadi klik kedua ditahan di tingkat window. Berlaku juga untuk palet T28 selama tombolnya lewat `clickable`
- 2026-12-23 (T23): Baris atas sempit (T23): bahasa hilang dulu, lalu posisi, baru nama terpotong, lewat baris kedua yang tidak terlihat (`flex_wrap`) dan shrink 9999 seperti di mockup. Path lengkap ada di tooltip nama file
- 2026-12-23 (T23): Lebar sidebar (T23): `.fixed()` menahan 272 px saat window diubah ukurannya, dan batas gesernya mengikuti lebar window supaya kode selalu mendapat 360 px
- 2026-12-23 (T23): Ke Baris (T23): `on_ok` menutup dialog sendiri dan mengembalikan `false`, seperti dialog nama file di T22. Kalau `true`, fokus direbut 250 ms kemudian
- 2026-12-23 (T23): `TestWindow` GPUI panic saat window digeser, tetapi diam saat klik ganda title bar. Untuk tombol yang pindah saat diklik, uji tekan kedua dengan `click_count: 2` lalu geser (T23)
- 2026-12-23 (T23): T23 menyentuh `kilat-theme/src/vscode.rs` di luar story: `focusBorder` yang transparan penuh diganti `textLink.foreground`, dan `on_accent` menilai aksen seperti yang terlihat, supaya tanda menyala terbaca di tema VS Code
- 2026-12-23 (T24): Daftar Terbuka (T24): `uniform_list` setinggi isinya sampai 40% sidebar, di `editor_pane/open_files.rs`. Baris aktif ditampilkan saat file dibuka atau berganti dan saat tinggi window berubah, jadi gulir manual tidak ditarik balik
- 2026-12-23 (T24): Klik ganda (T24): klik kedua ditangkap di tingkat window dan menjadi milik file yang pertama diklik, karena barisnya bergeser saat daftar Terbuka berubah. Berlaku untuk tree, daftar Terbuka, dan hasil pencarian
- 2026-12-23 (T24): Menahan baris (T24): `hold_rows` menggeser gulir list sebesar pergeseran tepi atasnya. Tepi itu (`ListTop`) disimpan pemilik list supaya bertahan selama tersembunyi; list yang isinya diganti harus kembali ke baris pertama sendiri
- 2026-12-23 (T24): Tree mulai ditahan setelah barisnya ada dan file awal selesai dimuat (T24): GPUI menggambar window baru sekali sebelum `open_window` selesai, jadi file dari Finder datang sesudah gambar pertama
- 2026-12-23 (T24): Nama kembar (T24): ditulis bagian akhir path terpendek yang tidak dimiliki kembarannya (`app/src`, `core/src`). Kalau tidak muat, nama terpotong dulu, berbeda dari mockup, supaya barisnya tetap bisa dibedakan
- 2026-12-23 (T24): T24 menyentuh `frame_time.rs` di luar story: hanya komentar yang masih menyebut tab
- 2026-12-23 (T25): Halaman Cari di project (T25): menggantikan halaman file di root (`search_open`). Hasilnya memakai `v_virtual_list`, karena tinggi judul file (40 px) dan baris kode berbeda
- 2026-12-23 (T25): Meninggalkan halaman pencarian (T25): baru setelah file yang diminta tampil atau gagal dibuka (`FileRequested`, lalu `ActiveChanged` atau `LoadFailed`), supaya file sebelumnya tidak sempat terlihat
- 2026-12-23 (T25): Fokus di halaman pencarian (T25): yang jatuh ke tree atau area kosong kembali ke kolom isian lewat `cx.on_focus`, dan Esc ditangani window supaya bekerja setelah Tab. Window uji kini diaktifkan, karena peristiwa fokus butuh itu
- 2026-12-23 (T25): Fokus yang hilang (T25, AC5, disetujui user): `on_focus_lost` di window memindahkannya ke halaman yang tampil. Satu aturan untuk semua, bukan perbaikan per tombol; sebelumnya semua pintasan mati sampai window diklik
- 2026-12-23 (T25): Kolom nomor hasil (T25, disetujui user): lebarnya dihitung seperti di editor, bukan 44 + 20 px. Satu lebar untuk semua hasil; bergeser satu digit dari kode kalau jumlah baris filenya lebih banyak digit
- 2026-12-23 (T25): Enter di kolom pencarian (T25, AC4) membuka hasil terpilih; sebelumnya mengulang pencarian. Hasil dan gulirannya bertahan saat halamannya dibuka lagi
- 2026-12-23 (T25): Baris panjang (T25): `line_match` menyimpan paling banyak 200 huruf sebelum kecocokan pertama, lalu halaman memotong lagi menurut lebar window
- 2026-12-24 (T26): Warna hasil: dihitung dari seluruh isi file saat barisnya terlihat, paling banyak dua file sekaligus, dan dibuang saat pencarian atau tema berganti. Baris yang berubah sesudah diwarnai tetap berwarna menurut teks yang tampil
- 2026-12-24 (T26): Baris yang berubah sejak pencarian (AC3) dikenali dari hash seluruh barisnya, yang dicatat saat mencari: teks hasil hanya potongannya, jadi tanpa hash itu perubahan di luar potongannya tidak ketahuan
- 2026-12-24 (T26): Kurung di hasil (AC1) selalu memakai warna kedalamannya lewat `overlay` sendiri. Editor memakai `combine_highlights` GPUI, yang memilih salah satu warna secara sembarang, jadi sebagian kurungnya berbeda dari hasil (Kandidat)
- 2026-12-24 (T26): Gaya hasil disimpan sebagai letak dan nomor gaya: 10.000 hasil di 250 file JS padat memakai 37 MB, bukan 656 MB
- 2026-12-24 (T26): Teks hasil dipotong selebar kolomnya sebelum dibentuk, karena GPUI membuat font baru di setiap pergantian warna. Ditolak: menggambar huruf sendiri dan menjatah pewarnaan per frame
- 2026-12-24 (T26): Batas yang diketahui (AC2): kalau semua baris yang tampil penuh token pendek, lompatan satu layar per frame melewati 16 ms (SQL padat median 20,5 ms; 300 px per frame maks 10,3 ms). Editor butuh 70-81 ms untuk isi padat
- 2026-12-24 (T26): `search_frame_time`: semua barisnya berbeda, karena GPUI menyimpan bentuk teks yang sama, dan setiap frame memakai waktu tercepat dari tiga ulangan, karena proses lain hanya bisa menambah waktunya
- 2026-12-24 (T27): Di dalam hasil pencarian, warna sintaks dan kurung tidak dipasang, karena pustaka memilih sembarang di antara warna yang bertumpuk. Hasil aktif hanya ada selama fokusnya bukan di kode: seleksi menutupi latar hasil
- 2026-12-24 (T27): Kolom cari digambar dari render window, bukan view sendiri, supaya penjaga klik ganda baris atas mengenali tombol yang saling menggantikan. Catatan letak kurung dihapus hanya kalau teksnya benar-benar berubah
- 2026-12-24 (T27): Di 640 px, Cmd+F juga menaruh "Ganti…" di baris kedua, jadi kode bergeser 38 px di lebar itu saja
- 2026-12-24 (T27): Uji rusak dibatasi 8 kerusakan, dan reviewer tidak menjalankan test: satu mutasi membuat loop tanpa akhir dan laptop restart dua kali (aturannya di CLAUDE.md)
- 2026-12-24 (T28): Riwayat file dicatat di window dari file yang pernah aktif, paling banyak 32, termasuk yang ditutup. Yang sudah dihapus dari disk dilewati, dan nama baru diikuti
- 2026-12-24 (T28): Kalau file aktif berganti selama palet terbuka, palet dipertahankan dan fokusnya dikembalikan, supaya file yang selesai dimuat tidak merebut ketikan. Cmd+F dan Cmd+N menutup palet
- 2026-12-24 (T28): Tab memindahkan pilihan, bukan fokus. Enter menunggu pencarian selesai, sedangkan klik membuka baris yang terlihat. Klik kedua dari klik ganda ditahan lewat Clicked::Palette di open_files.rs
- 2026-12-24 (T28): Batasan: cuplikan baris tujuan memakai isi file saat : pertama diketik, jadi tidak ikut berubah kalau file dimuat ulang dari disk selama palet terbuka
- 2026-12-24 (T29): Pemberitahuan punya tempat sendiri di bawah kode, jadi area kode yang menyusut. Jarak kiri 50 px, sejajar nama file di baris atas, dan menyusut sampai 20 px di halaman sempit, seperti markup akhir mockup
- 2026-12-24 (T29): Klik di pemberitahuan tidak mengambil fokus dari kode, untuk semua tombol mouse (`on_any_mouse_down`). Elemen baru lain di halaman file perlu hal yang sama, karena `kilat-root` mengambil fokus
- 2026-12-24 (T29): "Muat ulang dari disk" kini juga menghapus pesan "dipulihkan dari draft"; dulu pesannya tetap tampil padahal draftnya sudah dibuang
- 2026-12-24 (T29): Latar tombol pemberitahuan dicampur dari `strong`, bukan `field_border`: di tema impor `field_border` bisa sama dengan warna teks, sehingga label tombolnya pudar
- 2026-12-24 (T29): `Clicked::Palette` (T28) berganti nama menjadi `Clicked::Closed`, karena tombol pemberitahuan juga memakainya untuk menahan klik kedua dari klik ganda
- 2026-12-24 (T30): Halaman awal (tanpa folder dan file) digambar di atas panel sidebar, bukan menggantikannya: `h_resizable` mencatat lebar panel hanya saat pertama diukur, jadi jangan menggambarnya pertama kali dengan sidebar tersembunyi
- 2026-12-24 (T30): Di halaman awal Cmd+B tidak berpengaruh dan tombol sidebar tidak ada. Lebar dan status sembunyi sidebar tetap seperti sebelumnya saat file dibuka
- 2026-12-24 (T30): Halaman kosong tidak menampilkan teks selama file dimuat, supaya tidak berkedip saat Kilat dibuka dengan file. `PaneConfig.has_folder` membedakan kedua halamannya
- 2026-12-24 (T30): Ada tidaknya file yang bisa dibuka lagi diperiksa saat file ditutup, dibuka lagi, atau disk berubah, bukan saat menggambar: disk jaringan yang putus bisa menahan setiap frame
- 2026-12-24 (T30): Petir digambar dari SVG satu warna di `assets.rs`, sebentuk dengan ikon aplikasi di `script/make-icon.py`. Kalau bentuknya diubah, ubah di kedua tempat itu
- 2026-12-24 (T31): Ukuran huruf bawaan 14 hanya untuk config baru; `settings.toml` yang sudah ada menyimpan ukurannya sendiri. File tanpa `font_size`, atau yang rusak, ikut bawaan baru
- 2026-12-24 (T31): Warna `tab_*`, `title_bar*`, `list_*`, `sidebar_foreground`, `sidebar_border`, `danger`, dan `warning` pustaka tidak diatur lagi di `theme.rs` karena tidak ada yang membacanya. Atur lagi kalau memakai komponen yang membacanya
- 2026-12-24 (T31): Gambar uji `cari-*` bisa berbeda antar-putaran karena urutan file hasil pencarian tidak tetap; bandingkan gambar lain untuk mencari perubahan tampilan
- 2026-12-24 (T31): MacBook tanpa kipas melambat sesudah beban lama: uji dulu kecepatan CPU (parse big.rs normal 74 ms) sebelum `perf-tests.sh`. Saat panas gulir hasil 20 ms, normal 10–15 ms
- 2026-12-24 (T31): Startup saat layar aktif 206–1.894 ms dan penyebabnya belum diketahui; versi Oktober saat itu tidak lebih cepat. Tetapkan jumlah putaran sebelum mengukur, catat semuanya, dan jalankan versi lama bergantian
- 2026-12-24 (T31): Lima putaran T31 dan pengukuran Oktober dilakukan saat layar terkunci (footprint 67–73 MB, saat aktif 119–133 MB). Penandanya `CGSSessionScreenIsLocked` di `ioreg -n Root -d1 -a`, bukan `IOConsoleLocked`
- 2026-12-24 (sesudah T31): Startup dengan layar aktif diukur ulang atas permintaan user: median 219 ms dari lima putaran yang ditetapkan di awal (198–333 ms), RSS 116–142 MB. Putaran 266 ms bertepatan dengan Spotlight yang sedang mengindeks
- 2026-12-24 (sesudah T31): Label menu macOS memakai istilah tampilan baru ("Tutup File", "File Terbuka Berikut", "Cari File"), dipilih user. Nama aksi seperti `close_tab` dan `next_tab` tetap, karena dipakai di `keymap.toml` user
- 2026-12-24 (T32): Token tidak memberi warna di tempat kurung berwarna, karena `combine_highlights` di `gpui-pre` memilih warna yang bertumpuk menurut hash, bukan urutan lapisan. Lapisan baru yang mewarnai teks harus dikecualikan dengan cara yang sama
- 2026-12-24 (T32): Pustaka melebarkan dekorasi di teks yang diganti (Cmd+/, tempel, undo, muat ulang). Kilat menggeser letak kurungnya sendiri dan memasang ulang di frame yang sama; test geseran harus memuat penggantian, bukan hanya sisipan
- 2026-12-24 (T32): Saat `gpui-kit` dinaikkan, jalankan `brackets_keep_their_own_colors` dan `edits_from_many_cursors_move_brackets`: keduanya menjaga letak kurung Kilat tetap sama dengan yang terpasang di pustaka
- 2026-12-24 (T32): Kurung di teks pengganti berwarna token sampai dihitung ulang (minimal 120 ms), sama seperti kurung yang baru diketik. Kurung interpolasi di string PHP kini berwarna kedalaman, karena sejak T9 dihitung sebagai pasangan
- 2026-12-25 (CI): job utama dipindah dari `macos-14` ke `macos-26` (arm64), disetujui user. GitHub memensiunkan runner `macos-14` pada 2026-11-02, sehingga job itu gagal dalam 1 detik tanpa menjalankan tes. `macos-15` tidak dipilih karena mulai dipensiunkan Agustus 2027.
- 2026-12-25 (CI): `cargo test` di CI memakai `--no-fail-fast -- --test-threads=1`, disetujui user. Run pertama di `macos-26` gagal di dua tes batas waktu `kilat-syntax` (112 ms dan 108 ms, batas 100 ms). Dugaan: tes paralel berebut CPU di runner. Batas waktu tidak diubah.
- 2026-12-25 (CI): batas dua tes waktu `kilat-syntax` di CI menjadi 150 ms lewat `KILAT_PERF_LIMIT_MS`, disetujui user; di laptop tetap 100 ms. Dengan `--test-threads=1` hasilnya tetap 110 ms dan 108 ms, jadi dugaan berebut CPU salah: runner memang lebih lambat. Opsi itu dicabut, `--no-fail-fast` tetap. Tes lain di workspace lulus di runner.

## Perubahan

Diisi saat scope atau asumsi berubah. Format: tanggal, apa yang berubah, kenapa, task terdampak.

- 2026-10-27: risiko ukuran binary: setelah T8 binary release 27,1 MB (18 grammar statis). Batas `.app` 30 MB (T15). Kalau terlampaui: coba `opt-level = "s"` untuk crate grammar/gpui di profil release sebelum mempertimbangkan grammar dinamis (ADR-3, v1.1).
- 2026-12-23: user memilih "Arah baru" setelah usulan pertama dinilai belum pas. Ini menggantikan "Layout v1 sengaja mirip VS Code" di PRD. Tampilan status bar (T1), tab bar (T6), panel CARI (T13), dan title bar (T18) diganti lewat T23–T25; perilaku dan test-nya dipertahankan. T20–T31 ditambahkan dan disetujui user pada tanggal yang sama. G2, T5b, dan U-1 tidak berubah.
- 2026-12-23: T22 mendapat AC4 (warna seleksi tema VS Code) dari Kandidat T21, disetujui user, karena baris aktif di tree memakai warna itu.
- 2026-12-23: T23 mendapat AC6 (lebar sidebar, dari Log T20 dan T22) dan AC7 (Ke Baris menerima ketikan, dari Kandidat T22), disetujui user.
- 2026-12-23: T25 mendapat AC5 (fokus yang hilang, dari Kandidat prioritas tinggi) dan satu putaran perbaikan di luar batas dua putaran, disetujui user. Blocker di re-review 2/2 dan dua bug lama punya penyebab yang sama: fokus tertinggal di elemen yang sudah tidak digambar.
- 2026-12-24: T32 ditambahkan dari Kandidat prioritas tinggi (T26), disetujui user. Percobaan dengan salinan `combine_highlights` dan token contoh: 38–48% kurung salah warna di Rust, TypeScript, TSX, dan JavaScript, hanya kurung di dalam string di PHP, 0 di Go, dan hampir semuanya berganti saat digulir, karena pemenangnya mengikuti hash nomor gaya. Usul semula (menggabungkan seperti `overlay`) diganti: token tidak memberi warna di tempat kurung, seperti di dalam hasil pencarian (T27). Sesudah review, Kilat menggeser sendiri letak kurung saat teks diubah, karena pustaka melebarkan dekorasi di teks yang diganti (Cmd+/, tempel, muat ulang). Bug kurung di Blade yang ditemukan sekalian punya penyebab lain di `kilat-syntax`, di luar dua file yang disetujui, jadi masuk Kandidat.
