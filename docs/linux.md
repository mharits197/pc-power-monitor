# PC Power Monitor di Linux

Versi Linux ini adalah bagian dari [mharits197/pc-power-monitor](https://github.com/mharits197/pc-power-monitor).
Fitur, perhitungan, dan tampilannya sama dengan versi Windows; yang berbeda adalah sumber sensor dan integrasi desktopnya.

## Pasang

Unduh paket untuk distro kamu dari [Releases](https://github.com/mharits197/pc-power-monitor/releases/latest):

| Distro | Paket | Perintah |
|---|---|---|
| Debian / Ubuntu / Mint | `pc-power-monitor_<versi>-1_amd64.deb` | `sudo apt install ./pc-power-monitor_<versi>-1_amd64.deb` |
| Fedora / RHEL / openSUSE | `pc-power-monitor-<versi>-1.*.x86_64.rpm` | `sudo dnf install ./pc-power-monitor-<versi>-1.*.x86_64.rpm` |
| Arch / Manjaro / CachyOS | `pc-power-monitor-<versi>-1-x86_64.pkg.tar.zst` | `sudo pacman -U pc-power-monitor-<versi>-1-x86_64.pkg.tar.zst` |

Paket dibangun di Ubuntu 24.04 dan membutuhkan **glibc ≥ 2.39** (Ubuntu 24.04+, Debian 13+, Fedora 40+, Arch terkini).

Setelah terpasang, jalankan dari menu aplikasi (**PC Power Monitor**) atau terminal: `pc-power-monitor`.
Update: unduh paket versi baru dari Releases lalu jalankan perintah install yang sama;
data dan pengaturan tetap tersimpan. Cek versi terpasang dengan `pc-power-monitor --version`.

## Sensor daya

| Komponen | Sumber di Linux | Keterangan |
|---|---|---|
| CPU | RAPL (`/sys/class/powercap/intel-rapl:*/energy_uj`, domain *package*) | Intel dan AMD yang mengekspos domain package. Watt dihitung dari selisih counter energi antar sampel |
| CPU (cadangan) | hwmon `zenpower` (core + SoC) atau kanal berlabel CPU/Package | Dipakai bila RAPL tidak ada/tidak terbaca |
| CPU (estimasi) | beban CPU (`/proc/stat`) × TDP | Dipakai bila sensor tidak terbaca; status menampilkan `ESTIMASI` |
| GPU NVIDIA | `nvidia-smi --query-gpu=power.draw` | Perlu driver NVIDIA (`nvidia-utils`) |
| GPU AMD | hwmon `amdgpu` (`power1_average`/`power1_input`) | GPU Intel tidak dihitung terpisah karena sudah termasuk domain package CPU |

### Izin baca RAPL (tombol IZINKAN SENSOR)

Sejak CVE-2020-8694, counter energi RAPL hanya bisa dibaca root di kebanyakan distro.
Tanpa izin itu aplikasi tetap jalan dengan mode estimasi. Untuk data sensor asli, klik
**IZINKAN SENSOR** di tab Pantau: aplikasi meminta izin admin sekali lewat `pkexec`, lalu:

1. membuat counter RAPL bisa dibaca user biasa saat itu juga (`chmod a+r`), dan
2. memasang aturan udev `/etc/udev/rules.d/99-pc-power-monitor-rapl.rules` agar izinnya bertahan setelah reboot.

> [!WARNING]
> Membuat counter RAPL bisa dibaca semua user membuka kembali kanal samping yang
> ditutup CVE-2020-8694 (proses lain bisa menyimpulkan aktivitas CPU dari pola daya).
> Untuk PC pribadi risikonya kecil, tapi pertimbangkan di mesin multi-user.
> Cabut izinnya dengan menghapus file aturan di atas lalu reboot:
> `sudo rm /etc/udev/rules.d/99-pc-power-monitor-rapl.rules`

Cara manual tanpa tombol (setara persis dengan yang dilakukan aplikasi):

```bash
sudo tee /etc/udev/rules.d/99-pc-power-monitor-rapl.rules <<'RULE'
SUBSYSTEM=="powercap", KERNEL=="intel-rapl:*", ACTION=="add|change", RUN+="/bin/chmod a+r /sys%p/energy_uj"
RULE
sudo chmod a+r /sys/class/powercap/intel-rapl:*/energy_uj
```

## Mode gelap, interval, dan ekspor

- **Tema** Sistem/Terang/Gelap di Pengaturan; Sistem mengikuti GNOME (`gsettings`
  color-scheme), `GTK_THEME`, atau skema warna KDE. Tombol **GELAP/TERANG** di bar
  atas dan **Ctrl+D** mengganti tema seketika.
- **Interval sampel** 1/2/5 detik di Pengaturan, berlaku seketika.
- **EKSPOR CSV** di tab Riwayat menyimpan riwayat harian ke folder Downloads
  (pemisah `;`, desimal koma).
- Pintasan: **Ctrl+1** Pantau, **Ctrl+2** Riwayat, **Ctrl+3** Pengaturan, **Ctrl+D** tema.

## Tray dan autostart

- Tray memakai protokol StatusNotifierItem: tampil native di KDE Plasma, XFCE, dan
  desktop lain yang mendukung SNI. Di GNOME perlu ekstensi
  [AppIndicator and KStatusNotifierItem Support](https://extensions.gnome.org/extension/615/appindicator-support/).
  Tanpa host tray, menutup jendela akan **keluar dari aplikasi** (bukan bersembunyi),
  supaya tidak ada proses tak terlihat yang tidak bisa dibuka lagi.
- Autostart (Pengaturan) menulis `~/.config/autostart/pc-power-monitor.desktop`
  dengan argumen `--autostart`; aplikasi mulai tersembunyi di tray bila tray tersedia.
- Hanya satu instance yang berjalan; menjalankan aplikasi kedua tidak membuka jendela baru.

## Data dan konfigurasi

Data disimpan di `~/.local/share/pc-power-monitor/` (mengikuti `$XDG_DATA_HOME` bila diatur):

| File | Isi |
|---|---|
| `config.json` | Pengaturan pengguna |
| `history.jsonl` | Satu sampel per baris: `{t, w, cpu, gpu}`, disimpan 90 hari |

Cek update memakai GitHub Releases API. Update tidak dipasang otomatis di Linux
karena file aplikasi dimiliki package manager; tombol **HALAMAN RILIS** membuka halaman
rilis untuk mengunduh paket baru.

## Troubleshooting

- **Garis grafik tidak tampil** di VM atau rendering software (wgpu/llvmpipe):
  paksa renderer software tiny-skia dengan
  `WGPU_BACKEND=vulkan VK_ICD_FILENAMES=/nonexistent pc-power-monitor`.
- **Status tetap ESTIMASI**: klik **IZINKAN SENSOR**; bila tombol tidak muncul,
  sistem tidak mengekspos sensor RAPL/hwmon.
- **Tray tidak muncul di GNOME**: pasang ekstensi AppIndicator and
  KStatusNotifierItem Support.

## Uninstall

```bash
sudo apt remove pc-power-monitor        # Debian/Ubuntu
sudo dnf remove pc-power-monitor        # Fedora
sudo pacman -R pc-power-monitor         # Arch
rm -rf ~/.local/share/pc-power-monitor  # opsional: hapus data
rm -f ~/.config/autostart/pc-power-monitor.desktop
sudo rm -f /etc/udev/rules.d/99-pc-power-monitor-rapl.rules  # bila pernah IZINKAN SENSOR
```

## Build dari source

Prasyarat: Rust stable dan library sistem untuk iced/winit
(`libxkbcommon-dev`, `libwayland-dev` di Debian/Ubuntu; `libxkbcommon-devel`,
`wayland-devel` di Fedora; `libxkbcommon`, `wayland` di Arch).

```bash
git clone https://github.com/mharits197/pc-power-monitor.git
cd pc-power-monitor
cargo run                 # jalankan versi debug
cargo test                # unit test
cargo build --release     # target/release/pc-power-monitor
./packaging/build-linux-packages.sh   # rakit .deb + .rpm + .pkg.tar.zst ke dist/
```

Skrip packaging membutuhkan `dpkg-deb` untuk `.deb`, `rpmbuild` (paket `rpm`) untuk
`.rpm`, dan `zstd` + `python3` untuk `.pkg.tar.zst`; format yang tool-nya tidak ada dilewati.
