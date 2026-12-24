# BASELINE: highlight dan scroll file besar

- `perf-tests.sh` (headless): `big.rs` 10.000 baris. Highlight = parse + query penuh
  di kilat-syntax. Scroll = window GPUI headless dengan text system CoreText asli,
  gulir 40 baris per langkah, durasi `Window::draw` (render + layout + paint) per frame.
  Ketik window penuh = satu ketikan + `Window::draw` seluruh window Kilat 1920×1080.
  Gulir hasil = window seukuran itu dengan 10.000 hasil "Cari di project" yang semua
  barisnya berbeda, melompat satu layar per frame, sebelum dan sesudah diwarnai;
  setiap frame memakai waktu tercepat dari tiga ulangan. Batas 16 ms terlewati kalau
  semua baris yang tampil penuh token pendek dan melompat satu layar per frame
  (SQL padat: median 20,5 ms; pada 300 px per frame maks 10,3 ms).
- `scroll-bench.sh` (app sungguhan): `frame duration` dari GPUI (`ZED_MEASUREMENTS=1`);
  butuh layar aktif (macOS tidak memberi frame ke window di balik lock screen).

AC T4: highlight < 100 ms. AC T5, T23, dan T26: tidak ada frame > 16 ms.

| tanggal | commit | sumber | hasil |
| --- | --- | --- | --- |
| 2026-10-27 02:21 | 44dc1b9+dirty | perf-tests (headless) | highlight 71.614417ms; scroll 250 frame, p50 411.375µs, p99 433.625µs, max 475.5µs (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat) |
| 2026-10-27 02:05 | 44dc1b9+dirty | scroll-bench (app) big.rs | tidak selesai: layar Mac terkunci sehingga macOS hanya memberi 1 frame (5,18 ms); diulang setelah layar aktif (T5b) |
| 2026-10-27 03:53 | 429fe02+dirty | perf-tests (headless) | highlight 94.6105ms; scroll 250 frame, p50 474.958µs, p99 527.292µs, max 603.5µs (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik n/a |
| 2026-10-27 04:01 | 429fe02+dirty | perf-tests (headless) | highlight 74.041708ms; scroll 250 frame, p50 758.583µs, p99 953.833µs, max 1.041583ms (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.4375ms, max 4.351875ms; buka+highlight 82.896292ms (siapkan query + set_text 5.552458ms, +parse 76.510959ms, +frame 832.875µs) |
| 2026-10-27 04:11 | f9b898e+dirty | perf-tests (headless) | highlight 73.711792ms; scroll 250 frame, p50 758.292µs, p99 993.958µs, max 1.179917ms (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.274708ms, max 4.844208ms; buka+highlight 91.869417ms (siapkan query + set_text 7.64575ms, +parse 83.190542ms, +frame 1.033125ms) |
| 2026-12-23 13:52 | d782a53+dirty | perf-tests (headless) | highlight 90.321167ms; scroll 250 frame, p50 821.292µs, p99 1.013458ms, max 1.017875ms (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.509459ms, max 4.30125ms; ketik window penuh 200 frame, p50 2.652584ms, p99 8.765875ms, max 8.988708ms; buka+highlight 97.771333ms (siapkan query + set_text 7.40975ms, +parse 89.380875ms, +frame 980.708µs) |
| 2026-12-24 06:04 | dafb259+dirty | perf-tests (headless) | highlight 74.22775ms; scroll 250 frame, p50 755.208µs, p99 847.75µs, max 868.417µs (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.207583ms, max 4.20025ms; ketik window penuh 200 frame, p50 2.443792ms, p99 8.302542ms, max 8.343125ms; gulir hasil 500 frame, p50 8.767916ms, p99 10.226042ms, max 10.248208ms; buka+highlight 84.596542ms (siapkan query + set_text 7.3905ms, +parse 76.374875ms, +frame 831.167µs) |
| 2026-12-24 12:38 | 41e91ad+dirty | perf-tests (headless), tidak lulus | highlight 150.723916ms; ketik window penuh 200 frame, p50 3.590459ms, p99 10.531166ms, max 15.739917ms; gulir hasil 500 frame, p50 14.471083ms, p99 19.195083ms, max 20.447833ms. CPU laptop sedang melambat sekitar setengahnya (highlight normalnya 71–77 ms); diulang setelah kecepatannya normal |
| 2026-12-24 12:39 | 41e91ad+dirty | perf-tests (headless) | highlight 91.330458ms; scroll 250 frame, p50 903.875µs, p99 1.11725ms, max 1.260333ms (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.328458ms, max 4.538917ms; ketik window penuh 200 frame, p50 4.669584ms, p99 11.903875ms, max 13.388916ms; gulir hasil 500 frame, p50 9.596583ms, p99 13.662958ms, max 15.209583ms; buka+highlight 88.564708ms (siapkan query + set_text 8.219458ms, +parse 79.448417ms, +frame 896.833µs) |
| 2026-12-24 19:16 | e327f9d+dirty | perf-tests (headless) | highlight 82.539375ms; scroll 250 frame, p50 753.75µs, p99 844.917µs, max 937.667µs (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.251625ms, max 4.296667ms; ketik window penuh 200 frame, p50 2.60675ms, p99 8.655209ms, max 8.890083ms; gulir hasil 500 frame, p50 8.548958ms, p99 9.756292ms, max 10.035666ms; buka+highlight 88.490542ms (siapkan query + set_text 7.513834ms, +parse 80.112458ms, +frame 864.25µs) |
