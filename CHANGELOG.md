# Changelog

Semua perubahan penting dicatat di file ini. Format mengikuti [Keep a Changelog](https://keepachangelog.com/id/1.1.0/) dan [Semantic Versioning](https://semver.org/lang/id/).

## [0.7.0] - 2027-01-01

### Added
- **Dukungan Linux**: paket `.deb`, `.rpm`, dan `.pkg.tar.zst` x86_64 dari `packaging/build-linux-packages.sh`, lengkap dengan desktop entry dan ikon. Sensor CPU dari RAPL/hwmon `zenpower` (tombol **IZINKAN SENSOR** untuk izin baca RAPL via pkexec + aturan udev), GPU NVIDIA via `nvidia-smi` dan AMD via hwmon `amdgpu`, tray StatusNotifierItem, autostart `.desktop`, data XDG. Panduan: `docs/linux.md`.
- **Mode gelap**: tema Sistem/Terang/Gelap di Pengaturan (Sistem mengikuti OS), tombol **GELAP/TERANG** di bar atas, pintasan **Ctrl+D**. Pilihan tersimpan di `config.json` (`theme`).
- **Interval sampel** 1/2/5 detik di Pengaturan (`sampleSecs`), berlaku seketika.
- **Ekspor CSV** riwayat harian dari tab Riwayat ke folder Downloads (pemisah `;`, desimal koma).
- Pintasan keyboard: **Ctrl+1** Pantau, **Ctrl+2** Riwayat, **Ctrl+3** Pengaturan, **Ctrl+D** tema.
- **Apa yang baru**: tombol kecil di Pengaturan membuka popup catatan perubahan dari `CHANGELOG.md` yang tertanam di aplikasi.
- `--help` dan `--version` di baris perintah.
- README: cara install dan uninstall lengkap untuk Linux dan Windows, screenshot terang/gelap.

### Fixed
- Sampel estimasi pertama tidak lagi melonjak (beban CPU awal dihitung dari interval startup beberapa milidetik); sampel pertama kini melaporkan beban 0.
- Bayangan panel struk dihapus: renderer software (tiny-skia) menggambarnya sebagai blok hitam dan lambat.

### Terima kasih
- [@andrizre](https://github.com/andrizre) untuk fondasi dukungan Linux dan mode gelap lewat [PR #1](https://github.com/mharits197/pc-power-monitor/pull/1), yang di-review dan dipecah menjadi PR #2 dan #4.

## [0.6.0] - 2026-12-31

### Added
- Update otomatis: tombol **PASANG UPDATE** di banner Pengaturan dan badge top bar mengunduh exe rilis baru, memverifikasi ukuran dan format PE, mengganti exe lama (`.old`), lalu menjalankan ulang aplikasi.
- `CONTRIBUTING.md`: panduan pelaporan bug, usulan fitur, development, alur pull request, dan rilis.

## [0.5.3] - 2026-12-31

### Fixed
- Autostart tidak jalan setelah exe dipindah atau diganti versi baru: entri registry `Run` yang sudah ada sekarang ditulis ulang ke path exe aktif saat aplikasi dimulai.
- Entri autostart lama (`electron.app.PC Power Monitor`, `com.harit.pcpower`) dibersihkan otomatis.

## [0.5.2] - 2026-12-30

### Changed
- Penjelasan di Pengaturan untuk **Baseline komponen (W)** dan **TDP CPU (W)**: apa artinya, cara kalibrasi baseline dengan watt meter, dan kapan TDP dipakai.

## [0.5.1] - 2026-12-30

### Added
- Deteksi TDP CPU otomatis dari nama CPU (registry `ProcessorNameString` → tabel TDP Intel/AMD + heuristik mobile/segmen). Checkbox **Deteksi TDP otomatis dari nama CPU** di Pengaturan (default aktif untuk config baru maupun lama); field TDP dikunci saat aktif, menampilkan nama CPU + TDP terdeteksi; matikan checkbox untuk override manual. Config menyimpan `tdpAuto`.
- Keterangan di Pengaturan: TDP dipakai hanya saat LHM mati; baseline = komponen non-sensor.

## [0.5.0] - 2026-12-30

### Changed
- Rewrite total ke **Rust native (iced)** — satu binary, tanpa WebView2, tanpa HTML/CSS/JS. Modul: `src/calc.rs`, `src/store.rs`, `src/sensors.rs`, `src/lhm.rs`, `src/update.rs`, `src/state.rs`, `src/platform.rs`, `src/app.rs`, `src/ui/`.
- Tampilan baru arah **"Struk Token PLN"** (alur `impeccable`): kertas struk `#F7F5EE` bertepi scallop di atas meja `#E9E6DC`, biru PLN `#0E3A8C`, merah `#D62828`, font Barlow Condensed + Share Tech Mono. Grafik biru dengan garis rata-rata merah putus-putus, dotted leader di rincian daya.
- Data tetap di `%APPDATA%\pc-power-monitor\` — `config.json` dan `history.jsonl` v0.4.0 terbaca.
- Entry autostart lama (registry Run `com.harit.pcpower` milik Tauri) dihapus otomatis saat start; autostart baru pakai `auto-launch`. Keluar dari v0.4.0 dulu sebelum jalankan v0.5.0 (single-instance pakai kunci baru).
- Grafik 24 jam di-bucket per menit (1440 bucket) dan 7 hari per jam (168 bucket), gap data putus.
- CI release tanpa Node/npm: `cargo test` + `cargo build --release`, asset `PC-Power-Monitor-<versi>.exe`.

### Added
- Cek update via GitHub Releases API: otomatis saat start dan tombol **CEK UPDATE** di tab Pengaturan; badge `UPDATE vX.Y.Z` di top bar + banner di Pengaturan; klik buka halaman rilis. Test unit perbandingan versi tanpa jaringan.

## [0.4.0] - 2026-12-30

### Added
- Bar + tombol **Pasang LHM / Nyalakan LHM** di bawah header saat LHM belum aktif (mode Auto). Klik → UAC sekali → script PowerShell elevated (`src-tauri/lhm-setup.ps1`): download & extract LHM v0.9.6 ke `C:\Tools\LibreHardwareMonitor` kalau belum ada, tulis config CPU-only + web server port 8085 + interval 2 detik + mulai di tray, daftarkan scheduled task autostart elevated, start LHM, tunggu `data.json` siap. Status berubah ke `Live · Sensor (LHM)` tanpa restart; error (UAC batal, download gagal, dll) tampil di bar.
- Command Rust `lhm_setup`, field `meta.lhmInstalled`, dan patcher config `apply_lhm_config` (key LHM lain dipertahankan).

## [0.3.0] - 2026-12-30

### Changed
- Rewrite dari Electron ke **Tauri 2** (backend Rust di `src-tauri/src/main.rs`, frontend tetap HTML/CSS/JS di `renderer/`). Exe portable 9,4 MB (sebelumnya 89,5 MB); RAM private total ~232 MB (sebelumnya ~276 MB).
- Sensor, store, kalkulasi, tray, autostart, single-instance, dan IPC sekarang di Rust. Data tetap di `%APPDATA%\pc-power-monitor\` (history & config lama terbaca).
- LHM dicek tiap sampel (tidak perlu restart app kalau LHM baru dinyalakan).
- Panduan pasang LHM bergambar: [docs/lhm-setup.md](docs/lhm-setup.md).

### Fixed
- Grafik 24 jam tidak tergambar saat sampel banyak (downsampling bikin jarak antar titik > batas gap 30 detik sehingga tiap segmen di-flush sendiri).

## [0.2.0] - 2026-12-30

### Changed
- UI dirapikan: header brand + versi, status pill (`Live · Sensor (LHM)` / `Estimasi · LHM tidak terdeteksi`), hero watt dengan rincian `CPU + GPU + Baseline`, label proyeksi biaya per jam/hari, section heading netral, grid ringkasan & form 4 kolom (2 kolom di jendela sempit), select PLN dengan chevron kustom, pesan simpan/error terpisah (aria-invalid + `role="status"`), scrollbar & selection mengikuti palet, menu aplikasi Electron dihapus.
- Input angka pakai format desimal koma Indonesia (`1444,7`), bukan titik.
- Grafik: state kosong berupa pesan, label sumbu dirapatkan di jendela sempit.

## [0.1.0] - 2026-12-29

### Added
- Monitoring daya PC realtime tiap 2 detik (CPU via LibreHardwareMonitor web server JSON, GPU via `nvidia-smi`, baseline komponen, sumber manual).
- Grafik daya 24 jam dan 7 hari (bucket per jam).
- Summary: kWh/Rp hari ini dan bulan ini, rata-rata, puncak, terendah.
- History harian (JSONL, retensi 90 hari) + tombol reset history.
- Pengaturan tarif PLN (preset 450 VA subsidi, 900 VA subsidi, 900 VA RTM, 1300–2200 VA, 3500 VA+), baseline, TDP, sumber Auto/Manual.
- Tray icon, jalan di background, opsi mulai otomatis saat Windows nyala.
- Build portable exe (`electron-builder`) dengan icon aplikasi.

### Fixed
- Konversi W·ms ke kWh pakai divisor `3.6e9` (sebelumnya 1000x terlalu tinggi).
- Grafik tidak lagi menyambung garis antar jeda sampel panjang.
- Preset tarif PLN: 1300 VA dan 2200 VA sama-sama Rp 1.444,70.
