# Panduan Kontribusi

Terima kasih atas minat Anda untuk berkontribusi pada PC Power Monitor. Dokumen ini menjelaskan cara melaporkan masalah, mengusulkan fitur, dan mengirimkan perubahan kode.

## Melaporkan bug

Buka [issue](https://github.com/mharits197/pc-power-monitor/issues) dengan informasi berikut:

- Versi aplikasi (terlihat di tab **Pengaturan**).
- Versi Windows dan arsitektur (x64).
- CPU dan GPU yang digunakan.
- Status sensor yang tampil (`LIVE · SENSOR (LHM)` atau `ESTIMASI · LHM TIDAK TERDETEKSI`).
- Langkah-langkah yang menyebabkan masalah muncul.
- Hasil yang diharapkan dan hasil yang terjadi.
- Screenshot atau log jika ada.

## Mengusulkan fitur

Buka issue dengan label usulan dan jelaskan:

- Masalah yang ingin diselesaikan.
- Usulan perilaku atau tampilan.
- Alternatif yang sudah dipertimbangkan.

Perubahan besar sebaiknya didiskusikan di issue terlebih dahulu sebelum kode ditulis.

## Lingkungan development

Prasyarat:

- Windows 10/11 x64
- [Rust stable](https://rustup.rs/) (edition 2021)
- MSVC Build Tools
- Git

Langkah menjalankan project:

```bash
git clone https://github.com/mharits197/pc-power-monitor.git
cd pc-power-monitor

cargo run                 # jalankan versi debug
cargo test                # unit test
cargo build --release     # target/release/pc-power-monitor.exe
```

Untuk menguji pembacaan sensor CPU secara akurat, siapkan [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) sesuai [docs/lhm-setup.md](docs/lhm-setup.md).

## Gaya kode

- Ikuti format standar `rustfmt` dan pastikan `cargo clippy` tidak menambah peringatan baru.
- Pertahankan struktur modul yang ada: UI di `src/app.rs` dan `src/ui/`, logika di `src/calc.rs`, persistensi di `src/store.rs`, sensor di `src/sensors.rs` dan `src/lhm.rs`, update di `src/update.rs`, integrasi Windows di `src/platform.rs`.
- Semua teks UI menggunakan bahasa Indonesia dengan gaya yang konsisten.
- Perubahan visual mengikuti token di [DESIGN.md](DESIGN.md).
- Test unit tidak boleh melakukan akses jaringan.

## Alur pull request

1. Fork repository dan buat branch dari `master`.
2. Buat perubahan dalam cakupan yang jelas.
3. Tambahkan atau perbarui test untuk perilaku yang berubah.
4. Pastikan `cargo test` lulus.
5. Buka pull request dengan deskripsi perubahan, alasan, dan cara pengujian.
6. Sertakan screenshot sebelum/sesudah jika mengubah UI.

Pull request sebaiknya fokus pada satu topik agar mudah ditinjau.

## Review dan kredit kontributor

Maintainer akan me-review, menguji, dan bila perlu menambah commit perbaikan di branch PR. Kredit kontributor tetap dipertahankan:

- Perbaikan dari maintainer di-push sebagai commit tambahan di atas commit kontributor (tidak menimpa atau menulis ulang author commit asli).
- PR di-merge dengan **merge commit** (atau rebase) sehingga commit asli tetap ada di `master` dan muncul di halaman Contributors.
- Jika terpaksa squash, sertakan `Co-authored-by: Nama <email>` di pesan commit.
- Pastikan email commit terhubung ke akun GitHub agar commit tertaut ke profil kontributor.

## Rilis

Rilis dibuat dari tag `vX.Y.Z`:

1. Naikkan versi di `Cargo.toml` dan `Cargo.lock`.
2. Perbarui `CHANGELOG.md`.
3. Commit, lalu buat dan push tag:

```bash
git tag vX.Y.Z
git push origin vX.Y.Z
```

Workflow [Release](.github/workflows/release.yml) akan memeriksa kecocokan tag dengan versi di `Cargo.toml`, menjalankan test, membangun exe Windows dan paket Linux (`.deb`, `.rpm`, `.pkg.tar.zst`), lalu membuat GitHub Release. Tag dengan akhiran (misalnya `v1.0.0-beta.1`) ditandai sebagai pre-release.

## Lisensi

Dengan berkontribusi, Anda menyetujui bahwa kontribusi Anda dirilis di bawah [MIT License](LICENSE).
