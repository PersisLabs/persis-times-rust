# Changelog

Semua perubahan penting pada crate `persis-times` dicatat di sini.
Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/), versi mengikuti [SemVer](https://semver.org/lang/id/).

## [Unreleased]

## [0.1.0] - 2026-12-03

Rilis pertama. Port Rust 1:1 dari library Dart [`persis_times`](https://pub.dev/packages/persis_times)
v1.0.47, mesin hisab aplikasi PERSIS TIMES (Dewan Hisab dan Rukyat PP Persatuan Islam), lewat port Go, Java,
TypeScript, dan PHP.

### Ditambahkan

- **Posisi benda langit**: Matahari VSOP87D dan Bulan ELPMPP02 (38.326 suku), nutasi & obliquity, ΔT, juga versi
  Meeus (`SunCalculator`, `MoonCalculator`, `NutationCalculator`). `SunService` dan `MoonService` untuk ringkasan
  efemeris.
- **Waktu salat** (`SalatService`): 9 metode bawaan + `PrayerMethod::custom()`, ihtiyath per waktu, jadwal harian dan
  rentang tanggal, status lintang tinggi. API bertipe `Ihtiyath`, `TanggalSipil`, `waktu_salat_harian_tanggal`,
  `jadwal_salat(...) -> Vec<SalatHarian>`, dan `SalatDailyResult::as_map()`.
- **Kiblat** (`QiblaService`, `ArahKiblat`): arah bola, ellipsoid, dan Vincenty, jarak, bayangan kiblat harian,
  rashdul kiblat dan antipoda Ka'bah.
- **Kalender Hijriah** (`CalendarService`): kriteria MABIMS, Wujudul Hilal, Ummul Qura, dan Turki/KHGT, konversi dua
  arah, kalender aritmetik (`JulianDay::jd_ke_hijriah` → `TanggalHijriah`), hari pasaran.
- **Hisab awal bulan** (`HisabAwalBulanService`): ijtimak, ghurub, data hilal toposentris/geosentris, status kriteria;
  **peta visibilitas hilal** (`PetaVisibilitasService`).
- **Gerhana** (`LunarEclipseService`, `SolarEclipseService`): elemen Besselian, gerhana global dan lokal, daftar
  gerhana per rentang tahun Hijriah.
- **Rumus tingkat aplikasi**: kriteria Odeh, Yallop, Maunder, Bruin, SAAO, MABIMS, Turki/KHGT, peta zona visibilitas,
  model Kastner, jarak Vincenty, hari raya & `RamadanHelper`, fase Bulan setahun.
- Tanpa dependency runtime dan tanpa `unsafe`. Tabel koefisien VSOP87D/ELPMPP02 di-embed (`include_bytes!`) dalam
  format biner ringkas, dimuat malas sekali per proses dan aman lintas thread.
- Fitur opsional `serde`: `Serialize`/`Deserialize` untuk model hasil dengan nama field sama dengan Dart.
- README dengan 7 contoh siap jalan beserta output aslinya (identik dengan versi TypeScript, PHP, Java, dan Go);
  contoh ini ikut dijalankan dan dicocokkan di CI (`./scripts/readme-examples.py --check`).

### Akurasi

Diuji paritas terhadap package Dart asli dengan 16.073 kasus dari
[persis-times-fixtures](https://github.com/PersisLabs/persis-times-fixtures) v1.0.47 (base, astro, meeus, salat,
hisab, gerhana Bulan, gerhana Matahari, extras); hasilnya identik dalam toleransi relatif 1e-9. CI menjalankan uji
paritas dengan Rust 1.85 dan stable di Linux amd64, Linux arm64, dan macOS. Kejanggalan perilaku versi Dart sengaja
dipertahankan demi paritas dan ditandai `// CATATAN:` di kode sumber.

### Catatan

- Untuk gerhana Matahari non-sentral, nilai `lebar` jalur bisa sangat besar dan tak bermakna (bayangan tidak mengenai
  Bumi); perlakukan nilai di atas ±1e5 km sebagai tidak terdefinisi.

[Unreleased]: https://github.com/PersisLabs/persis-times-rust/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/PersisLabs/persis-times-rust/releases/tag/v0.1.0
