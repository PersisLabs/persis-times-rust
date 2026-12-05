# persis-times (Rust)

[![crates.io](https://img.shields.io/crates/v/persis-times.svg)](https://crates.io/crates/persis-times)
[![docs.rs](https://img.shields.io/docsrs/persis-times)](https://docs.rs/persis-times)
[![CI](https://github.com/PersisLabs/persis-times-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/PersisLabs/persis-times-rust/actions/workflows/ci.yml)

Port Rust dari library Dart [`persis_times`](https://pub.dev/packages/persis_times) **v1.0.47**, yaitu mesin hisab
aplikasi **PERSIS TIMES** (Dewan Hisab dan Rukyat PP Persatuan Islam). Backend Rust (server, CLI, WebAssembly, atau
embedded) bisa memakai **rumus yang sama persis** dengan aplikasi Android/iOS Flutter-nya:

- Posisi Matahari **VSOP87D** & Bulan **ELPMPP02** (38.326 suku koreksi), juga versi **Meeus**
- **Waktu salat** (9 metode bawaan + kustom, ihtiyath, status lintang tinggi)
- **Arah kiblat** (bola, ellipsoid, Vincenty), bayangan kiblat harian, **rashdul kiblat** & antipoda Ka'bah
- **Kalender Hijriah**: MABIMS, Wujudul Hilal, Ummul Qura, Turki/KHGT, juga kalender aritmetik
- **Hisab awal bulan** & data hilal, **peta visibilitas hilal**
- **Gerhana Bulan & Matahari**: elemen Besselian, global & lokal, daftar per rentang tahun Hijriah
- Rumus tingkat aplikasi: kriteria Odeh, Yallop, Maunder, Bruin, SAAO, MABIMS, KHGT, peta zona visibilitas,
  model Kastner, jarak Vincenty, hari raya & Ramadan, fase Bulan

Tanpa dependency runtime dan tanpa `unsafe`. Tabel koefisien di-embed ke dalam binary. `serde` tersedia sebagai fitur
opsional.

Port bahasa lain:

- JavaScript/TypeScript [`@persislabs/persis-times`](https://github.com/PersisLabs/falak-libs/tree/main/packages/persis-times)
- PHP [`persislabs/persis-times`](https://github.com/PersisLabs/persis-times-php)
- Java/Kotlin [`io.github.persislabs:persis-times`](https://github.com/PersisLabs/persis-times-java)
- Go [`github.com/PersisLabs/persis-times-go`](https://github.com/PersisLabs/persis-times-go)
- Dart/Flutter [`persislabs_persis_times`](https://github.com/PersisLabs/persis-times-dart) (pelengkap `persis_times`: rumus tingkat aplikasi + API bertipe)

## Instalasi

```bash
cargo add persis-times
cargo add persis-times --features serde   # Serialize/Deserialize untuk model hasil
```

```rust
use persis_times::{MathFunction, PrayerMethod, SalatService};
```

Butuh **Rust 1.85** atau lebih baru. Dokumentasi API: [docs.rs](https://docs.rs/persis-times).

## Akurasi: identik dengan versi Dart

Setiap modul diuji paritas terhadap package Dart asli memakai fixture dari
[persis-times-fixtures](https://github.com/PersisLabs/persis-times-fixtures): 16.073 kasus yang dihasilkan dengan
menjalankan `persis_times` 1.0.47 di Dart, dipakai bersama oleh semua port. Hasil Rust cocok di semua area (toleransi
relatif 1e-9). CI menjalankan uji paritas dengan **Rust 1.85 dan stable** di **Linux amd64, Linux arm64, dan macOS**
(libm sistem yang berbeda). Contoh di bawah juga menghasilkan output yang sama persis, baris per baris, dengan contoh
di port TypeScript, PHP, Java, dan Go.

| Area | Isi | Kasus |
|---|---|---|
| `base` | Julian Day, ΔT, format sudut & jam | 1.370 |
| `astro` | VSOP87D, ELPMPP02, nutasi | 4.454 |
| `meeus` | algoritma Meeus | 3.718 |
| `salat` | waktu salat, kalender, efemeris | 2.982 |
| `hisab` | kiblat, hisab awal bulan, peta visibilitas | 1.498 |
| `lunar` | gerhana Bulan | 517 |
| `solar` | gerhana Matahari | 511 |
| `extras` | kriteria visibilitas, Kastner, Vincenty, hari raya, fase Bulan | 1.023 |

### Opsi koreksi (opt-in)

Beberapa perilaku Dart 1.0.47 menyimpang dari rujukan ([falak-libs#21](https://github.com/PersisLabs/falak-libs/issues/21),
[falak-libs#22](https://github.com/PersisLabs/falak-libs/issues/22)). Bawaannya dibiarkan identik dengan aplikasi
PERSIS TIMES (dan tetap lolos uji paritas); koreksinya bisa dipilih, sama dengan versi TypeScript 0.3.0:

```rust
use persis_times::{ArahKiblat, DeltaTModel, DynamicalTime, PrayerMethod, QiblaService, R_RATA_RATA_KM};

// ΔT dengan koefisien NASA yang benar + observasi IERS. Berlaku global untuk seluruh library
// (kalender, hisab, gerhana). Memperbaiki panjang bulan tidak wajar di 1246–1276 H.
DynamicalTime::set_model(DeltaTModel::Koreksi);

let isna = PrayerMethod::ISLAMIC_SOCIETY_NORTH_AMERICA_15; // ISNA −15°/−15° (entri bawaan tetap −18°/−18°)
// Jari-jari rata-rata 6.371,0088 km (jarak_qiblat_spherical memakai jari-jari ekuator).
let jarak = ArahKiblat::default().jarak_qiblat_spherical_rata_rata(106.8456, -6.2088, R_RATA_RATA_KM);
// Rashdul kiblat Bulan pada kulminasi atas (bawaan: kulminasi bawah, seperti Dart).
let rashdul = QiblaService::default().get_rashdul_bulan_range_opsi(2026, 2026, 7.0, true);
// HisabAwalBulanService.hitung_opsi(..., koreksi_true = true): longitude_true/latitude_true Bulan bernilai geometris.

DynamicalTime::set_model(DeltaTModel::Persis); // kembali ke bawaan
```

| Opsi | Bawaan (Dart) | Koreksi |
|---|---|---|
| `DynamicalTime::set_model(DeltaTModel::Koreksi)` | salah ketik koefisien di 1800–1860, 1860–1900, 1900–1920, 1986–2005 | koefisien Espenak–Meeus NASA + tabel IERS 1973–2027, disambung bertahap ke polinomial sampai 2050 |
| `PrayerMethod::ISLAMIC_SOCIETY_NORTH_AMERICA_15` | ISNA −18°/−18° | ISNA −15°/−15° (tidak masuk `PREDEFINED`) |
| `HisabAwalBulanService::hitung_opsi(..., true)` | `longitude_true`/`latitude_true` Bulan = nilai apparent | nilai geometris tanpa nutasi |
| `ArahKiblat::jarak_qiblat_spherical_rata_rata` | jari-jari ekuator 6.378,137 km | jari-jari rata-rata (bawaan `R_RATA_RATA_KM`) |
| `ArahKiblat::rashdul_qiblat_bulan_opsi`, `QiblaService::get_rashdul_bulan_range_opsi` | kulminasi bawah (12 jam terlalu awal) | kulminasi atas (iterasi Newton pada sudut waktu Bulan) |

Model ΔT disimpan global per proses (aman lintas thread); `DynamicalTime::delta_t_koreksi(jd)` memberi ΔT model
koreksi tanpa mengubah model aktif.

## Konvensi

- Satu crate `persis_times`. Nama tipe **sama dengan versi Dart/TypeScript/Go** (`SalatService`, `JulianDay`,
  `MathFunction`, ...), nama method dan field `snake_case` (`waktuSalatHarian` → `waktu_salat_harian`).
  Tipe tanpa state berupa unit struct (`MathFunction.dhhm(...)`); service yang menyimpan cache dibuat dengan
  `Default` dan dipanggil lewat `&mut` (`let mut cal = CalendarService::default();`). Utilitas tanpa instance
  memakai fungsi asosiatif (`VisibilityEngine::q_odeh(...)`).
- Rust tidak punya parameter opsional: **semua argumen ditulis**, dengan urutan sama seperti Dart. Nilai default
  Dart tertera di rustdoc, mis. `mf.dhhms(x, "HH:MM:SS", 0, "")`. Parameter yang boleh kosong bertipe `Option`.
- API bertipe yang lebih nyaman:
  - `Ihtiyath { subuh: 2, magrib: 2, ..Default::default() }` (atau `Ihtiyath::semua(2)`) untuk
    `salat.waktu_salat_harian_ihtiyath(...)` / `salat.waktu_salat_harian_tanggal(TanggalSipil, ...)`, menggantikan
    8 argumen `Option<i32>`;
  - `salat.jadwal_salat(awal, akhir, ...)` → `Vec<SalatHarian>`;
  - `hasil.as_map()` untuk mengiterasi semua waktu salat secara berurutan;
  - `jd.jd_ke_hijriah(jd, tm_zn)` → `TanggalHijriah` (tanggal, bulan, tahun, nama bulan, hari, pasaran).
- Model hasil berupa **struct** dengan field publik. Dengan fitur `serde`, nama field JSON sama dengan field Dart
  (`jdUT`, `geojdIjtimak`, ...). Enum memakai `value()` untuk nama Dart (`SalatStatus::Bright.value()` →
  `"bright"`). Metode salat tersedia sebagai konstanta: `PrayerMethod::PERSATUAN_ISLAM`, `KEMENAG_RI`,
  `MUHAMMADIYAH`, `MUSLIM_WORLD_LEAGUE`, `UMMUL_QURA`, ..., atau `PrayerMethod::custom(nama, hm_subuh, hm_isya)`.
- Nilai yang bisa tidak ada (`double?` di Dart) bertipe **`Option<f64>`** (mis. waktu terbenam Bulan, kontak gerhana
  yang tidak terjadi); nilai pasti bertipe `f64`.
- Input tidak valid dikembalikan sebagai `Result<_, persis_times::Error>`; kondisi yang membuat versi Dart crash
  menjadi `panic`.
- Bujur **timur positif**, lintang **utara positif**, dalam derajat desimal.
- `tm_zn` = zona waktu dalam jam (WIB = 7, WITA = 8, WIT = 9).
- `elev` = ketinggian tempat (meter), `pres` = tekanan udara (mbar), `temp` = suhu (°C).
- `jd` = Julian Day (UT), `delta_t` = ΔT dalam detik (`DynamicalTime.delta_t(jd)`).
- Waktu dikembalikan sebagai **jam desimal** lokal. Format dengan `mf.dhhm(jam, "HH:MM", 0, "")` → `"11:41"`,
  `mf.dhhms(jam, "HH:MM:SS", 0, "")` → `"11:41:07.12"`, sudut dengan `mf.dddms(derajat, "", None, "")` →
  `"295° 09’ 06.258”"`.
- Untuk mencetak angka seperti Dart/JS, pakai `mf.round_double(x, 2)` (= `toStringAsFixed`, pembulatan .5 menjauhi
  nol), bukan `format!("{:.2}")` (pembulatan ke genap, hasil bisa beda).

## Cara pakai

Semua contoh di bawah dijalankan sungguhan (`examples/contohNN_*.rs`, `cargo run --release --example ...`). Blok
**Hasil** adalah output aslinya, diperbarui dengan `./scripts/readme-examples.py` dan dicek di CI dengan `--check`.

### Waktu salat

<!-- contoh:contoh01_waktu_salat -->
```rust
//! Waktu salat harian & bulanan (Jakarta, metode Persatuan Islam).
use persis_times::{Ihtiyath, MathFunction, PrayerMethod, SalatService, SalatValue, TanggalSipil};

fn main() {
    let mf = MathFunction;
    let salat = SalatService;
    let (g_lon, g_lat, elev, tm_zn) = (106.8456, -6.2088, 8.0, 7.0);
    let jam = |v: &SalatValue| mf.dhhm(v.time.expect("waktu normal"), "HH:MM", 0, "");

    // 1) Jadwal satu hari. Setiap waktu berupa SalatValue { time: jam desimal | None, status }.
    let hari = salat.waktu_salat_harian_tanggal(
        TanggalSipil::new(2026, 12, 2),
        g_lon,
        g_lat,
        elev,
        tm_zn,
        &PrayerMethod::PERSATUAN_ISLAM,
        Ihtiyath::default(),
    );
    println!("Jakarta, 2 Desember 2026 (Persatuan Islam):");
    for w in hari.as_map() {
        let s = if w.nilai.is_normal() { jam(&w.nilai) } else { w.nilai.status.value().to_string() };
        println!("  {:<9} {s}", w.nama);
    }

    // 2) Bandingkan metode: sudut Subuh/Isya berbeda.
    println!("\nSubuh & Isya per metode:");
    for m in [
        PrayerMethod::KEMENAG_RI,
        PrayerMethod::MUHAMMADIYAH,
        PrayerMethod::MUSLIM_WORLD_LEAGUE,
        PrayerMethod::UMMUL_QURA,
    ] {
        let r =
            salat.waktu_salat_harian_ihtiyath(2, 12, 2026, g_lon, g_lat, elev, tm_zn, &m, Ihtiyath::default(), None);
        println!("  {:<20} subuh {}  isya {}", m.name, jam(&r.subuh), jam(&r.isya));
    }

    // 3) Metode kustom + ihtiyath (menit pengaman) per waktu; waktu yang tidak diisi = 0 menit.
    let kustom = salat.waktu_salat_harian_tanggal(
        TanggalSipil::new(2026, 12, 2),
        g_lon,
        g_lat,
        elev,
        tm_zn,
        &PrayerMethod::custom("Kustom -19/-17", -19.0, -17.0),
        Ihtiyath { subuh: 3, magrib: 3, ..Default::default() },
    );
    println!("\nKustom -19/-17 (+3 menit): subuh {}, magrib {}", jam(&kustom.subuh), jam(&kustom.magrib));

    // 4) Jadwal rentang tanggal (mis. awal Ramadhan 1448 H), satu SalatHarian per hari.
    let rentang = salat.jadwal_salat(
        TanggalSipil::new(2027, 2, 8),
        TanggalSipil::new(2027, 2, 12),
        g_lon,
        g_lat,
        elev,
        tm_zn,
        &PrayerMethod::PERSATUAN_ISLAM,
        Ihtiyath::default(),
    );
    println!("\nTanggal      Subuh  Magrib Isya");
    for h in &rentang {
        println!(
            "  {:02}-{:02}-{} {}  {}  {}",
            h.tanggal,
            h.bulan,
            h.tahun,
            jam(&h.waktu.subuh),
            jam(&h.waktu.magrib),
            jam(&h.waktu.isya)
        );
    }

    // 5) Lintang tinggi: status bukan "normal" ketika Matahari tidak cukup turun.
    let oslo = salat.waktu_salat_harian_ihtiyath(
        21,
        6,
        2027,
        10.75,
        59.91,
        0.0,
        2.0,
        &PrayerMethod::MUSLIM_WORLD_LEAGUE,
        Ihtiyath::default(),
        None,
    );
    println!("\nOslo, 21 Juni 2027: subuh = {}, isya = {}", oslo.subuh.status.value(), oslo.isya.status.value());
}
```

Hasil:

```text
Jakarta, 2 Desember 2026 (Persatuan Islam):
  subuh     04:03
  syuruk    05:27
  duha      05:42
  zuhur     11:41
  asar      15:07
  magrib    17:56
  isya      19:11
  nisfuLail 22:59

Subuh & Isya per metode:
  Kemenag RI           subuh 04:03  isya 19:11
  Muhammadiyah         subuh 04:12  isya 19:11
  Muslim World League  subuh 04:12  isya 19:06
  Ummul Qura           subuh 04:10  isya 19:26

Kustom -19/-17 (+3 menit): subuh 04:11, magrib 17:59

Tanggal      Subuh  Magrib Isya
  08-02-2027 04:35  18:17  19:28
  09-02-2027 04:36  18:17  19:28
  10-02-2027 04:36  18:17  19:28
  11-02-2027 04:36  18:16  19:28
  12-02-2027 04:37  18:16  19:27

Oslo, 21 Juni 2027: subuh = bright, isya = bright
```
<!-- /contoh -->

### Arah kiblat & rashdul kiblat

<!-- contoh:contoh02_kiblat -->
```rust
//! Arah kiblat, jarak ke Ka'bah, bayangan kiblat, dan rashdul kiblat.
use persis_times::{ArahKiblat, JulianDay, MathFunction, QiblaEventResult, QiblaService};

fn main() {
    let mf = MathFunction;
    let jd = JulianDay;

    let mut qs = QiblaService::default();
    let q = qs.get_qibla(2, 12, 2026, 106.8456, -6.2088, 7.0, "spherical");
    println!("Kiblat dari Jakarta:");
    println!("  arah (bola)      {}", mf.dddms(q.arah_spherical, "", Some(2), ""));
    println!("  arah (ellipsoid) {}", mf.dddms(q.arah_ellipsoid, "", Some(2), ""));
    println!(
        "  arah (Vincenty)  {}  = {}° dari utara",
        mf.dddms(q.arah_vincenty, "", Some(2), ""),
        mf.round_double(q.arah_vincenty, 4)
    );
    println!("  jarak (Vincenty) {} km", mf.round_double(q.jarak_vincenty_km, 1));
    let bayangan = q.bayangan1.map_or("-".to_string(), |b| mf.dhhms(b, "HH:MM:SS", 0, ""));
    println!("  bayangan kiblat 2 Des 2026: {bayangan} WIB");

    // Rashdul kiblat: Matahari tepat di atas Ka'bah (bayangan benda tegak mengarah kiblat).
    // jdkm(..., "JAMDES") mengembalikan String, jadi diurai dulu ke f64.
    let waktu = |e: &QiblaEventResult| {
        let j: f64 = jd.jdkm(e.jd, 7.0, "JAMDES").parse().expect("jam desimal");
        format!("{} pukul {} WIB", jd.jdkm(e.jd, 7.0, ""), mf.dhhms(j, "HH:MM:SS", 0, ""))
    };
    println!("\nRashdul kiblat 2026 (tahun dari thnM):");
    println!("  {}", waktu(&q.rashdul1));
    println!("  {}", waktu(&q.rashdul2));

    // Kota lain, langsung lewat ArahKiblat.
    let ak = ArahKiblat::default();
    println!("\nArah kiblat (Vincenty) & jarak:");
    for (nama, lon, lat) in [("London", -0.1276, 51.5072), ("New York", -74.006, 40.7128), ("Tokyo", 139.6917, 35.6895)]
    {
        let arah = ak.arah_qibla_vincenty(lon, lat, "PtoQ");
        let jarak = ak.arah_qibla_vincenty(lon, lat, "Dist") / 1000.0;
        println!("  {nama:<9} {:>6}°  {} km", mf.round_double(arah, 2), mf.round_double(jarak, 0));
    }
}
```

Hasil:

```text
Kiblat dari Jakarta:
  arah (bola)      295° 09’ 06.26”
  arah (ellipsoid) 295° 00’ 20.56”
  arah (Vincenty)  295° 01’ 28.85”  = 295.0247° dari utara
  jarak (Vincenty) 7922.2 km
  bayangan kiblat 2 Des 2026: 08:49:02 WIB

Rashdul kiblat 2026 (tahun dari thnM):
  Kamis, 28 Mei 2026 pukul 16:17:58 WIB
  Rabu, 15 Juli 2026 pukul 16:26:42 WIB

Arah kiblat (Vincenty) & jarak:
  London    118.87°  4795 km
  New York   58.40°  10324 km
  Tokyo     293.09°  9491 km
```
<!-- /contoh -->

### Kalender Hijriah

<!-- contoh:contoh03_kalender_hijriah -->
```rust
//! Kalender Hijriah: konversi Masehi ↔ Hijriah dengan 4 kriteria + kalender aritmetik.
use persis_times::{CalendarService, JulianDay};

fn main() {
    let mut cal = CalendarService::default();
    let jd = JulianDay;

    // 1) Masehi → Hijriah (tanggal sipil, Hijriah berganti saat ghurub tidak diperhitungkan di sini).
    println!("2 Desember 2026 menurut tiap kriteria:");
    println!("  MABIMS         {}", cal.service_kalender_hijriah_mabims(2, 12, 2026));
    println!("  Wujudul Hilal  {}", cal.service_kalender_hijriah_wh(2, 12, 2026));
    println!("  Ummul Qura     {}", cal.service_kalender_hijriah_uq(2, 12, 2026));
    println!("  Turki / KHGT   {}", cal.service_kalender_hijriah_turki(2, 12, 2026));

    // 2) Hijriah → Masehi: abq_*(bulan, tahun) = JD tanggal 1 bulan Hijriah tersebut.
    println!("\nAwal bulan penting 1448 H:");
    type Abq = fn(&mut CalendarService, i32, i32) -> f64;
    let kriteria: [(&str, Abq); 4] = [
        ("MABIMS", CalendarService::abq_mabims),
        ("Wujudul Hilal", CalendarService::abq_wujudul_hilal),
        ("Ummul Qura", CalendarService::abq_ummul_qura),
        ("Turki/KHGT", CalendarService::abq_turki),
    ];
    for (nama, bulan) in [("1 Ramadhan", 9), ("1 Syawal", 10), ("1 Zulhijjah", 12)] {
        println!("  {nama}");
        for (k, abq) in kriteria {
            println!("    {k:<14} {}", jd.jdkm(abq(&mut cal, bulan, 1448), 7.0, ""));
        }
    }

    // 3) Julian Day & kalender aritmetik (urfi).
    let jd_now = jd.kmjd(2.0, 12.0, 2026.0, 19.5, 7.0); // 2 Des 2026 pukul 19.30 WIB
    println!("\nJD 2 Des 2026 19:30 WIB = {jd_now}");
    println!("Kembali ke Masehi       = {} (jam {})", jd.jdkm(jd_now, 7.0, ""), jd.jdkm(jd_now, 7.0, "JAMDES"));
    let h = jd.jd_ke_hijriah(jd_now, 7.0); // TanggalHijriah { tanggal, bulan, tahun, nama_bulan, nama_hari, pasaran }
    println!("Hijriah aritmetik       = {h}");
    println!("Hari pasaran            = {} {}", h.nama_hari, h.pasaran);
}
```

Hasil:

```text
2 Desember 2026 menurut tiap kriteria:
  MABIMS         Rabu, 2 Desember 2026 M | 22 Jumadal Akhirah 1448 H
  Wujudul Hilal  Rabu, 2 Desember 2026 M | 22 Jumadal Akhirah 1448 H
  Ummul Qura     Rabu, 2 Desember 2026 M | 22 Jumadal Akhirah 1448 H
  Turki / KHGT   Rabu, 2 Desember 2026 M | 23 Jumadal Akhirah 1448 H

Awal bulan penting 1448 H:
  1 Ramadhan
    MABIMS         Senin, 8 Februari 2027
    Wujudul Hilal  Senin, 8 Februari 2027
    Ummul Qura     Senin, 8 Februari 2027
    Turki/KHGT     Senin, 8 Februari 2027
  1 Syawal
    MABIMS         Rabu, 10 Maret 2027
    Wujudul Hilal  Rabu, 10 Maret 2027
    Ummul Qura     Selasa, 9 Maret 2027
    Turki/KHGT     Selasa, 9 Maret 2027
  1 Zulhijjah
    MABIMS         Sabtu, 8 Mei 2027
    Wujudul Hilal  Sabtu, 8 Mei 2027
    Ummul Qura     Jum'at, 7 Mei 2027
    Turki/KHGT     Jum'at, 7 Mei 2027

JD 2 Des 2026 19:30 WIB = 2461377.0208333335
Kembali ke Masehi       = Rabu, 2 Desember 2026 (jam 19.5)
Hijriah aritmetik       = Rabu, 21 Jumadal Akhirah 1448
Hari pasaran            = Rabu Pon
```
<!-- /contoh -->

### Hisab awal bulan (data hilal)

<!-- contoh:contoh04_hisab_awal_bulan -->
```rust
//! Hisab awal bulan: ijtimak, ghurub, data hilal, dan status kriteria (awal Ramadhan 1448 H, Jakarta).
use persis_times::{HisabAwalBulanService, JulianDay, MathFunction};

fn main() {
    let mf = MathFunction;
    let jd = JulianDay;
    let tm_zn = 7.0;
    let waktu = |x: f64| {
        let j: f64 = jd.jdkm(x, tm_zn, "JAMDES").parse().expect("jam desimal");
        format!("{} {} WIB", jd.jdkm(x, tm_zn, ""), mf.dhhms(j, "HH:MM:SS", 0, ""))
    };
    let status = |s: f64| if s == 1.0 { "memenuhi" } else { "tidak memenuhi" };

    for tbh_hari in [0, 1] {
        let h = HisabAwalBulanService.hitung(
            9, 1448, // bulan & tahun Hijriah yang dicari awalnya
            106.8456, -6.2088, // g_lon, g_lat
            tm_zn, 8.0, // tm_zn, elev
            1010.0, 27.0,     // pres (mbar), temp (°C)
            tbh_hari, // 0 = ghurub hari ijtimak, 1 = sehari sesudahnya
            1,        // opt_kriteria
        );

        let terbenam = h.moonset_jd.map_or("-".to_string(), waktu);
        println!("Hilal awal Ramadhan 1448 H, Jakarta (tbhHari = {tbh_hari})");
        println!("  Ijtimak (geosentris)   {}", waktu(h.geojd_ijtimak));
        println!("  Ghurub Matahari        {}", waktu(h.sunset_jd));
        println!("  Terbenam Bulan         {terbenam}");
        println!("  Umur hilal             {}", mf.dhhm((h.sunset_jd - h.geojd_ijtimak) * 24.0, "HHMM", 0, ""));
        println!(
            "  Tinggi hilal hakiki    {} (toposentris, pusat piringan)",
            mf.dddms(h.moon_topo.altitude_airless_center, "", Some(0), "")
        );
        println!(
            "  Tinggi hilal mar'i     {} (+refraksi, piringan atas)",
            mf.dddms(h.moon_topo.altitude_observed_upper, "", Some(0), "")
        );
        println!(
            "  Elongasi (geo / topo)  {}° / {}°",
            mf.round_double(h.hilal.elongation_geo, 2),
            mf.round_double(h.hilal.elongation_topo, 2)
        );
        println!("  q Odeh                 {}", mf.round_double(h.hilal.q_odeh, 3));
        println!("  Kriteria MABIMS        {}", status(h.imkan_mabims_status));
        println!("  Kriteria Turki/KHGT    {}", status(h.imkan_turki_status));
        println!("  Wujudul hilal          {}\n", status(h.wujud_hilal_status));
    }
}
```

Hasil:

```text
Hilal awal Ramadhan 1448 H, Jakarta (tbhHari = 0)
  Ijtimak (geosentris)   Sabtu, 6 Februari 2027 22:56:04 WIB
  Ghurub Matahari        Sabtu, 6 Februari 2027 18:17:31 WIB
  Terbenam Bulan         Sabtu, 6 Februari 2027 18:06:00 WIB
  Umur hilal             -04h 39m
  Tinggi hilal hakiki    -3° 34’ 28” (toposentris, pusat piringan)
  Tinggi hilal mar'i     -2° 52’ 14” (+refraksi, piringan atas)
  Elongasi (geo / topo)  2.18° / 2.95°
  q Odeh                 -9.678
  Kriteria MABIMS        tidak memenuhi
  Kriteria Turki/KHGT    tidak memenuhi
  Wujudul hilal          tidak memenuhi

Hilal awal Ramadhan 1448 H, Jakarta (tbhHari = 1)
  Ijtimak (geosentris)   Sabtu, 6 Februari 2027 22:56:04 WIB
  Ghurub Matahari        Ahad, 7 Februari 2027 18:17:25 WIB
  Terbenam Bulan         Ahad, 7 Februari 2027 18:46:33 WIB
  Umur hilal             19h 21m
  Tinggi hilal hakiki    5° 59’ 02” (toposentris, pusat piringan)
  Tinggi hilal mar'i     6° 26’ 36” (+refraksi, piringan atas)
  Elongasi (geo / topo)  8.93° / 8.15°
  q Odeh                 0.694
  Kriteria MABIMS        memenuhi
  Kriteria Turki/KHGT    memenuhi
  Wujudul hilal          memenuhi
```
<!-- /contoh -->

### Gerhana

<!-- contoh:contoh05_gerhana -->
```rust
//! Gerhana Matahari (global & lokal) dan daftar gerhana Bulan/Matahari per rentang tahun Hijriah.
use persis_times::{JulianDay, LunarEclipseService, MathFunction, SolarEclipseService, TimeScale};

fn main() {
    let mf = MathFunction;
    let jd = JulianDay;
    let jam = |x: Option<f64>, tz: f64| match x {
        None => "-".to_string(),
        Some(x) => {
            let j: f64 = jd.jdkm(x, tz, "JAMDES").parse().expect("jam desimal");
            mf.dhhms(j, "HH:MM:SS", 0, "")
        }
    };
    let nilai = |x: Option<f64>| x.expect("gerhana terjadi");

    // 1) Gerhana Matahari global. bln_h/thn_h = bulan Hijriah tempat gerhana terjadi (akhir bulan).
    let mut solar = SolarEclipseService::default();
    let g = solar.solar_eclipse_global(9, 1445).expect("ada gerhana");
    println!("Gerhana Matahari Ramadhan 1445 H (global):");
    println!("  jenis       {}", g.jenis);
    println!("  puncak      {} {} UT", jd.jdkm(nilai(g.mx_ut), 0.0, ""), jam(g.mx_ut, 0.0));
    println!(
        "  di          {}, {}",
        mf.dddms(nilai(g.lat_mx), "", Some(0), "LAT"),
        mf.dddms(nilai(g.lon_mx), "", Some(0), "LON")
    );
    println!("  magnitudo   {}", mf.round_double(nilai(g.magnitude), 4));
    println!("  totalitas   {} (di titik puncak)", mf.dhhms(nilai(g.durasi_totalitas), "MMSS", 0, ""));
    println!("  lebar jalur {} km", mf.round_double(nilai(g.lebar), 0));

    // 2) Gerhana Matahari lokal: 20 April 2023 dilihat dari Jakarta.
    //    Argumen: bln_h, thn_h, g_lon, g_lat, elev, pres, temp, tm_zn.
    let lokal = solar.solar_eclipse_local(9, 1444, 106.8456, -6.2088, 8.0, 1010.0, 27.0, 7.0).expect("terlihat");
    println!("\nGerhana Matahari 20 April 2023 dari Jakarta:");
    println!("  jenis       {}", lokal.jenis);
    println!("  mulai       {} WIB", jam(lokal.u1_ut, 7.0));
    println!(
        "  puncak      {} WIB (tinggi Matahari {}°)",
        jam(lokal.mx_ut, 7.0),
        mf.round_double(nilai(lokal.alt_mx), 1)
    );
    println!("  selesai     {} WIB", jam(lokal.u4_ut, 7.0));
    println!(
        "  magnitudo   {}, tertutup {}%",
        mf.round_double(nilai(lokal.magnitude), 3),
        mf.round_double(nilai(lokal.obscuration), 1)
    );

    // 3) Daftar gerhana Bulan 1447–1448 H (waktu dalam UT; tampilkan dalam WIB).
    println!("\nGerhana Bulan 1447–1448 H (WIB):");
    let mut lunar = LunarEclipseService::default();
    for e in lunar.lunar_eclipse_global_range_hijri(1447, 1448) {
        let total = match e.durasi_total {
            Some(d) if d != 0.0 => format!(", total {}", mf.dhhm(d, "HHMM", 0, "")),
            _ => String::new(),
        };
        println!("  {:<26} puncak {}  {}{total}", jd.jdkm(nilai(e.mx), 7.0, ""), jam(e.mx, 7.0), e.jenis);
    }

    // 4) Daftar gerhana Matahari global 1447–1450 H.
    println!("\nGerhana Matahari 1447–1450 H:");
    for e in solar.solar_eclipse_global_range_hijri(1447, 1450, TimeScale::JdUt) {
        println!("  {:<26} {}", jd.jdkm(nilai(e.mx_ut), 0.0, ""), e.jenis);
    }
}
```

Hasil:

```text
Gerhana Matahari Ramadhan 1445 H (global):
  jenis       Sentral Total
  puncak      Senin, 8 April 2024 18:17:18 UT
  di          25° 17’ 24”N, 104° 08’ 21”W
  magnitudo   1.0566
  totalitas   04m 29s (di titik puncak)
  lebar jalur 198 km

Gerhana Matahari 20 April 2023 dari Jakarta:
  jenis       GERHANA MATAHARI SEBAGIAN
  mulai       09:29:22 WIB
  puncak      10:45:18 WIB (tinggi Matahari 65.9°)
  selesai     12:06:37 WIB
  magnitudo   0.498, tertutup 39.0%

Gerhana Bulan 1447–1448 H (WIB):
  Senin, 8 September 2025    puncak 01:11:46  GERHANA BULAN TOTAL, total 01h 22m
  Selasa, 3 Maret 2026       puncak 18:33:40  GERHANA BULAN TOTAL, total 00h 58m
  Jum'at, 28 Agustus 2026    puncak 11:12:52  GERHANA BULAN SEBAGIAN
  Ahad, 21 Februari 2027     puncak 06:12:52  GERHANA BULAN PENUMBRAL

Gerhana Matahari 1447–1450 H:
  Ahad, 21 September 2025    Non Sentral Sebagian
  Selasa, 17 Februari 2026   Sentral Cincin
  Rabu, 12 Agustus 2026      Sentral Total
  Sabtu, 6 Februari 2027     Sentral Cincin
  Senin, 2 Agustus 2027      Sentral Total
  Rabu, 26 Januari 2028      Sentral Cincin
  Sabtu, 22 Juli 2028        Sentral Total
  Ahad, 14 Januari 2029      Non Sentral Sebagian
```
<!-- /contoh -->

### Posisi Matahari & Bulan, format sudut

<!-- contoh:contoh06_posisi_matahari_bulan -->
```rust
//! Posisi Matahari & Bulan: ringkasan efemeris, fungsi tingkat rendah, Meeus, dan format sudut/jam.
use persis_times::{
    DynamicalTime, JulianDay, MathFunction, MoonFunction, MoonService, SunCalculator, SunFunction, SunService,
};

fn main() {
    let mf = MathFunction;
    let jdc = JulianDay;
    let (g_lon, g_lat, elev) = (106.8456, -6.2088, 8.0);

    // 1) Ringkasan efemeris siap pakai (geosentris & toposentris).
    //    Argumen: tgl_m, bln_m, thn_m, jam, menit, detik (06:00 WIB), g_lon, g_lat, elev, tm_zn, temp, pres,
    //    delta_t (None = otomatis).
    let sun = SunService::default().calculate(2, 12, 2026, 6, 0, 0, g_lon, g_lat, elev, 7.0, 27.0, 1010.0, None);
    let moon = MoonService::default().calculate(2, 12, 2026, 6, 0, 0, g_lon, g_lat, elev, 7.0, 27.0, 1010.0, None);
    println!("2 Des 2026 06:00 WIB, Jakarta (JD {}, ΔT {} s)", sun.jd, mf.round_double(sun.delta_t, 2));
    println!(
        "  Matahari: deklinasi {}, jarak {} AU",
        mf.dddms(sun.geo_declination_apparent, "", Some(1), ""),
        mf.round_double(sun.geo_distance_au, 6)
    );
    println!(
        "  Bulan   : RA {}, deklinasi {}",
        mf.dhhms(moon.geo_right_ascension_apparent / 15.0, "HH:MM:SS", 1, ""),
        mf.dddms(moon.geo_declination_apparent, "", Some(1), "")
    );
    println!(
        "            jarak {} km, iluminasi {}%",
        mf.round_double(moon.geo_distance_km, 0),
        mf.round_double(moon.geo_illuminated_fraction, 1)
    );
    println!(
        "            tinggi {}°, azimut {}°",
        mf.round_double(moon.topo_altitude_center_observed, 2),
        mf.round_double(moon.topo_azimuth_apparent, 2)
    );
    let jam_lokal = |x: Option<f64>| match x {
        Some(x) if x != 0.0 => {
            let j: f64 = jdc.jdkm(x, 7.0, "JAMDES").parse().expect("jam desimal");
            mf.dhhm(j, "HH:MM", 0, "")
        }
        _ => "-".to_string(),
    };
    println!(
        "            terbit {}, transit {}, terbenam {} WIB",
        jam_lokal(moon.jd_moon_rise),
        jam_lokal(moon.jd_moon_transit),
        jam_lokal(moon.jd_moon_set)
    );

    // 2) Fungsi tingkat rendah: argumen (jd UT, delta_t, bujur, lintang, elevasi, ...).
    let jd = jdc.kmjd(2.0, 12.0, 2026.0, 6.0, 7.0);
    let d_t = DynamicalTime.delta_t(jd);
    let mut sf = SunFunction::default();
    let mut mo = MoonFunction::default();
    println!("\nFungsi tingkat rendah:");
    println!(
        "  bujur ekliptika Matahari (apparent) {}°",
        mf.round_double(sf.sun_geocentric_longitude(jd, d_t, "Appa"), 6)
    );
    println!("  equation of time                   {}", mf.dhhms(sf.equation_of_time(jd, d_t), "MMSS", 1, "+-"));
    println!(
        "  tinggi Bulan toposentris (htc)     {}°",
        mf.round_double(mo.moon_topocentric_altitude(jd, d_t, g_lon, g_lat, elev, 1010.0, 27.0, "htc"), 4)
    );
    println!(
        "  elongasi Bulan–Matahari (geo)      {}°",
        mf.round_double(mo.moon_sun_geocentric_elongation(jd, d_t), 4)
    );

    // 3) Algoritma Meeus (lebih ringan, presisi sedikit di bawah VSOP87/ELP).
    let mut sc = SunCalculator::default();
    println!(
        "  deklinasi Matahari Meeus vs VSOP   {}° vs {}°",
        mf.round_double(sc.sun_geocentric_declination(jd, d_t), 6),
        mf.round_double(sf.sun_geocentric_declination(jd, d_t), 6)
    );

    // 4) Format sudut & jam (Rust tidak punya overload: semua parameter ditulis, nilai default Dart tertera di
    //    rustdoc).
    println!("\nFormat:");
    println!("  dddms(-6.2088, LINTANG)  {}", mf.dddms(-6.2088, "", Some(2), "L"));
    println!("  dddms(106.8456, BUJUR)   {}", mf.dddms(106.8456, "", Some(2), "B"));
    println!("  dhhms(17.9333)           {}", mf.dhhms(17.9333, "HH:MM:SS", 2, ""));
    println!("  dhhm(17.9333)            {}", mf.dhhm(17.9333, "HH:MM", 0, ""));
}
```

Hasil:

```text
2 Des 2026 06:00 WIB, Jakarta (JD 2461376.4583333335, ΔT 72.48 s)
  Matahari: deklinasi -21° 54’ 47.1”, jarak 0.986039 AU
  Bulan   : RA 11:14:15.6, deklinasi 2° 37’ 24.4”
            jarak 381275 km, iluminasi 42.6%
            tinggi 79.29°, azimut 33.90°
            terbit 00:15, transit 06:24, terbenam 12:35 WIB

Fungsi tingkat rendah:
  bujur ekliptika Matahari (apparent) 249.763035°
  equation of time                   +10m 49.4s
  tinggi Bulan toposentris (htc)     79.2012°
  elongasi Bulan–Matahari (geo)      81.3087°
  deklinasi Matahari Meeus vs VSOP   -21.912953° vs -21.913073°

Format:
  dddms(-6.2088, LINTANG)  6° 12’ 31.68” LS
  dddms(106.8456, BUJUR)   106° 50’ 44.16” BT
  dhhms(17.9333)           17:55:59.88
  dhhm(17.9333)            17:56
```
<!-- /contoh -->

### Rumus tingkat aplikasi (visibilitas, Kastner, hari raya, fase Bulan)

<!-- contoh:contoh07_extras -->
```rust
//! Rumus tingkat aplikasi: kriteria visibilitas, peta zona, Kastner, Vincenty, hari raya, dan fase Bulan.
use persis_times::{
    FaseBulan, HariRaya, Kastner, KastnerInput, KastnerMode, KastnerObserver, KastnerOptics, MathFunction,
    NAMA_FASE_BULAN, RamadanHelper, TanggalSipil, Vincenty, VisibilityComputeParams, VisibilityEngine,
};

fn main() -> Result<(), persis_times::Error> {
    let mf = MathFunction;
    let f = |x: f64, n: i32| mf.round_double(x, n); // = toStringAsFixed Dart
    let ya = |x: f64| if x >= 0.0 { "ya" } else { "tidak" };

    // 1) Kriteria visibilitas hilal di satu titik (ghurub 7 Feb 2027, Jakarta).
    // "Akurasi Sedang" = Meeus; "Akurasi Tinggi" = VSOP87D/ELPMPP02.
    let mut astro = VisibilityEngine::astro_untuk_akurasi("Akurasi Sedang");
    let ijt = VisibilityEngine::pre_hitung_ijtimak(9, 1448); // ijtimak menjelang Ramadhan 1448 H
    let v =
        VisibilityEngine::sunset_values(7, 2, 2027, -6.2088, 106.8456, ijt.jd_ijtimak, &mut *astro.sn, &mut *astro.mo)
            .expect("ghurub sesudah ijtimak");
    println!("Visibilitas hilal, ghurub 7 Feb 2027, Jakarta:");
    println!(
        "  tinggi topo {}°, mar'i {}°, ARCV {}°, DAZ {}°, W {}'",
        f(v.moon_alt_topo, 2),
        f(v.moon_alt_mari, 2),
        f(v.arcv, 2),
        f(v.daz, 2),
        f(v.w, 3)
    );
    println!(
        "  Odeh   q = {}   (≥ 5.65 mata telanjang, ≥ 2.00 alat bantu optik)",
        f(VisibilityEngine::q_odeh(v.arcv, v.w), 3)
    );
    println!("  Yallop q = {}   (> 0.216 mudah terlihat)", f(VisibilityEngine::q_yallop(v.arcv_geo, v.w_yallop), 3));
    let maunder = VisibilityEngine::maunder(v.arcv, v.daz);
    println!("  Maunder  = {}   terpenuhi: {}", f(maunder, 3), ya(maunder));
    let bruin = VisibilityEngine::bruin(v.arcv, v.w);
    println!("  Bruin    = {}   terpenuhi: {}", f(bruin, 3), ya(bruin));
    let s = VisibilityEngine::saao(v.moon_alt_topo, v.daz);
    println!("  SAAO     = optik {}, mata {}", f(s.v1, 3), f(s.v2, 3));
    let mabims = VisibilityEngine::kriteria_mabims(v.moon_alt_mari, v.elo_geo);
    println!("  MABIMS   = {}   terpenuhi: {}", f(mabims, 3), ya(mabims));
    let turki = VisibilityEngine::kriteria_turki(v.moon_alt_geo, v.elo_geo);
    println!("  Turki    = {}   terpenuhi: {}", f(turki, 3), ya(turki));

    // 2) Peta zona visibilitas global (poligon [lat, lon] siap digambar di Leaflet/Mapbox/Google Maps).
    // lat_step, method, subuh_angle, akurasi bertipe Option: None = default.
    let peta = VisibilityEngine::compute_visibility(&VisibilityComputeParams {
        bln_h: 9,
        thn_h: 1448,
        tbh_hari: 1,
        lat_step: Some(5.0),
        method: Some("Odeh".into()),
        ..Default::default()
    });
    println!("\nPeta Odeh 1 Ramadhan 1448 H (ghurub {}-{}-{}):", peta.info.tgl_m, peta.info.bln_m, peta.info.thn_m);
    let zona = ["A: mata telanjang", "B: alat optik, bisa mata", "C: alat optik saja", "merah: tidak mungkin"];
    for (i, z) in zona.iter().enumerate() {
        println!("  zona {z:<26} poligon {} titik", peta.polygons[i].len());
    }
    let garis = peta.altitude_lines.iter().filter(|l| !l.is_empty()).count();
    println!("  garis ketinggian 0°–5°: {garis} garis");

    // 3) Model Kastner: kecerahan hilal relatif terhadap langit senja (Dm ≥ 1 = berpeluang terlihat).
    let obs = KastnerObserver { elev: 8.0, ..KastnerObserver::new("INDONESIA Jakarta", -6.2088, 106.8456) };
    let k = Kastner::hitung_kastner(&KastnerInput {
        bln_h: 9,
        thn_h: 1448,
        tambah_hari: 1,
        jumlah_menit: 40,
        mode: KastnerMode::KasatMata,
        obs,
        sky: KastnerOptics::default(),
        hilal: KastnerOptics::default(),
    })?;
    println!("\nKastner {} {} H, {}, {}, ghurub {}:", k.nama_bulan, k.thn_h, k.lokasi, k.masehi, k.sunset_str);
    for (i, langit) in ["bersih (k=0.2)", "moderat (k=0.4)", "kotor (k=0.6)"].iter().enumerate() {
        let dm_maks = k.dm[i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        println!("  langit {langit:<16} Dm maks {}, pertama terlihat {}", f(dm_maks, 2), k.first_str[i]);
    }

    // 4) Jarak geodesik Vincenty (WGS84).
    let d = Vincenty::vincenty_distance(-6.2088, 106.8456, -6.9175, 107.6191); // Jakarta → Bandung
    println!("\nJakarta → Bandung: {} km, azimut {}°", f(d.jarak_km, 2), f(d.azimut_awal, 2));

    // 5) Hari raya berikutnya & malam Ramadhan (kalender "mabims" | "turki" | "ummulqura").
    for key in ["mabims", "turki"] {
        let h = HariRaya::hari_raya_berikutnya(key, TanggalSipil::new(2026, 12, 2));
        let iso =
            |t: &Option<persis_times::TanggalHariRaya>| t.as_ref().map_or("-".into(), |t| t.iso[..10].to_string());
        println!(
            "Hari raya ({key:<6}): 1 Ramadhan {}, Idulfitri {}, Iduladha {}",
            iso(&h.ramadan),
            iso(&h.fitri),
            iso(&h.adha)
        );
    }
    let mut rh = RamadanHelper::default();
    println!(
        "Malam 7 Feb 2027 sudah Ramadhan? {}; malam 6 Feb? {}",
        rh.is_ramadan_malam(7, 2, 2027, "mabims"),
        rh.is_ramadan_malam(6, 2, 2027, "mabims")
    );

    // 6) Fase Bulan setahun (waktu lokal).
    println!("\nFase Bulan Januari–Februari 2027 (WIB):");
    for e in FaseBulan::fase_bulan_setahun(2027, 7.0).iter().filter(|e| e.bulan <= 2) {
        println!(
            "  {:02}-{:02}-{} {}  {}",
            e.tanggal,
            e.bulan,
            e.tahun,
            mf.dhhm(e.hour, "HH:MM", 0, ""),
            NAMA_FASE_BULAN[e.kind as usize]
        );
    }
    Ok(())
}
```

Hasil:

```text
Visibilitas hilal, ghurub 7 Feb 2027, Jakarta:
  tinggi topo 6.07°, mar'i 6.21°, ARCV 6.91°, DAZ 4.30°, W 0.150'
  Odeh   q = 0.682   (≥ 5.65 mata telanjang, ≥ 2.00 alat bantu optik)
  Yallop q = -0.290   (> 0.216 mudah terlihat)
  Maunder  = -3.424   terpenuhi: tidak
  Bruin    = -4.150   terpenuhi: tidak
  SAAO     = optik 0.202, mata -1.695
  MABIMS   = 2.518   terpenuhi: ya
  Turki    = 0.918   terpenuhi: ya

Peta Odeh 1 Ramadhan 1448 H (ghurub 7-2-2027):
  zona A: mata telanjang          poligon 237 titik
  zona B: alat optik, bisa mata   poligon 237 titik
  zona C: alat optik saja         poligon 237 titik
  zona merah: tidak mungkin       poligon 237 titik
  garis ketinggian 0°–5°: 5 garis

Kastner Ramadhan 1448 H, JAKARTA, INDONESIA, Ahad, 7 Februari 2027 M, ghurub 18:17:25:
  langit bersih (k=0.2)   Dm maks 0.64, pertama terlihat -
  langit moderat (k=0.4)  Dm maks -2.95, pertama terlihat -
  langit kotor (k=0.6)    Dm maks -5.85, pertama terlihat -

Jakarta → Bandung: 116.02 km, azimut 132.54°
Hari raya (mabims): 1 Ramadhan 2027-02-08, Idulfitri 2027-03-10, Iduladha 2027-05-17
Hari raya (turki ): 1 Ramadhan 2027-02-08, Idulfitri 2027-03-09, Iduladha 2027-05-16
Malam 7 Feb 2027 sudah Ramadhan? true; malam 6 Feb? false

Fase Bulan Januari–Februari 2027 (WIB):
  08-01-2027 03:24  Bulan Baru (New Moon)
  16-01-2027 03:34  Kuartir Pertama
  22-01-2027 19:17  Bulan Purnama (Full Moon)
  29-01-2027 17:56  Kuartir Akhir
  06-02-2027 22:56  Bulan Baru (New Moon)
  14-02-2027 14:58  Kuartir Pertama
  21-02-2027 06:24  Bulan Purnama (Full Moon)
  28-02-2027 12:16  Kuartir Akhir
```
<!-- /contoh -->

## Performa

- Tabel VSOP87D/ELPMPP02 (±1,9 MB) di-embed ke dalam binary (`include_bytes!`) dan diurai saat pertama dipakai,
  **sekali per proses** (`LazyLock`/`OnceLock`). Pemanggilan berikutnya memakai tabel yang sama di memori. Pemuatan
  tabel aman lintas thread.
- Service yang menyimpan cache (mis. `CalendarService`, `SunFunction`) memakai `&mut self`, jadi Rust sendiri yang
  mencegah satu nilai dipakai bersamaan dari beberapa thread; buat satu nilai per thread (`Default` murah).
- Fungsi yang mencari awal bulan Hijriah (`CalendarService::service_kalender_hijriah_*`, `abq_*`) melakukan banyak
  hisab sekaligus. Simpan hasilnya (cache) bila dipanggil berulang. Kompilasi dengan `--release`: kode debug jauh
  lebih lambat untuk deret VSOP/ELP.

## Pengembangan

```bash
./scripts/fetch-fixtures.sh              # unduh fixture paritas ke testdata/fixtures (versi + sha256 dipin)
cargo test --release                     # uji paritas penuh
./scripts/readme-examples.py             # jalankan examples/ & perbarui blok "Hasil" di README
./scripts/readme-examples.py --check     # gagal bila README tidak sinkron (dipakai CI)
```

Panduan port & semantik angka Dart vs Rust ada di [PORTING.md](PORTING.md). Kejanggalan di kode Dart sengaja
**dipertahankan** demi paritas, dan ditandai `// CATATAN:` di sumber. Untuk menguji dengan fixture lokal, set
`PERSIS_TIMES_FIXTURES=<folder>`.

## Lisensi

MIT. Lihat [LICENSE](LICENSE). Rumus dan data berasal dari package Dart `persis_times` (Abu Sabda: Dewan Hisab dan
Rukyat PP PERSIS).
