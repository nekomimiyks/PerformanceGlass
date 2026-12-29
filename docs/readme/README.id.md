# Performance Glass – Pemantau Kinerja PC

[日本語](../../README.md) · [English](README.en.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · **Bahasa Indonesia**

Pemantau kinerja desktop ringan untuk Windows 10 dan 11 (x64). Satu grafik menampilkan aktivitas CPU, memori, disk, Ethernet, Wi-Fi, dan GPU dengan pembaruan sekitar sekali per detik.

Pilih riwayat 1, 10, atau 60 menit, atau 6 atau 12 jam. Lihat kecepatan CPU, penggunaan memori, baca dan tulis disk, lalu lintas jaringan, memori GPU khusus, dan suhu yang tersedia. Aplikasi mengikuti skala, tema, dan bahasa Windows. Bahasa antarmuka juga dapat dipilih secara manual.

Gunakan menu klik kanan untuk menampilkan ikon hanya di baki sistem tanpa menyembunyikan grafik. Pengaturan tetap tersimpan setelah aplikasi dimulai ulang.

Buka Tentang untuk memberi nilai di Microsoft Store, mengusulkan fitur, atau melaporkan bug di GitHub.

0.1.28 — Nama aplikasi menjelaskan fungsinya dalam bahasa Anda. Versi GitHub hanya membuat pintasan desktop saat pertama kali diinstal.

## Unduh

Jalankan `PerformanceGlass-v*-Windows-x64-Setup.exe` versi terbaru. Setelah penginstalan, pilih **Ya** untuk menjalankan aplikasi atau **Tidak** untuk keluar. Pengaturan versi ZIP tetap tersedia untuk akun Windows yang sama. Penginstal GitHub tidak bertanda tangan digital.

[GitHub Releases](https://github.com/nekomimiyks/PerformanceGlass/releases/latest) · [Microsoft Store](https://apps.microsoft.com/detail/9PJ34ZZHSD01)

Versi GitHub hanya membuat pintasan desktop saat pertama kali diinstal. Di edisi GitHub, pemeriksaan pembaruan otomatis dapat diaktifkan dari menu klik kanan dan nonaktif secara bawaan. Pilih **Perbarui** untuk mengunduh, memverifikasi, dan menjalankan penginstal.

Suhu CPU ditampilkan jika aplikasi dapat membaca penyedia WMI lokal kompatibel yang sedang berjalan dengan izin saat ini. Asisten suhu CPU di edisi GitHub nonaktif secara bawaan. Aplikasi hanya menawarkan pemasangan PawnIO atau meminta akses administrator saat asisten diaktifkan secara manual.

## Tangkapan layar

Tangkapan layar menggunakan data contoh.

### Normal (Gelap)

![Normal (Gelap)](../images/id/normal.png)

### Normal (Terang)

![Normal (Terang)](../images/id/normal-light.png)

### Grafik saja (Gelap)

![Grafik saja (Gelap)](../images/id/graph-only.png)

### Grafik saja (Terang)

![Grafik saja (Terang)](../images/id/graph-only-light.png)

## Cadangkan dan pulihkan pengaturan

Klik kanan dan pilih **Cadangkan pengaturan** untuk menyimpan berkas `.pgbackup`. Pilih **Pulihkan pengaturan**, buka berkas, lalu konfirmasi untuk menerapkan pengaturan tampilan. Cadangan tidak mencakup riwayat pengukuran, startup Windows, atau pilihan akses administrator.

## Kontrol

- Klik dua kali grafik atau tekan `F11` untuk mengalihkan bingkai tanpa mengubah ukuran dan posisi grafik.
- Tarik tepi atau sudut untuk mengubah ukuran. Mode grafik saja dapat diperkecil hingga 280 × 60 piksel fisik.
- Arahkan kursor ke grafik untuk melihat nilai. Klik kanan atau tekan `F10` untuk pengaturan riwayat, bahasa, grafik bilah tugas, dan baki sistem. Mode baki sistem secara bawaan nonaktif.

Pilih “Tentang aplikasi ini” dari menu klik kanan untuk melihat versi yang sedang berjalan dan tautan ke aplikasi penerbit di GitHub dan Microsoft Store.

Saat aplikasi dimulai, termasuk ketika masuk ke Windows, grafik ditampilkan pada posisi dan ukuran yang tersimpan.

Edisi Microsoft Store dapat dimulai ulang secara otomatis setelah pembaruan yang menutup aplikasi saat sedang berjalan.

[Kebijakan privasi (bahasa Jepang)](../privacy.md) · [Lisensi MIT](../../LICENSE) · [Pemberitahuan pihak ketiga](../../THIRD_PARTY_NOTICES.txt)
