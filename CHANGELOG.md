# Changelog

Semua perubahan penting pada crate `persis-times` dicatat di sini.
Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/), versi mengikuti [SemVer](https://semver.org/lang/id/).

## [Unreleased]

## [0.2.0] - 2026-12-05

Perilaku bawaan **tidak berubah** (tetap identik dengan Dart `persis_times` 1.0.47; uji paritas tetap lolos).
Ditambahkan opsi koreksi opt-in, sama dengan versi TypeScript `@persislabs/persis-times` 0.2.0 dan 0.3.0
([falak-libs#21](https://github.com/PersisLabs/falak-libs/issues/21),
[falak-libs#22](https://github.com/PersisLabs/falak-libs/issues/22)).

### Ditambahkan

- `DynamicalTime::set_model(DeltaTModel::Koreksi)`: ΔT memakai koefisien Espenak–Meeus NASA yang benar dan observasi
  IERS 1973–2027 (disambung bertahap ke polinomial sampai 2050). Berlaku global untuk seluruh library, termasuk
  kalender, hisab, dan gerhana. Versi Dart salah ketik di empat rentang (1800–1860, 1860–1900, 1900–1920,
  1986–2005), sehingga ΔT 1800–1860 bernilai hingga −70.000 detik. Inilah penyebab panjang bulan tidak wajar di
  1246–1276 H. Juga `DynamicalTime::model()`, `DynamicalTime::delta_t_koreksi(jd)`, dan enum `DeltaTModel`
  (`Persis` bawaan, `Koreksi`).
- `PrayerMethod::ISLAMIC_SOCIETY_NORTH_AMERICA_15`: ISNA dengan sudut ketetapannya, −15°/−15° (tidak masuk
  `PREDEFINED`).
- `HisabAwalBulanService::hitung_opsi(..., koreksi_true)`: bila `true`, `moon_geo.longitude_true`/`latitude_true`
  berisi nilai geometris tanpa nutasi, bukan nilai apparent. `hitung` tetap seperti Dart.
- `ArahKiblat::jarak_qiblat_spherical_rata_rata(g_lon, g_lat, radius_km)` dan konstanta `R_RATA_RATA_KM`
  (6.371,0088 km).
- `ArahKiblat::rashdul_qiblat_bulan_opsi(tahun, tm_zn, koreksi)` dan
  `QiblaService::get_rashdul_bulan_range_opsi(tahun_awal, tahun_akhir, tm_zn, koreksi)`: rashdul kiblat Bulan pada
  kulminasi atas. Versi Dart (bawaan, tidak berubah) menghitung `jdTransit` 0,5 hari terlalu awal, sehingga waktu
  dan deklinasinya milik kulminasi bawah (sudut waktu Bulan di Makkah ±180°).
- `tests/koreksi.rs`: cermin `test/koreksi.test.ts` versi TypeScript.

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

[Unreleased]: https://github.com/PersisLabs/persis-times-rust/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/PersisLabs/persis-times-rust/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/PersisLabs/persis-times-rust/releases/tag/v0.1.0
