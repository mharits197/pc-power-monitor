<div align="center">

# PC Power Monitor

**Pantau daya PC secara realtime dan perkirakan biaya listriknya dalam Rupiah.**

[![Release](https://img.shields.io/github/v/release/mharits197/pc-power-monitor)](https://github.com/mharits197/pc-power-monitor/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/mharits197/pc-power-monitor/total)](https://github.com/mharits197/pc-power-monitor/releases)
[![Downloads latest](https://img.shields.io/github/downloads/mharits197/pc-power-monitor/latest/total)](https://github.com/mharits197/pc-power-monitor/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20x64-lightgrey)](#persyaratan)
[![Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20iced-orange)](https://github.com/iced-rs/iced)

[Download](https://github.com/mharits197/pc-power-monitor/releases/latest) ·
[Panduan Linux](docs/linux.md) ·
[Panduan LHM](docs/lhm-setup.md) ·
[Changelog](CHANGELOG.md)

| Terang | Gelap |
|---|---|
| ![Tab Pantau mode terang](docs/images/linux-light.png) | ![Tab Pantau mode gelap](docs/images/linux-dark.png) |

</div>

PC Power Monitor adalah aplikasi desktop **Windows dan Linux** yang ditulis dengan Rust native (iced). Aplikasi membaca daya CPU dan GPU, menambahkan perkiraan daya komponen lain, lalu mengubahnya menjadi kWh dan Rupiah berdasarkan tarif PLN. Tanpa WebView, tanpa telemetri, dan seluruh data tersimpan lokal.


## Daftar isi

- [Fitur](#fitur)
- [Install](#install)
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
| **Setup sensor sekali klik** | Windows: memasang LibreHardwareMonitor dari aplikasi. Linux: tombol **IZINKAN SENSOR** untuk izin baca RAPL |
| **Tray dan autostart** | Berjalan di background, watt live di tooltip, single instance |
| **Pintasan keyboard** | Ctrl+1 Pantau, Ctrl+2 Riwayat, Ctrl+3 Pengaturan, Ctrl+D tema |
| **Apa yang baru** | Tombol di Pengaturan membuka popup catatan perubahan (`CHANGELOG.md`) |
| **Update** | Cek otomatis saat start. Windows: **PASANG UPDATE** mengganti exe. Linux: membuka halaman rilis (update lewat package manager) |

| Riwayat | Pengaturan |
|---|---|
| ![Tab Riwayat](docs/images/history.png) | ![Tab Pengaturan](docs/images/settings.png) |

## Install

### Linux

Unduh paket untuk distro kamu dari [Releases](https://github.com/mharits197/pc-power-monitor/releases/latest), lalu pasang:

| Distro | Paket | Perintah install |
|---|---|---|
| Debian / Ubuntu / Mint | `pc-power-monitor_<versi>-1_amd64.deb` | `sudo apt install ./pc-power-monitor_<versi>-1_amd64.deb` |
| Fedora / RHEL / openSUSE | `pc-power-monitor-<versi>-1.x86_64.rpm` | `sudo dnf install ./pc-power-monitor-<versi>-1.x86_64.rpm` |
| Arch / Manjaro / CachyOS | `pc-power-monitor-<versi>-1-x86_64.pkg.tar.zst` | `sudo pacman -U pc-power-monitor-<versi>-1-x86_64.pkg.tar.zst` |

Paket membutuhkan **glibc ≥ 2.39** (Ubuntu 24.04+, Debian 13+, Fedora 40+, Arch terkini). Setelah terpasang, jalankan dari menu aplikasi (**PC Power Monitor**) atau terminal:

```bash
pc-power-monitor            # jalankan aplikasi
pc-power-monitor --version  # cek versi
pc-power-monitor --help     # bantuan
```

Update di Linux: unduh paket versi baru dari Releases lalu jalankan perintah install yang sama; data dan pengaturanmu tetap tersimpan.

### Windows

1. Unduh `PC-Power-Monitor-<versi>.exe` dari [Releases](https://github.com/mharits197/pc-power-monitor/releases/latest).
2. Simpan di folder permanen, lalu jalankan. Tidak perlu instalasi (portable, satu file).

> [!NOTE]
> Exe belum ditandatangani secara digital (code signing), jadi Windows Defender SmartScreen bisa menampilkan **"Windows protected your PC"** saat pertama kali dijalankan. Klik **More info → Run anyway**. Ini normal untuk aplikasi open source tanpa sertifikat code signing; exe dibangun otomatis oleh GitHub Actions dari source di repo ini pada tag rilis.

## Mulai cepat

1. Jalankan aplikasi. Jika status menampilkan `ESTIMASI`, sensor CPU belum terbaca dan watt masih perkiraan beban × TDP.
2. **Windows:** klik **PASANG LHM** atau **NYALAKAN LHM**, lalu setujui prompt administrator. **Linux:** klik **IZINKAN SENSOR**, lalu setujui prompt admin (sekali saja; izinnya bertahan lewat aturan udev).
3. Buka tab **Pengaturan**, pilih golongan tarif PLN, lalu klik **SIMPAN**.
4. Opsional: aktifkan autostart, atur tema (Sistem/Terang/Gelap) dan interval sampel di Pengaturan.

## Persyaratan

| Komponen | Windows | Linux |
|---|---|---|
| Sistem operasi | Windows 10/11 x64 | Distro x86_64 glibc ≥ 2.39 |
| Sensor daya CPU | [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) (disarankan, hak administrator, web server port `8085`) | RAPL (`/sys/class/powercap`) atau hwmon `zenpower`; izin baca diatur tombol **IZINKAN SENSOR** |
| GPU NVIDIA | `nvidia-smi` di `PATH` (opsional) | `nvidia-smi` dari driver NVIDIA (opsional) |
| GPU AMD | Belum dibaca | hwmon `amdgpu` (otomatis bila ada) |
| Tray | Bawaan Windows | StatusNotifierItem: KDE native, GNOME perlu ekstensi AppIndicator |
| Koneksi internet | Opsional (pemasangan LHM, cek update) | Opsional (cek update) |

Pemasangan LHM manual: [docs/lhm-setup.md](docs/lhm-setup.md). Detail Linux (sensor, tray, izin RAPL, keamanan): [docs/linux.md](docs/linux.md).

## Cara perhitungan

| Nilai | Perhitungan |
|---|---|
| Daya total (mode Auto) | `CPU + GPU + baseline` |
| Daya total (mode Manual) | Watt tetap yang diisi pengguna |
| Daya CPU tanpa sensor | `beban CPU × TDP` |
| Energi per sampel (kWh) | `watt × Δt_ms / 3.600.000.000` |
| Biaya | `total kWh × tarif` |
| Proyeksi per jam / per hari | `watt saat ini / 1000 × tarif`, lalu `× 24` untuk per hari |

`Δt` adalah selisih waktu aktual antar sampel. Jeda lebih dari 10 detik (aplikasi ditutup atau PC sleep) tidak dihitung.

## Keputusan teknis

- **Rust native dengan iced** — satu binary, tanpa runtime web atau WebView2. Render grafik memakai canvas iced.
- **Sampling di worker thread terpisah** — UI tetap responsif; data dikirim lewat channel `mpsc`.
- **Downsampling grafik** — data 24 jam diagregasi menjadi 1440 bucket per menit dan 7 hari menjadi 168 bucket per jam, sehingga jumlah titik yang digambar konstan berapa pun panjang history.
- **Penyimpanan append-only** — sampel ditulis ke `history.jsonl`; retensi 90 hari dipangkas saat aplikasi dimuat.
- **Tema palet semantik** — satu palet terang dan satu palet gelap ("struk" tetap struk di malam hari); mode Sistem mengikuti OS.
- **Tanpa telemetri** — tidak ada data pemakaian yang dikirim keluar; koneksi eksternal hanya cek rilis GitHub dan unduhan LHM (Windows).

## Akurasi dan batasan

> [!IMPORTANT]
> Angka yang ditampilkan adalah **estimasi**, bukan pengukuran daya di stopkontak dan bukan tagihan PLN. Untuk angka aktual, gunakan watt meter atau smart plug.

- Baseline mewakili motherboard, RAM, storage, fan, dan rugi PSU. Nilainya tetap dan tidak mengikuti beban.
- Tanpa sensor, daya CPU dihitung dari beban dan TDP sehingga bisa berbeda cukup jauh dari kondisi nyata.
- GPU Intel tidak dihitung terpisah (sudah termasuk domain package CPU). Pada sistem multi-GPU, hanya GPU pertama yang dihitung.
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
| TDP CPU (W) | Otomatis (`65` jika CPU tidak dikenali) | 1–500 | Hanya dipakai saat sensor tidak aktif |
| Mode | Auto | Auto / Manual | Sensor dan estimasi, atau watt tetap |
| Watt manual (W) | `200` | 0–5000 | Hanya untuk mode Manual |
| Tema | Sistem | Sistem / Terang / Gelap | Mengikuti OS atau dikunci manual |
| Interval sampel | 2 detik | 1 / 2 / 5 detik | Lebih rapat = grafik lebih halus, file history lebih besar |
| Autostart | Nonaktif | – | Mulai tersembunyi di tray saat login |

## Data, privasi, dan izin

Data disimpan lokal:

| Platform | Folder data |
|---|---|
| Windows | `%APPDATA%\pc-power-monitor\` |
| Linux | `~/.local/share/pc-power-monitor/` (mengikuti `$XDG_DATA_HOME`) |

| File | Isi |
|---|---|
| `config.json` | Pengaturan pengguna |
| `history.jsonl` | Satu sampel per baris: `{t, w, cpu, gpu}` |

Data pemakaian tidak diunggah. Koneksi jaringan yang dilakukan:

| Tujuan | Kapan |
|---|---|
| `127.0.0.1:8085` (lokal, Windows) | Membaca sensor LHM |
| `api.github.com` | Saat aplikasi dimulai dan saat klik **CEK UPDATE** |
| `github.com` | Mengunduh LHM saat pemasangan (Windows) |

### Yang dilakukan tombol Pasang / Nyalakan LHM (Windows)

Proses ini berjalan sebagai administrator ([`src/lhm-setup.ps1`](src/lhm-setup.ps1)):

1. Mengunduh LHM v0.9.6 ke `C:\Tools\LibreHardwareMonitor` jika belum ada.
2. Mendaftarkan scheduled task `LibreHardwareMonitor` yang berjalan dengan hak tertinggi saat login.
3. Jika sensor belum terbaca, menghentikan LHM, mengatur ulang konfigurasinya (web server aktif, hanya sensor CPU), lalu menjalankannya kembali.

> [!NOTE]
> Jika Anda memakai LHM untuk memantau sensor lain, lakukan setup [secara manual](docs/lhm-setup.md) agar konfigurasi Anda tidak berubah.

### Yang dilakukan tombol Izinkan Sensor (Linux)

Counter energi RAPL hanya bisa dibaca root sejak CVE-2020-8694. Tombol ini meminta izin admin sekali lewat `pkexec`, membuat counter bisa dibaca user biasa, dan memasang aturan udev `/etc/udev/rules.d/99-pc-power-monitor-rapl.rules` agar izinnya bertahan setelah reboot. Catatan keamanan dan cara mencabutnya ada di [docs/linux.md](docs/linux.md).

## Performa

Diukur pada i5-10400F (12 thread), RAM 24 GB, Windows 11, sumber sensor LHM, aplikasi di background:

| Metrik | Nilai |
|---|---|
| CPU | ~0,25% total (~0,16% saat di tray) |
| RAM | ~154 MB working set, ~234 MB private |
| Ukuran exe | ~8,1 MB |
| Disk | ~2,1 MB/hari jika aktif nonstop (interval 2 detik), maksimal ~190 MB |

Angka di atas belum termasuk proses LHM. Cara meringankan LHM ada di [panduan langkah 7](docs/lhm-setup.md).

## Troubleshooting

| Gejala | Solusi |
|---|---|
| Windows Defender SmartScreen muncul saat pertama jalan | Exe belum di-code-sign. Klik **More info → Run anyway**; unduh hanya dari halaman Releases repo ini |
| Status tetap `ESTIMASI` (Windows) | Pastikan LHM berjalan sebagai administrator, lalu buka `http://127.0.0.1:8085/data.json` dan cari `CPU Package` |
| `CPU Package` tidak muncul | Pastikan LHM dijalankan sebagai administrator, lalu restart LHM |
| Status tetap `ESTIMASI` (Linux) | Klik **IZINKAN SENSOR** dan setujui prompt admin. Jika tombol tidak muncul, CPU/sistem tidak mengekspos sensor RAPL/hwmon |
| GPU menampilkan `0 W` | Jalankan `nvidia-smi` di terminal untuk memastikan perintahnya tersedia (NVIDIA). GPU AMD terbaca otomatis lewat hwmon di Linux |
| Jendela hilang setelah ditutup | Aplikasi masih berjalan di tray. Klik ikonnya, atau pilih **Keluar** untuk menutup. Di GNOME tanpa ekstensi AppIndicator tidak ada tray, jadi menutup jendela akan keluar dari aplikasi |
| Autostart tidak jalan setelah exe dipindah | Matikan lalu aktifkan kembali autostart di Pengaturan |
| Garis grafik tidak tampil (Linux, VM/rendering software) | Paksa renderer software: `WGPU_BACKEND=vulkan VK_ICD_FILENAMES=/nonexistent pc-power-monitor` |

## Uninstall

### Linux

```bash
sudo apt remove pc-power-monitor        # Debian/Ubuntu/Mint
sudo dnf remove pc-power-monitor        # Fedora/RHEL/openSUSE
sudo pacman -R pc-power-monitor         # Arch/Manjaro/CachyOS
```

Opsional, hapus data dan sisa integrasi:

```bash
rm -rf ~/.local/share/pc-power-monitor                  # config + history
rm -f ~/.config/autostart/pc-power-monitor.desktop      # autostart
sudo rm -f /etc/udev/rules.d/99-pc-power-monitor-rapl.rules  # izin RAPL, bila pernah IZINKAN SENSOR
```

### Windows

1. Matikan autostart di **Pengaturan**.
2. Pilih **Keluar** dari menu tray, lalu hapus file `.exe`.
3. Opsional, hapus data: `%APPDATA%\pc-power-monitor\`.
4. Jika LHM dipasang lewat aplikasi dan tidak dipakai lagi, tutup LHM, jalankan perintah berikut di terminal administrator, lalu hapus `C:\Tools\LibreHardwareMonitor`:

```powershell
schtasks /Delete /TN LibreHardwareMonitor /F
```

## Development

**Prasyarat:** [Rust stable](https://rustup.rs/) (edition 2021). Windows: MSVC Build Tools. Linux: `libxkbcommon-dev` dan `libwayland-dev` (Debian/Ubuntu) atau padanannya.

```bash
git clone https://github.com/mharits197/pc-power-monitor.git
cd pc-power-monitor

cargo run                 # jalankan versi debug
cargo test                # unit test
cargo build --release     # target/release/pc-power-monitor(.exe)
```

Paket Linux (`.deb` + `.rpm` + `.pkg.tar.zst` ke `dist/`):

```bash
./packaging/build-linux-packages.sh
```

Skrip membutuhkan `dpkg-deb` untuk `.deb`, `rpmbuild` (paket `rpm`) untuk `.rpm`, dan `zstd` untuk `.pkg.tar.zst`; format yang tool-nya tidak ada dilewati.

### Struktur project

```text
src/
├── main.rs          # entry point, window, single instance, --help/--version
├── app.rs           # state UI, update, view, worker thread
├── state.rs         # state inti: config dan sampel
├── sensors.rs       # LHM/RAPL/hwmon, nvidia-smi/AMD, beban CPU, deteksi TDP
├── calc.rs          # kWh, biaya, agregasi, CSV, format angka
├── store.rs         # persistensi JSON/JSONL, retensi
├── lhm.rs           # setup sensor sekali klik (LHM di Windows, izin RAPL di Linux)
├── lhm-setup.ps1    # script setup LHM dengan hak administrator
├── platform.rs      # tray, autostart, tema sistem, integrasi OS
├── update.rs        # cek rilis GitHub
└── ui/              # palet terang/gelap, grafik canvas, elemen dekoratif
packaging/
├── build-linux-packages.sh   # rakit .deb/.rpm/.pkg.tar.zst
└── linux/                    # desktop entry
```

Token desain antarmuka didokumentasikan di [DESIGN.md](DESIGN.md).

### Rilis

Naikkan versi di `Cargo.toml`, perbarui [CHANGELOG.md](CHANGELOG.md), lalu tag:

```bash
git tag vX.Y.Z
git push origin vX.Y.Z
```

Push tag `v*` memicu [workflow Release](.github/workflows/release.yml) yang membangun exe Windows dan membuat GitHub Release. Paket Linux dibangun dengan `packaging/build-linux-packages.sh` dan diunggah ke rilis tag yang sama.

## Kontribusi

Issue dan pull request terbuka untuk siapa saja. Panduan lengkap pelaporan bug, usulan fitur, alur pull request, dan proses rilis tersedia di [CONTRIBUTING.md](CONTRIBUTING.md).

Ringkasan:

1. Untuk perubahan besar, buka [issue](https://github.com/mharits197/pc-power-monitor/issues) lebih dulu.
2. Fork, lalu buat branch dari `master`.
3. Pastikan `cargo test` lulus.
4. Buka pull request dengan penjelasan perubahan. Sertakan screenshot jika mengubah UI.

## Kredit

- [iced](https://github.com/iced-rs/iced) untuk GUI
- [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) untuk pembacaan sensor di Windows
- [ksni](https://github.com/iovxw/ksni) untuk tray StatusNotifierItem di Linux
- Font [Barlow Condensed](https://fonts.google.com/specimen/Barlow+Condensed) dan [Share Tech Mono](https://fonts.google.com/specimen/Share+Tech+Mono) (SIL Open Font License)

## Lisensi

Dirilis di bawah [MIT License](LICENSE).
