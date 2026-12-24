# Uji rusak (mutation test)

Pada 24 Des 2026 uji rusak membuat laptop (RAM 8 GB) restart dua kali. Mutasi
`range.start <= start` menjadi `range.start < start` di `uncolored`
(`crates/kilat-editor/src/highlighter.rs`) membuat infinite loop yang terus
menambah `Vec`, sampai satu proses tes memakai 33 GB.

Setiap skrip uji rusak wajib:

- Tidak memuat mutasi di atas, atau mutasi lain yang membuat loop tidak maju.
- Mengerjakan satu salinan repo saja, tidak paralel.
- Memakai timeout 60 detik per `cargo test`. Kompilasi dijalankan lebih dulu
  dengan `cargo test --no-run`, di luar timeout itu.
- Menjalankan tes dengan `start_new_session=True` dan mematikan seluruh process
  group dengan `os.killpg` saat timeout. `subprocess.run(timeout=...)` hanya
  mematikan `cargo`; proses tesnya tetap berjalan.
- Memantau memori (RSS) proses tes tiap detik dan mematikan process group kalau
  lewat 2 GB. Jangan mengandalkan `ulimit -v` di macOS.

Skrip uji rusak lama yang dipulihkan dari transkrip harus disesuaikan dengan
aturan ini sebelum dijalankan.
