<div align="center">

# PC Power Monitor

**Pantau daya PC secara realtime dan perkirakan biaya listriknya dalam Rupiah.**

[![Release](https://img.shields.io/github/v/release/mharits197/pc-power-monitor)](https://github.com/mharits197/pc-power-monitor/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-lightgrey)](#persyaratan)
[![Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20iced-orange)](https://github.com/iced-rs/iced)

[Download](https://github.com/mharits197/pc-power-monitor/releases/latest) ·
[Panduan LHM](docs/lhm-setup.md) ·
[Changelog](CHANGELOG.md) ·
[Laporkan bug](https://github.com/mharits197/pc-power-monitor/issues)

![Tab Pantau](docs/images/monitor.png)

</div>

PC Power Monitor adalah aplikasi desktop Windows yang ditulis dengan Rust native (iced). Aplikasi membaca daya CPU dan GPU, menambahkan perkiraan daya komponen lain, lalu mengubahnya menjadi kWh dan Rupiah berdasarkan tarif PLN. Satu file `.exe` portable, tanpa installer, tanpa WebView2, dan seluruh data tersimpan lokal.

## Daftar isi

- [Fitur](#fitur)
- [Mulai cepat](#mulai-cepat)
- [Persyaratan](#persyaratan)
- [Cara perhitungan](#cara-perhitungan)
- [Keputusan teknis](#keputusan-teknis)
- [Akurasi dan batasan](#akurasi-dan-batasan)
- [Konfigurasi](#konfigurasi)
- [Data, privasi, dan izin](#data-privasi-dan-izin)
- [Performa](#performa)
- [Troubleshooting](#troubleshooting)
- [Uninstall](#uninstall)
- [Development](#development)
- [Kontribusi](#kontribusi)
- [Lisensi](#lisensi)

## Fitur

| Fitur | Keterangan |
|---|---|
| **Monitoring realtime** | Sampel setiap 1/2/5 detik (bisa diatur) dengan rincian CPU, GPU, dan baseline komponen lain |
| **Estimasi biaya** | Proyeksi Rp/jam dan Rp/hari, serta kWh dan Rp untuk hari ini dan bulan ini |
| **Grafik** | 24 jam (rata-rata per menit) dan 7 hari (rata-rata per jam), dengan tooltip, garis rata-rata, dan jeda saat tidak ada data |
| **Riwayat harian** | kWh, biaya, rata-rata, dan puncak per hari, disimpan 90 hari, bisa **diekspor ke CSV** |
| **Mode gelap** | Tema Sistem/Terang/Gelap, tombol **GELAP/TERANG** di bar atas, pintasan **Ctrl+D** |
| **Preset tarif PLN** | 450 VA subsidi, 900 VA subsidi, 900 VA RTM, 1300–2200 VA, 3500 VA+, atau tarif kustom |
| **Setup sensor sekali klik** | Memasang dan menyalakan LibreHardwareMonitor langsung dari aplikasi |
| **Tray dan autostart** | Berjalan di background, watt live di tooltip, single instance |
| **Pintasan keyboard** | Ctrl+1 Pantau, Ctrl+2 Riwayat, Ctrl+3 Pengaturan, Ctrl+D tema |
| **Apa yang baru** | Tombol di Pengaturan membuka popup catatan perubahan (`CHANGELOG.md`) |
| **Update otomatis** | Cek otomatis saat start; tombol **PASANG UPDATE** mengunduh exe baru, mengganti file, lalu menjalankan ulang aplikasi |

| Riwayat | Pengaturan |
|---|---|
| ![Tab Riwayat](docs/images/history.png) | ![Tab Pengaturan](docs/images/settings.png) |

## Mulai cepat

1. Unduh `PC-Power-Monitor-<versi>.exe` dari [Releases](https://github.com/mharits197/pc-power-monitor/releases/latest).
2. Simpan di folder permanen, lalu jalankan. Tidak perlu instalasi (portable, satu file).
3. Jika status menampilkan `ESTIMASI · LHM TIDAK TERDETEKSI`, klik **PASANG LHM** atau **NYALAKAN LHM**, lalu setujui prompt administrator.
4. Buka tab **Pengaturan**, pilih golongan tarif PLN, lalu klik **SIMPAN**.
5. Opsional: aktifkan autostart, atur tema (Sistem/Terang/Gelap) dan interval sampel di Pengaturan.

## Persyaratan

| Komponen | Status | Kegunaan |
|---|---|---|
| Windows 10/11 x64 | Wajib | Sistem operasi yang didukung |
| [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) (LHM) | Disarankan | Daya CPU dari sensor. Perlu hak administrator dan web server di port `8085` |
| GPU NVIDIA dengan `nvidia-smi` di `PATH` | Opsional | Daya GPU. Tanpa ini, GPU dihitung 0 W |
| Koneksi internet | Opsional | Pemasangan LHM dan cek update |

Pemasangan LHM secara manual dijelaskan di [docs/lhm-setup.md](docs/lhm-setup.md).

## Cara perhitungan

| Nilai | Perhitungan |
|---|---|
| Daya total (mode Auto) | `CPU + GPU + baseline` |
| Daya total (mode Manual) | Watt tetap yang diisi pengguna |
| Daya CPU tanpa LHM | `beban CPU × TDP` |
| Energi per sampel (kWh) | `watt × Δt_ms / 3.600.000.000` |
| Biaya | `total kWh × tarif` |
| Proyeksi per jam / per hari | `watt saat ini / 1000 × tarif`, lalu `× 24` untuk per hari |

`Δt` adalah selisih waktu aktual antar sampel. Jeda lebih dari 10 detik (aplikasi ditutup atau PC sleep) tidak dihitung.

## Keputusan teknis

- **Rust native dengan iced** — satu binary, tanpa runtime web atau WebView2. Render grafik memakai canvas iced.
- **Sampling di worker thread terpisah** — UI tetap responsif; data dikirim lewat channel `mpsc`.
- **Downsampling grafik** — data 24 jam diagregasi menjadi 1440 bucket per menit dan 7 hari menjadi 168 bucket per jam, sehingga jumlah titik yang digambar konstan berapa pun panjang history.
- **Penyimpanan append-only** — sampel ditulis ke `history.jsonl`; retensi 90 hari dipangkas saat aplikasi dimuat.
- **Tanpa telemetri** — tidak ada data pemakaian yang dikirim keluar; satu-satunya koneksi eksternal adalah cek rilis GitHub dan unduhan LHM.

## Akurasi dan batasan

> [!IMPORTANT]
> Angka yang ditampilkan adalah **estimasi**, bukan pengukuran daya di stopkontak dan bukan tagihan PLN. Untuk angka aktual, gunakan watt meter atau smart plug.

- Baseline mewakili motherboard, RAM, storage, fan, dan rugi PSU. Nilainya tetap dan tidak mengikuti beban.
- Tanpa LHM, daya CPU dihitung dari beban dan TDP sehingga bisa berbeda cukup jauh dari kondisi nyata.
- GPU AMD dan Intel belum dibaca. Pada sistem multi-GPU NVIDIA, hanya GPU pertama yang dihitung.
- Monitor dan perangkat eksternal tidak termasuk, kecuali dimasukkan ke baseline.
- Proyeksi Rp/hari mengasumsikan daya saat ini bertahan 24 jam.
- Preset tarif tertanam di aplikasi. Cocokkan dengan tarif PLN yang berlaku.

**Kalibrasi baseline** (jika punya watt meter), lakukan saat PC idle:

```text
baseline = watt di stopkontak − watt CPU − watt GPU
```

## Konfigurasi

| Pengaturan | Default | Rentang | Keterangan |
|---|---|---|---|
| Tarif (Rp/kWh) | `1444,7` | > 0 | Preset PLN atau nilai kustom |
| Baseline komponen (W) | `50` | 0–1000 | Daya yang tidak terukur sensor |
| TDP CPU (W) | Otomatis (`65` jika CPU tidak dikenali) | 1–500 | Hanya dipakai saat LHM tidak aktif |
| Mode | Auto | Auto / Manual | Sensor dan estimasi, atau watt tetap |
| Watt manual (W) | `200` | 0–5000 | Hanya untuk mode Manual |
| Tema | Sistem | Sistem / Terang / Gelap | Mengikuti OS atau dikunci manual |
| Interval sampel | 2 detik | 1 / 2 / 5 detik | Lebih rapat = grafik lebih halus, file history lebih besar |
| Autostart | Nonaktif | – | Mulai tersembunyi di tray saat login |

## Data, privasi, dan izin

Data disimpan di `%APPDATA%\pc-power-monitor\`:

| File | Isi |
|---|---|
| `config.json` | Pengaturan pengguna |
| `history.jsonl` | Satu sampel per baris: `{t, w, cpu, gpu}` |

Data pemakaian tidak diunggah. Koneksi jaringan yang dilakukan:

| Tujuan | Kapan |
|---|---|
| `127.0.0.1:8085` (lokal) | Membaca sensor LHM |
| `api.github.com` | Saat aplikasi dimulai dan saat klik **CEK UPDATE** |
| `github.com` | Mengunduh LHM saat pemasangan |

### Yang dilakukan tombol Pasang / Nyalakan LHM

Proses ini berjalan sebagai administrator ([`src/lhm-setup.ps1`](src/lhm-setup.ps1)):

1. Mengunduh LHM v0.9.6 ke `C:\Tools\LibreHardwareMonitor` jika belum ada.
2. Mendaftarkan scheduled task `LibreHardwareMonitor` yang berjalan dengan hak tertinggi saat login.
3. Jika sensor belum terbaca, menghentikan LHM, mengatur ulang konfigurasinya (web server aktif, hanya sensor CPU), lalu menjalankannya kembali.

> [!NOTE]
> Jika Anda memakai LHM untuk memantau sensor lain, lakukan setup [secara manual](docs/lhm-setup.md) agar konfigurasi Anda tidak berubah.

## Performa

Diukur pada i5-10400F (12 thread), RAM 24 GB, Windows 11, sumber sensor LHM, aplikasi di background:

| Metrik | Nilai |
|---|---|
| CPU | ~0,25% total (~0,16% saat di tray) |
| RAM | ~154 MB working set, ~234 MB private |
| Ukuran exe | ~8,1 MB |
| Disk | ~2,1 MB/hari jika aktif nonstop, maksimal ~190 MB |

Angka di atas belum termasuk proses LHM. Cara meringankan LHM ada di [panduan langkah 7](docs/lhm-setup.md).

## Troubleshooting

| Gejala | Solusi |
|---|---|
| Status tetap `ESTIMASI` | Pastikan LHM berjalan sebagai administrator, lalu buka `http://127.0.0.1:8085/data.json` dan cari `CPU Package` |
| `CPU Package` tidak muncul | Pastikan LHM dijalankan sebagai administrator, lalu restart LHM |
| GPU menampilkan `0 W` | Jalankan `nvidia-smi` di terminal untuk memastikan perintahnya tersedia |
| Jendela hilang setelah ditutup | Aplikasi masih berjalan di tray. Klik ikonnya, atau pilih **Keluar** untuk menutup |
| Autostart tidak jalan setelah exe dipindah | Matikan lalu aktifkan kembali autostart di Pengaturan |

## Uninstall

1. Matikan autostart di **Pengaturan**.
2. Pilih **Keluar** dari menu tray, lalu hapus file `.exe`.
3. Opsional, hapus data: `%APPDATA%\pc-power-monitor\`.
4. Jika LHM dipasang lewat aplikasi dan tidak dipakai lagi, tutup LHM, jalankan perintah berikut di terminal administrator, lalu hapus `C:\Tools\LibreHardwareMonitor`:

```powershell
schtasks /Delete /TN LibreHardwareMonitor /F
```

## Development

**Prasyarat:** Windows, [Rust stable](https://rustup.rs/) (edition 2021), dan MSVC Build Tools.

```bash
git clone https://github.com/mharits197/pc-power-monitor.git
cd pc-power-monitor

cargo run                 # jalankan versi debug
cargo test                # unit test
cargo build --release     # target/release/pc-power-monitor.exe
```

### Struktur project

```text
src/
├── main.rs          # entry point, window, single instance
├── app.rs           # state UI, update, view, worker thread
├── state.rs         # state inti: config dan sampel
├── sensors.rs       # LHM, nvidia-smi, beban CPU, deteksi TDP
├── calc.rs          # kWh, biaya, agregasi, format angka
├── store.rs         # persistensi JSON/JSONL, retensi
├── lhm.rs           # instalasi dan konfigurasi LHM
├── lhm-setup.ps1    # script setup dengan hak administrator
├── platform.rs      # tray, autostart, integrasi Windows
├── update.rs        # cek rilis GitHub
└── ui/              # tema, grafik canvas, elemen dekoratif
```

Token desain antarmuka didokumentasikan di [DESIGN.md](DESIGN.md).

### Rilis

Push tag `v*` memicu [workflow Release](.github/workflows/release.yml): memeriksa kecocokan tag dengan versi di `Cargo.toml`, menjalankan test, membangun exe, lalu membuat GitHub Release. Tag dengan akhiran (mis. `v1.0.0-beta.1`) ditandai sebagai pre-release.

```bash
# setelah menaikkan versi di Cargo.toml dan memperbarui CHANGELOG.md
git tag vX.Y.Z
git push origin vX.Y.Z
```

## Kontribusi

Issue dan pull request terbuka untuk siapa saja. Panduan lengkap pelaporan bug, usulan fitur, alur pull request, dan proses rilis tersedia di [CONTRIBUTING.md](CONTRIBUTING.md).

Ringkasan:

1. Untuk perubahan besar, buka [issue](https://github.com/mharits197/pc-power-monitor/issues) lebih dulu.
2. Fork, lalu buat branch dari `master`.
3. Pastikan `cargo test` lulus.
4. Buka pull request dengan penjelasan perubahan. Sertakan screenshot jika mengubah UI.

## Kredit

- [iced](https://github.com/iced-rs/iced) untuk GUI
- [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) untuk pembacaan sensor
- Font [Barlow Condensed](https://fonts.google.com/specimen/Barlow+Condensed) dan [Share Tech Mono](https://fonts.google.com/specimen/Share+Tech+Mono) (SIL Open Font License)

## Lisensi

Dirilis di bawah [MIT License](LICENSE).
