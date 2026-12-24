# PRD & Dokumen Pendukung: Code Editor Ringan berbasis GPUI

Oct 27, 2026 · @Alfian maulana

Dokumen pendukung: Technical Design (arsitektur, stack, ADR, lampiran teknis) · PLAN.md (task list per iterasi, siap disalin ke repo).

## Ringkasan eksekutif

**Kilat** (codename, bebas diganti) adalah code editor desktop native berbasis Rust + GPUI untuk macOS, dengan satu janji: buka folder project dan baca/edit kode dengan syntax highlighting setara VS Code, pada RAM idle di bawah 150 MB dan startup di bawah 300 ms. Ia mengganti Antigravity untuk pekerjaan harian "buka dan edit kode", bukan mengganti fitur agentic AI-nya.

**Kenapa ganti Antigravity.** Antigravity adalah fork VS Code di atas Electron. Laporan pengguna di forum Google menyebut RAM 2 GB saat idle dan 3,5 GB+ saat dipakai coding, plus memory leak di macOS ([forum Google AI Developers, Juni 2026](https://discuss.ai.google.dev/t/antigravity-ide-taking-up-too-much-memoery/170965)). Untuk kebutuhan "buka kode dan lihat", hampir semua itu overhead yang tidak kamu pakai.

**Kenapa tidak pakai Zed saja (jawaban jujur).** Zed sudah native, dibangun di atas GPUI yang sama, open source, ringan, dan punya tree-sitter highlighting, LSP, git, dan AI. Kalau tujuannya hanya "editor ringan", Zed adalah jawaban yang bisa dipakai besok pagi tanpa 2–3 bulan coding. Project ini masuk akal hanya kalau ada tujuan di luar itu, dan saya lihat ada tiga:

1. **Kontrol penuh, nol risiko vendor.** Antigravity 2.0 mengganti IDE dengan antarmuka chatbot lewat auto-update tanpa opsi rollback; tool closed-source bisa berubah kategori produk kapan saja.
2. **Investasi skill GPUI** yang sudah kamu mulai di project HTTP client; editor adalah kasus uji GPUI paling berat (custom element, virtual scrolling, text layout) dan hasilnya bisa dipakai ulang lintas app.
3. **Editor yang sengaja minimal.** Tanpa LSP, AI, collab, dan extension host, footprint-nya bisa tetap jauh di bawah Zed sekalipun.

Rekomendasi: pakai Zed sebagai daily driver selama Kilat dibangun. Zed jadi benchmark performa sekaligus referensi kode (source-nya terbuka, Apache/GPL).

**Scope yang direkomendasikan.** MVP "reader-first editor" dalam 8 minggu part-time: file tree, beberapa file terbuka, editor dengan tree-sitter highlighting + bracket pair colorization, find in file, save. LSP, terminal, git, dan extension berada di luar v1.

Satu klarifikasi istilah: "warna seperti beautify extension" saya baca sebagai **syntax highlighting + bracket pair colorization** (warna token dan kurung berpasangan). Kalau yang dimaksud juga *formatter* (merapikan indentasi seperti extension Beautify/Prettier), itu masuk v1.1 lewat external formatter, lihat bagian Scope.

## PRD: tujuan, pengguna, scope, requirement

Tujuan v1: Kilat bisa dipakai sebagai editor utama untuk membuka dan mengedit project Laravel, Next.js, Vue, Rust, Go, dan Python sehari-hari, tanpa membuat kamu membuka VS Code/Antigravity lagi untuk kerja "baca-edit-save".

**Pengguna.** Satu pengguna utama: kamu sendiri (developer, macOS, project multi-bahasa). Pengguna kedua yang mungkin: tim SMKARIER yang ingin editor ringan di laptop spek rendah. Desain v1 hanya untuk pengguna pertama; jangan bangun fitur untuk pengguna kedua sebelum v1 dipakai harian.

**Metrik keberhasilan v1** (diukur di MacBook kamu, release build):

| Metrik | Target | Cara ukur |
| --- | --- | --- |
| Hari berturut-turut Kilat jadi editor utama | 10 hari kerja tanpa balik ke VS Code untuk edit biasa | Catatan manual |
| RAM idle, 1 project dan 3 file terbuka | < 150 MB | Activity Monitor, Real Memory |
| Cold start sampai editor bisa diketik | < 300 ms | `time` + log timestamp internal |
| Buka file 10.000 baris, highlight tampil penuh | < 100 ms | Log timestamp internal |
| Input latency ketik satu karakter | < 16 ms (1 frame) | Log timestamp internal |
| Binary size (.app) | < 30 MB | `du -sh` |

### Scope

**Termasuk (v1)**

- Buka folder sebagai workspace; file tree menghormati `.gitignore`
- Beberapa file terbuka sekaligus, unsaved indicator, close/reopen file
- Syntax highlighting via tree-sitter untuk: PHP, Blade, JavaScript, TypeScript, TSX, Vue, HTML, CSS, JSON, YAML, TOML, Markdown, Rust, Go, Python, SQL, Shell, Dockerfile
- Bracket pair colorization (3 warna bergilir) + highlight pasangan kurung di kursor
- Editing dasar: multi-cursor sederhana (Cmd+D), undo/redo, auto-indent, comment toggle, duplicate line, move line
- Find in file (Cmd+F) dengan regex dan replace; find in project (Cmd+Shift+F) via ripgrep library
- Quick open file (Cmd+P) dengan fuzzy match
- Deteksi perubahan file di disk (file watcher) dan reload
- Tema: satu tema gelap bawaan + import tema VS Code (JSON `tokenColors`) sebagai stretch goal v1
- Settings minimal lewat file `settings.toml` (font, ukuran font, tab size, tema)

**Tidak termasuk (sengaja ditunda)**

- LSP / autocomplete / go-to-definition (v2; masuk hanya kalau footprint tetap < 250 MB)
- Terminal terintegrasi, git panel, debugger
- Sistem extension/plugin
- Fitur AI/agent (pakai CLI agent di terminal terpisah: Claude Code, Codex, Gemini CLI)
- Formatter (v1.1: panggil formatter eksternal seperti Prettier/Pint/rustfmt lewat `settings.toml`)
- Linux dan Windows (v1.2; GPUI sudah mendukung keduanya, tapi tiap platform butuh QA sendiri)
- Collaboration, remote development, settings sync

### Requirement non-fungsional

- Tidak ada proses background selain main process; semua parsing tree-sitter jalan di thread pool internal, bukan subprocess.
- Tidak ada network call sama sekali di v1 (tidak ada telemetry, tidak ada update checker). Ini juga menyederhanakan review keamanan kalau dipakai di lingkungan kantor.
- File > 5 MB dibuka dalam mode read-only tanpa highlighting, dengan pemberitahuan di bawah kode.
- Encoding: UTF-8 saja di v1; file non-UTF-8 ditolak dengan pesan jelas.
- Crash tidak boleh menghilangkan perubahan yang belum disimpan: autosave draft ke `~/Library/Application Support/Kilat/drafts/` tiap 5 detik setelah perubahan terakhir.
- Semua path dari file tree dinormalisasi; tidak ada eksekusi perintah shell dari konten file (mencegah command injection lewat nama file).

## Spesifikasi fitur & UX

Navigasi ada di satu kolom kiri (bisa disembunyikan, Cmd+B): nama folder, Cari file, Cari di project, daftar file terbuka, lalu file tree. Ruang di kanannya untuk kode, dengan satu baris atas berisi nama file, folder, posisi kursor, dan bahasa. Keybinding tetap mengikuti VS Code supaya biaya belajarnya kecil. Tidak ada title bar, tab bar, status bar, activity bar, panel bawah, atau minimap di v1. Tata letak ini menggantikan rencana awal yang meniru VS Code (2026-12-23, alasannya di keputusan arsitektur 6 di PLAN.md).

**File tree**

- Lazy load per folder; folder dibuka saat diklik, bukan saat workspace dibuka. Ini kunci startup cepat di project dengan `node_modules` atau `vendor`.
- Menghormati `.gitignore` lewat crate `ignore`; entri yang di-ignore tetap tampak dengan opacity 50%, tidak disembunyikan.
- Klik tunggal = preview (nama miring di daftar file terbuka, diganti oleh preview berikutnya); klik ganda = permanen. Sama dengan perilaku VS Code.
- Aksi minimal: new file, new folder, rename, delete (ke Trash, bukan hapus permanen), reveal in Finder.

**Editor**

- Buffer teks berbasis rope; semua posisi dalam `(row, col)` UTF-8 byte offset, dikonversi ke grapheme saat render.
- Virtual scrolling: hanya baris yang terlihat + buffer 20 baris yang di-layout. Tanpa ini, file 10.000 baris akan menghabiskan budget 100 ms.
- Gutter: nomor baris, penanda baris berubah (hijau/biru/merah) dibandingkan isi file saat dibuka, bukan dari git.
- Multi-cursor: Cmd+D pilih kemunculan berikutnya, Option+klik tambah kursor, Esc kembali ke satu kursor. Column select ditunda ke v1.1.
- Auto-indent mengikuti baris sebelumnya + aturan tree-sitter `indents.scm` kalau tersedia untuk bahasa itu.
- Soft wrap off secara default; toggle per buffer (Option+Z).

**Syntax highlighting (tree-sitter)**

- Tiap bahasa membawa grammar tree-sitter yang di-compile statis ke binary (tidak ada download grammar saat runtime di v1) dan file query `highlights.scm`, `injections.scm`, `brackets.scm`.
- Parsing inkremental: edit buffer mengirim `InputEdit` ke tree lama, re-parse hanya subtree yang terdampak. Parsing jalan di background thread; UI tidak pernah menunggu parser.
- Injection wajib untuk Blade (PHP + HTML + JS/CSS), Vue (template + script TS + style), Markdown (code fence), dan HTML (script/style). Tanpa injection, Blade dan Vue akan terlihat setengah berwarna dan ini yang paling terasa di stack kamu.
- Capture name dipetakan ke scope tema dengan tabel berikut; nama mengikuti konvensi nvim-treesitter supaya query komunitas bisa dipakai apa adanya.

| Capture tree-sitter | Scope tema | Contoh |
| --- | --- | --- |
| `@keyword`, `@keyword.function`, `@keyword.return` | keyword | `function`, `return`, `use` |
| `@function`, `@function.method`, `@function.call` | function | `handle()`, `->map()` |
| `@type`, `@type.builtin`, `@constructor` | type | `User`, `Vec<T>`, `new Foo` |
| `@variable`, `@variable.parameter`, `@variable.member` | variable, parameter, property | `$request`, `props.title` |
| `@string`, `@string.escape`, `@string.special` | string | `'abc'`, `\n`, regex |
| `@number`, `@boolean`, `@constant`, `@constant.builtin` | constant | `42`, `true`, `PHP_EOL` |
| `@comment`, `@comment.documentation` | comment | `// ...`, `/** */` |
| `@tag`, `@tag.attribute`, `@tag.delimiter` | tag | `<div class="">` |
| `@punctuation.bracket`, `@punctuation.delimiter` | punctuation (dioverride bracket colorizer) | `{ } ( )`, `;` |
| `@operator` | operator | `=>`, `??`, `&&` |

**Bracket pair colorization**

- Pasangan `()`, `[]`, `{}` (dan `<>` hanya untuk Rust/TS generic lewat query) diambil dari tree-sitter `brackets.scm`, bukan regex. Ini yang membuat kurung di dalam string/komentar tidak ikut diwarnai.
- Kedalaman dihitung per pasangan; warna = `bracket_colors[depth % 3]`. Kurung tanpa pasangan diberi warna error (merah) dan underline.
- Pasangan di posisi kursor di-highlight dengan background tipis.

**Tema**

- Format tema: TOML, dengan 10 warna semantik (background, foreground, selection, cursor, dan 6 warna token di atas) + 3 warna bracket. Satu tema gelap bawaan ("Kilat Dark", palet mendekati One Dark).
- Stretch v1: importer tema VS Code yang membaca `tokenColors[].scope` → scope Kilat dengan tabel pemetaan TextMate → tree-sitter. Yang tidak terpetakan jatuh ke foreground.

**Search**

- Find in file: kolom cari dan ganti di baris atas, live highlight semua hasil, Enter/Shift+Enter untuk navigasi, toggle regex dan case-sensitive. Replace one/all.
- Find in project: pakai crate `grep-searcher` + `ignore` (mesin ripgrep) di background thread; hasil di-stream ke satu halaman di tempat kode, dikelompokkan per file, klik membuka file di baris tepat.
- Quick open (Cmd+P): index nama file dibangun sekali saat workspace dibuka (background), fuzzy match pakai `nucleo`.

**Keybinding**

Default mengikuti VS Code macOS untuk 25 aksi paling sering (daftar lengkap di Lampiran). Keybinding bisa dioverride di `keymap.toml`. Tidak ada mode Vim di v1.

## Roadmap

Empat milestone dalam 8 minggu part-time (asumsi 10–12 jam/minggu) dengan dua gate keras: G1 budget memori terukur di akhir minggu 1, dan G2 dipakai harian 10 hari kerja sebelum fitur baru ditambah. Task per milestone, acceptance criteria, dan dependensinya ada di PLAN.md.

_(Diagram roadmap: M0 Fondasi minggu 1 → G1 → M1 Buka dan baca minggu 2–3 → M2 Pakai harian minggu 4–5 → G2 → M3 Search dan polish minggu 6–8; versi gambar ada di dokumen online.)_

G1 memutuskan apakah target 150 MB realistis sebelum editor dibangun; G2 memaksa Kilat dipakai sungguhan sebelum fitur M3 ditambah, supaya yang dipoles adalah masalah nyata, bukan tebakan.

## Estimasi effort, risiko, dan mitigasi

Total v1: sekitar 90–110 jam kerja efektif, atau 8–10 minggu pada 10–12 jam/minggu. Angka ini sudah memakai `CodeEditor` dari kit (ADR-2); jalur custom editor menambah 50–70 jam lagi dan menggeser M1 sekitar 4 minggu.

| Milestone | Task | Estimasi jam | Catatan |
| --- | --- | --- | --- |
| M0 Fondasi | T1–T4 | 20–24 | T4 paling berat: build grammar C lewat `cc`, query dari 6 repo berbeda |
| M1 Buka dan baca | T5–T7 | 24–28 | T5 menentukan apakah ADR-2 bertahan; alokasikan 1 sesi khusus profiling |
| M2 Pakai harian | T8–T11 | 22–26 | T8 injection Blade/Vue sering butuh query custom, bukan sekadar salin |
| M3 Search dan polish | T12–T15 | 20–26 | T13 streaming ke UI butuh desain channel yang rapi; T15 jangan dipotong |
| Stretch | T16 | 8–12 | Hanya kalau M3 selesai tepat waktu |

**Biaya non-waktu.** Nol biaya lisensi: GPUI, GPUI Kit, tree-sitter, dan seluruh dependency berlisensi Apache-2.0/MIT. Apple Developer Program (US$99/tahun) hanya kalau `.app` dibagikan ke orang lain dan perlu notarization. CI macOS runner GitHub gratis untuk repo publik; untuk repo privat, minute macOS dihitung 10x, jadi batasi CI ke push ke `main` dan PR.

**Dampak ke pekerjaan lain.** Project ini bersaing waktu dengan HTTP client GPUI dan app ala Herd. Saran: jangan jalankan dua project GPUI secara paralel sebelum salah satunya melewati gate pemakaian harian; pelajaran API GPUI dari yang pertama memangkas waktu yang kedua. Kalau harus memilih, editor memberi pengembalian harian paling cepat karena dipakai setiap kali kerja.

**Risiko**

| Risiko | Kemungkinan | Dampak | Mitigasi |
| --- | --- | --- | --- |
| Breaking change `gpui-pre`/`gpui-kit` menghabiskan sesi kerja | Tinggi | Sedang | Pin exact (ADR-5), upgrade hanya lewat task `U-n`, baca release notes dulu |
| `CodeEditor` kit tidak mencapai budget RAM/latensi | Sedang | Tinggi | Ukur di T5 sebelum T6; trait `EditorBackend` membatasi radius; keputusan tertulis di G1 |
| Injection Blade/Vue tidak rapi dengan query komunitas | Sedang | Sedang | Mulai dari query Zed/nvim-treesitter, tulis fixture Blade dan Vue dari project nyata kamu |
| Scope creep: tergoda menambah LSP/terminal sebelum G2 | Tinggi | Tinggi | Aturan plan-build-loop: perubahan scope masuk PLAN.md dulu; G2 wajib lewat |
| Project berhenti di tengah karena waktu | Sedang | Tinggi | M1 sudah menghasilkan "viewer kode ringan" yang berguna sendiri; setiap milestone punya nilai pakai |
| Build grammar C gagal di CI (toolchain, `cc`, arm64) | Rendah | Sedang | Semua grammar lewat crate `tree-sitter-<lang>` resmi yang sudah punya `build.rs`; hindari fork |
| Kehilangan data user karena bug save | Rendah | Tinggi | Save atomik temp + rename, autosave draft, test `kill -9` di T7 |

**Kapan berhenti.** Kalau setelah T5 RAM idle > 200 MB dan input latency > 16 ms tanpa jalan perbaikan jelas dalam satu minggu, pilihan jujurnya: (a) terima angka itu dan tetap jauh lebih ringan dari Antigravity, atau (b) hentikan project dan pakai Zed. Jangan masuk ke custom editor tanpa keputusan tertulis di PLAN.md.

## Lampiran

**A. Keybinding default (macOS)**

| Aksi | Keybinding |
| --- | --- |
| Quick open file | Cmd+P |
| Find in file / replace | Cmd+F / Cmd+Option+F |
| Find in project | Cmd+Shift+F |
| Toggle sidebar | Cmd+B |
| New file / Open folder | Cmd+N / Cmd+O |
| Save / Save all | Cmd+S / Cmd+Option+S |
| Close file / Reopen closed file | Cmd+W / Cmd+Shift+T |
| Next / previous open file | Cmd+Option+→ / ← |
| Go to line | Cmd+G |
| Select next occurrence | Cmd+D |
| Add cursor | Option+klik |
| Toggle line comment | Cmd+/ |
| Duplicate line | Cmd+Shift+D |
| Move line up / down | Option+↑ / ↓ |
| Toggle soft wrap | Option+Z |
| Undo / Redo | Cmd+Z / Cmd+Shift+Z |
| Zoom in / out / reset | Cmd+= / Cmd+- / Cmd+0 |
| Open settings | Cmd+, |

**B. Referensi**

- [GPUI Kit](https://github.com/longbridge/gpui-kit): repo, arsitektur tiga lapis, contoh `example-editor`
- [gpui-pre di docs.rs](https://docs.rs/crate/gpui-pre-platform/0.3.9): snapshot mingguan GPUI dan daftar fitur platform
- [Zed](https://github.com/zed-industries/zed): referensi implementasi editor di GPUI, query tree-sitter per bahasa di `crates/languages/src/<lang>/`
- [Forum Google AI Developers, pemakaian memori Antigravity](https://discuss.ai.google.dev/t/antigravity-ide-taking-up-too-much-memoery/170965): dasar angka 2 GB idle / 3,5 GB saat dipakai
