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
| 2026-12-24 12:39 | 41e91ad+dirty | 1894 | 2119 | 1967 | 120.9 | 122.0 | 28.4 | 28.3 | 3 | T31, layar aktif, mesin sibuk (beban 16). Dibuka bergantian sesudahnya, masing-masing 3 kali: versi Oktober 754–1526 ms, versi ini 688–1300 ms |
| 2026-12-24 12:42 | 41e91ad+dirty | 744 | 1322 | 766 | 119.7 | 128.0 | 28.4 | 28.3 | 3 | T31, layar aktif, CPU menganggur 79% sebelum dan 43% sesudah pengukuran |
| 2026-12-24 12:47 | 41e91ad+dirty | 510 | 907 | 547 | 117.5 | 119.0 | 28.4 | 28.3 | 3 | T31, layar aktif, CPU menganggur 84% sebelum dan 76% sesudah pengukuran; beban di tengahnya tidak tercatat |
| 2026-12-24 12:48 | 41e91ad+dirty | 206 | 324 | 218 | 115.2 | 133.0 | 28.4 | 28.3 | 3 | T31, layar aktif, CPU menganggur 72% sebelum dan 70% sesudah pengukuran; dihentikan di sini karena ini putaran pertama di bawah 300 ms. Dibuka bergantian sesudahnya, masing-masing 2 kali: versi Oktober 332–362 ms, RSS 120–122, footprint 123–124; versi ini 265–347 ms, RSS 117, footprint 119–122 |
| 2026-12-24 13:19 | 41e91ad+dirty | 180 | 816 | 191 | 128.9 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 1 dari 5, jumlahnya ditetapkan sebelum mengukur; median kelimanya 187 ms. Frame terlama (12:39, BASELINE_SCROLL.md, sebelum dua warna tak terpakai dihapus dari theme.rs): mengetik 13,4 ms, menggulir hasil 15,2 ms |
| 2026-12-24 13:20 | 41e91ad+dirty | 188 | 197 | 198 | 128.7 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 2 dari 5 |
| 2026-12-24 13:20 | 41e91ad+dirty | 187 | 201 | 197 | 129.0 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 3 dari 5 |
| 2026-12-24 13:20 | 41e91ad+dirty | 185 | 206 | 196 | 128.6 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 4 dari 5 |
| 2026-12-24 13:20 | 41e91ad+dirty | 200 | 203 | 210 | 128.5 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 5 dari 5 |
| 2026-12-24 17:13 | 41e91ad+dirty | 212 | 1144 | 225 | 128.9 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 1 dari 5 yang kedua; median kelimanya 212 ms. Dimaksudkan untuk layar aktif, tetapi layarnya ternyata terkunci |
| 2026-12-24 17:13 | 41e91ad+dirty | 192 | 665 | 203 | 124.8 | 67.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 2 dari 5 |
| 2026-12-24 17:14 | 41e91ad+dirty | 216 | 216 | 226 | 128.5 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 3 dari 5 |
| 2026-12-24 17:14 | 41e91ad+dirty | 209 | 225 | 222 | 128.5 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 4 dari 5 |
| 2026-12-24 17:14 | 41e91ad+dirty | 212 | 221 | 224 | 128.5 | 73.0 | 28.4 | 28.3 | 3 | T31 tree akhir, layar terkunci, putaran 5 dari 5 |
| 2026-12-24 17:26 | ba193b5 | 333 | 548 | 375 | 120.7 | 144.0 | 28.4 | 28.3 | 3 | T31, layar aktif, putaran 1 dari 5, jumlahnya ditetapkan sebelum mengukur; median kelimanya 219 ms. CPU menganggur selama diukur 24–81% |
| 2026-12-24 17:26 | ba193b5+dirty | 219 | 219 | 230 | 129.3 | 143.0 | 28.4 | 28.3 | 3 | T31, layar aktif, putaran 2 dari 5; CPU menganggur 42–87% |
| 2026-12-24 17:26 | ba193b5+dirty | 198 | 198 | 210 | 141.6 | 142.0 | 28.4 | 28.3 | 3 | T31, layar aktif, putaran 3 dari 5; CPU menganggur 58–90% |
| 2026-12-24 17:27 | ba193b5+dirty | 204 | 230 | 218 | 141.7 | 143.0 | 28.4 | 28.3 | 3 | T31, layar aktif, putaran 4 dari 5; CPU menganggur 58–89% |
| 2026-12-24 17:27 | ba193b5+dirty | 266 | 963 | 290 | 115.9 | 135.0 | 28.4 | 28.3 | 3 | T31, layar aktif, putaran 5 dari 5; CPU menganggur 31–53%, Spotlight sedang mengindeks |
