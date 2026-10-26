# BASELINE: pengukuran performa Kilat

Ditulis otomatis oleh `script/measure.sh` (release build, macOS arm64).

- `startup_ms`: median dari N run (default 3): `main()` sampai callback frame pertama (log internal).
- `first_ms`: run pertama (cache paling dingin).
- `wall_ms`: dari proses diluncurkan oleh script sampai frame pertama (termasuk exec + dyld).
- `rss_mb`: `ps -o rss=` setelah idle beberapa detik (Real Memory).
- `footprint_mb`: `footprint -p` phys_footprint (kolom Memory di Activity Monitor).
- `binary_mb` / `app_mb`: ukuran `target/release/kilat` dan `Kilat.app`.

| tanggal | commit | startup_ms | first_ms | wall_ms | rss_mb | footprint_mb | binary_mb | app_mb | tab | catatan |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-10-27 01:38 | uncommitted+dirty | 187 | 513 | 199 | 86.3 | 44.0 | 10.0 | n/a | 0 | T1 window kosong + sidebar; layar terkunci, CPU dibagi build lain |
| 2026-10-27 02:24 | 44dc1b9+dirty | 192 | 729 | 203 | 99.8 | 49.0 | 17.2 | n/a | 3 | T5 editor read-only, grammar ter-link; 3 tab |
| 2026-10-27 02:58 | ecef07d+dirty | 187 | 601 | 198 | 99.7 | 49.0 | 27.1 | n/a | 3 | T8: 18 bahasa + injection; 3 tab |
| 2026-10-27 04:04 | 429fe02+dirty | 208 | 1206 | 221 | 108.1 | 70.0 | 28.0 | 27.9 | 3 | T15: .app cargo-packager, highlighter kilat-syntax; 3 tab (Rust 10k, Blade, Vue) |
| 2026-10-27 04:04 | 429fe02+dirty | 183 | 237 | 193 | 127.1 | 68.0 | 28.0 | 27.9 | 3 | T15 ulang (binary sudah pernah diluncurkan); 3 tab |
| 2026-10-27 04:11 | f9b898e | 186 | 602 | 197 | 127.2 | 69.0 | 28.0 | 28.0 | 3 | akhir (T16): 3 tab Rust 10k + Blade + Vue |
