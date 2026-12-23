# BASELINE: highlight dan scroll file besar

- `perf-tests.sh` (headless): `big.rs` 10.000 baris. Highlight = parse + query penuh
  di kilat-syntax. Scroll = window GPUI headless dengan text system CoreText asli,
  gulir 40 baris per langkah, durasi `Window::draw` (render + layout + paint) per frame.
  Ketik window penuh = satu ketikan + `Window::draw` seluruh window Kilat 1920×1080.
- `scroll-bench.sh` (app sungguhan): `frame duration` dari GPUI (`ZED_MEASUREMENTS=1`);
  butuh layar aktif (macOS tidak memberi frame ke window di balik lock screen).

AC T4: highlight < 100 ms. AC T5 dan T23: tidak ada frame > 16 ms.

| tanggal | commit | sumber | hasil |
| --- | --- | --- | --- |
| 2026-10-27 02:21 | 44dc1b9+dirty | perf-tests (headless) | highlight 71.614417ms; scroll 250 frame, p50 411.375µs, p99 433.625µs, max 475.5µs (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat) |
| 2026-10-27 02:05 | 44dc1b9+dirty | scroll-bench (app) big.rs | tidak selesai: layar Mac terkunci sehingga macOS hanya memberi 1 frame (5,18 ms); diulang setelah layar aktif (T5b) |
| 2026-10-27 03:53 | 429fe02+dirty | perf-tests (headless) | highlight 94.6105ms; scroll 250 frame, p50 474.958µs, p99 527.292µs, max 603.5µs (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik n/a |
| 2026-10-27 04:01 | 429fe02+dirty | perf-tests (headless) | highlight 74.041708ms; scroll 250 frame, p50 758.583µs, p99 953.833µs, max 1.041583ms (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.4375ms, max 4.351875ms; buka+highlight 82.896292ms (siapkan query + set_text 5.552458ms, +parse 76.510959ms, +frame 832.875µs) |
| 2026-10-27 04:11 | f9b898e+dirty | perf-tests (headless) | highlight 73.711792ms; scroll 250 frame, p50 758.292µs, p99 993.958µs, max 1.179917ms (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.274708ms, max 4.844208ms; buka+highlight 91.869417ms (siapkan query + set_text 7.64575ms, +parse 83.190542ms, +frame 1.033125ms) |
| 2026-12-23 13:52 | d782a53+dirty | perf-tests (headless) | highlight 90.321167ms; scroll 250 frame, p50 821.292µs, p99 1.013458ms, max 1.017875ms (Size { 1920px × 1080px }, tinggi baris Some(20px), Some(27) baris terlihat); ketik 17 sampel, p50 3.509459ms, max 4.30125ms; ketik window penuh 200 frame, p50 2.652584ms, p99 8.765875ms, max 8.988708ms; buka+highlight 97.771333ms (siapkan query + set_text 7.40975ms, +parse 89.380875ms, +frame 980.708µs) |
