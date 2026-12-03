# Panduan port Rust

Port Rust ini menerjemahkan **port Go** `github.com/PersisLabs/persis-times-go`
(lokal: `~/WebstormProjects/persis-times-go`), yang sudah terbukti identik dengan package Dart `persis_times` 1.0.47
di 16.073 kasus fixture, di amd64 dan arm64. Go dipilih sebagai sumber karena strukturnya paling dekat dengan Rust
(struct + method, tanpa overload, nullable sudah berupa pointer) dan semua kejanggalan Java→Go sudah terpecahkan.
Bila Go meragukan, bandingkan dengan port Java (`~/WebstormProjects/persis-times-java/src/main/java/io/github/persislabs/persistimes`)
atau Dart asli (`~/.pub-cache/hosted/pub.dev/persis_times-1.0.47/lib/src`). Kebenaran diuji lewat fixture paritas
[PersisLabs/persis-times-fixtures](https://github.com/PersisLabs/persis-times-fixtures).

**Aturan utama:** terjemahkan baris per baris. Jangan "merapikan" rumus: urutan operasi floating-point harus sama
supaya hasil identik. Jangan memperbaiki bug Dart; pertahankan dan pindahkan komentar `// CATATAN:`.

## Target & alat

- **Rust 1.85** (`rust-version = "1.85"`, edition 2024). Jangan memakai API yang distabilkan setelah 1.85.
  (Boleh: `LazyLock`, `OnceLock`, `is_none_or`, `repeat_n`, let-else.)
- Satu crate `persis-times` (`use persis_times::...`). Tanpa dependency runtime; `serde` opsional (fitur `serde`).
- Wajib bersih: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- Fixture: `./scripts/fetch-fixtures.sh` (sekali) → `testdata/fixtures/`.
- Tanpa header file (aturan header hanya untuk Java). Komentar/rustdoc dalam Bahasa Indonesia, seperti godoc Go.
- `#![forbid(unsafe_code)]`.

## Struktur & penamaan

| Go | Rust |
|---|---|
| file `sun_function.go` | modul `src/sun_function.rs` (nama sama), didaftarkan di `src/lib.rs` di bagian areanya: `mod sun_function;` + `pub use sun_function::*;` |
| `type SunFunction struct{...}` | `pub struct SunFunction {...}` (nama tipe sama) |
| method `Jdkm(...)`, `SunGeocentricLongitude` | `jdkm(...)`, `sun_geocentric_longitude` (snake_case; akronim jadi satu kata: `DeltaT`→`delta_t`, `QOdeh`→`q_odeh`, `JdUT`→`jd_ut`) |
| method tak-ekspor | `fn` privat (atau `pub(crate)` bila dipakai modul lain) |
| class stateless dengan nilai nol (`var mf MathFunction`) | unit struct / struct `#[derive(Debug, Default, Clone, Copy)]`, method `&self`: `MathFunction.dhhm(...)` |
| utilitas static Go (`var VisibilityEngine visibilityEngine`) | unit struct dengan **fungsi asosiatif** tanpa `self`: `VisibilityEngine::q_odeh(...)` |
| fungsi paket `PrayerMethodCustom(...)` | fungsi asosiatif `PrayerMethod::custom(...)` |
| variabel/konstanta paket `PrayerMethodPersatuanIslam`, `NamaBulanHijriah` | konstanta asosiatif `PrayerMethod::PERSATUAN_ISLAM` bila bisa `const`, selain itu fungsi asosiatif; konstanta modul `NAMA_BULAN_HIJRIAH` |
| identifier tak-ekspor tingkat paket | `fn`/`const` privat di modulnya; bila dipakai modul lain `pub(crate)` |
| `NewFoo(...)` | `Foo::new(...)`; bila constructor kosong cukup `Default` |
| struct model (record Java) | `pub struct` dengan field `pub` snake_case + derive `Debug, Clone, PartialEq` (+ `Default` bila wajar) |
| `type SalatStatus string` + konstanta | `pub enum SalatStatus { Normal, ... }` + `fn value(self) -> &'static str` (nama Dart) dan serde rename ke nilai Dart |
| `interface SunLike` | `pub trait SunLike` (method `&mut self` bila implementasinya bercache); pakai `&mut dyn SunLike` atau generik |
| `ToJSON()`/`ToMap()` | impl `Serialize` manual di bawah `#[cfg(feature = "serde")]` yang menghasilkan bentuk yang sama |

- **Serde (wajib untuk setiap tipe publik yang dikembalikan):**
  ```rust
  #[derive(Debug, Clone, PartialEq)]
  #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
  #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
  pub struct Foo { pub jd_ut: f64, ... }
  ```
  Nama JSON **harus persis sama dengan tag json Go** (= kunci Dart di fixture). `rename_all = "camelCase"` dari nama
  snake_case sering tidak cocok untuk akronim (`jd_ut` → `jdUt`, padahal Dart `jdUT`); tambahkan
  `#[cfg_attr(feature = "serde", serde(rename = "jdUT"))]` per field bila berbeda. Field Go bertag `json:"-"` →
  `#[cfg_attr(feature = "serde", serde(skip))]`. Enum: `serde(rename = "...")` per varian ke nilai Dart.
- **Class Go bercache** (receiver pointer, field yang menyimpan hasil terakhir: `SunFunction`, `MoonLongitude`,
  `CalendarService`, ...) → method `&mut self`; `Default` tetap menghasilkan nilai siap pakai. Tulis di rustdoc
  bahwa cache disimpan per nilai. Field cache privat.
- **Tabel data** dimuat malas: `static FOO: LazyLock<FooTables> = LazyLock::new(|| FooTables { l001:
  data_table("MoonDataL001", "elpMpp02MtL0"), ... });` dengan `data_table` dari `crate::data_store` (mengembalikan
  `&'static Vec<Vec<f64>>`). Simpan referensi `&'static`, jangan disalin.
- Helper yang sudah ada (jangan dibuat ulang): `crate::dart::*` (lihat tabel di bawah), `crate::data_store::{data_set,
  data_table}`, `MathFunction` (`modulo` = `Mod` Go karena `mod` kata kunci), `JulianDay`, `DynamicalTime`,
  `SafeMath::*`, `TanggalHijriah`, `NilaiKalender`, `TimeScale`, `NAMA_BULAN_HIJRIAH`.

## API

- **Satu fungsi dengan daftar parameter terlengkap** (sama dengan Go). Tulis default Dart di rustdoc
  (`/// Default Dart: opt_result "HH:MM", ...`).
- Tipe: Go `float64` → `f64`; Go `int` → `i32` (tanggal, bulan, tahun, jumlah, kode opsi), atau `usize` hanya untuk
  indeks/panjang internal; Go `*float64`/`*int`/`*bool` → `Option<f64>`/`Option<i32>`/`Option<bool>`;
  `string` parameter → `&str`, kembalian → `String`; `[]T` parameter → `&[T]`, kembalian → `Vec<T>`;
  `map[string]T` → `HashMap<String, T>` atau, bila urutan berpengaruh, `Vec<(String, T)>`/struct.
- `any` (mis. `Jdkh`) → enum bertipe (`NilaiKalender`), didokumentasikan.
- `time.Time` (API nyaman Go) → `TanggalSipil { tahun, bulan, tanggal }` (tanpa dependency tanggal).
- Callback → `impl Fn(f64) -> f64` (atau `&dyn Fn` bila disimpan).
- **Error:** fungsi Go yang mengembalikan `error` → `Result<T, persis_times::Error>`. Tipe `Error` (enum
  `#[non_exhaustive]` dengan `impl std::error::Error + Display`) dibuat di `src/error.rs` oleh area pertama yang
  membutuhkannya (extras/Kastner: `Error::State(String)` dengan pesan `"Bad state: ..."`; input tidak valid:
  `Error::Argumen(String)`). Panic Go (crash ala Dart) → `panic!` lewat `dart_to_int`/`dart_index`/`atoi`.
  `recover` Go → `std::panic::catch_unwind` hanya bila Go memakai `recover` (tulis `// CATATAN:`). Harness
  menganggap `Err` **dan** panic sebagai "melempar".

## Semantik angka: WAJIB

| Go | Rust | Catatan |
|---|---|---|
| `dartMod(a, b)` | `dart_mod(a, b)` | Euclidean, hasil ≥ 0 |
| `math.Mod(a, b)` | `a % b` | `%` f64 Rust = fmod = `math.Mod` |
| `dartRound`, `dartIdiv`, `dartTrunc` | `dart_round`, `dart_idiv`, `dart_trunc` | |
| `dartToInt(x)` (hasil int) | `dart_to_int(x)` (i64) / `dart_index(x)` (usize untuk indeks) | panic untuk NaN/±Inf |
| `dartStr`, `jsStr`, `toFixed(x, n)` | `dart_str`, `js_str`, `to_fixed(x, n: usize)` | **jangan** `format!`/`to_string` untuk angka yang masuk ke output |
| `padStart`, `parseFloat`, `dartClamp`, `dartClampInt` | `pad_start(s, w, '0')`, `parse_float`, `dart_clamp`, `dart_clamp_int` | |
| `isFiniteNum(*float64)`, `isFinite(x)` | `is_finite_num(Option<f64>)`, `x.is_finite()` | |
| `math.Floor/Ceil/Abs/Sqrt/Sin/Cos/Tan/Asin/Acos/Atan/Atan2/Pow/Hypot/Log/Log10/Cbrt/Exp` | `x.floor()`, ..., `y.atan2(x)` (**urutan**: `math.Atan2(y, x)` → `y.atan2(x)`), `x.powf(y)` (jangan `powi`), `x.hypot(y)` | |
| `math.Min/Max` (NaN menular) | `js_min`/`js_max` | **jangan** `f64::min/max` (mengabaikan NaN) |
| `jsSign` | `js_sign` | |
| `math.Floor(x + 0.5)` (Java `Math.round`) | `(x + 0.5).floor()` | |
| `math.Pi` | `std::f64::consts::PI` | |
| `math.NaN()`, `math.Inf(1)`, `math.MaxFloat64` | `f64::NAN`, `f64::INFINITY`, `f64::MAX` | |
| `atoi(s)` | `atoi(s)` (i64) | panic seperti exception |
| `strconv.Itoa(i)` | `i.to_string()` | aman untuk bilangan bulat |
| `int(x)` | `x as i32` / `x as i64` | Rust `as` jenuh (NaN→0) sedangkan Go UB; bila x bisa NaN/Inf pakai `dart_to_int` |
| `float64(i)` | `f64::from(i)` / `i as f64` | di posisi yang sama dengan Go |
| `pick(c, a, b)` | `pick(c, a, b)` | |

- **FMA:** Rust tidak pernah menggabungkan `x*y + z` otomatis. Konversi `float64(...)` yang di Go berkomentar
  `// CATATAN Go: cegah FMA` cukup dihapus (tulis ulang ekspresinya biasa, komentarnya boleh dibuang).
- **Literal:** konstanta Go tak bertipe dihitung presisi tak terbatas lalu dibulatkan sekali; Rust menghitung
  ekspresi konstanta f64 operasi demi operasi. Untuk ekspresi berisi konstanta saja, hitung nilainya seperti Go
  (biasanya tulis literal hasil yang sama dengan Go) bila ada selisih. Bila ragu, bandingkan dengan Java (yang juga
  menghitung per operasi seperti Rust).
- **libm:** `f64::sin` dkk. memakai libm sistem (macOS libm vs glibc di CI), bukan fdlibm Java maupun math Go.
  Selisih ≤ 1 ULP ditampung toleransi 1e-9. Bila selisih membalik cabang (argumen `acos` keluar [-1, 1], null vs
  angka), pakai reduksi argumen ala fdlibm seperti `arah_kiblat_trig.go` Go (port file itu apa adanya).
  **CI menguji Linux (glibc) amd64 dan arm64 serta macOS**, jadi titik sensitif harus lolos di semuanya.

## String

- Go sudah memakai rune untuk teks berisi `°`, `’`, `”`: di Rust gunakan `chars()`/`char_indices()`; untuk teks
  ASCII, slicing byte aman.
- `strings.ToUpper` → `to_uppercase()` (Rust mengubah `ß` → `SS` seperti Java/JS; Go tidak — ikuti Java).
  `strings.ReplaceAll` → `replace`, `strings.Split` → `split(..).collect::<Vec<_>>()`.
- Regex Go: tulis ulang dengan pemrosesan string manual (tanpa dependency `regex`).

## Koleksi

- `slices.SortStableFunc` → `sort_by` (stabil). `sort.Slice` (tidak stabil) → `sort_by` juga (stabil lebih aman,
  tetapi bila Go/Java bergantung urutan tak-stabil, ikuti Java `List.sort` yang stabil).
- Pembanding f64: `a.partial_cmp(&b).unwrap_or(Ordering::Equal)` hanya bila Go/Java memakai `<` biasa; untuk
  `Double.compare` Java pakai `a.total_cmp(&b)`.

## Uji paritas

- Per area: `tests/<area>_parity.rs` berisi `mod common;` lalu `#[test] fn <area>_parity()` yang memanggil
  `run_parity("<area>", |fn_: &str, a: &Args| -> Hasil { match fn_ { ... _ => unknown(fn_) } })`.
  Terjemahkan dispatch dari `~/WebstormProjects/persis-times-go/<area>_parity_test.go` (termasuk serialisasi
  eksplisit dan opsi `markDegenerate`/toleransi khusus → `run_parity_with(area, dispatch, Opts { tol,
  canonical: Some(Box::new(mark_degenerate(...))) })`).
- Argumen: `a.d(i)` f64, `a.dn(i)` Option<f64>, `a.i(i)` i32, `a.in_(i)` Option<i32>, `a.s(i)`, `a.sn(i)`,
  `a.b(i)`, `a.bn(i)`, `a.map(i)` (serde_json Map), `a.list(i)`, `a.doubles(i)`, `a.is_null(i)`, `a.len()`.
- Hasil: `ok(&nilai)` menormalisasi lewat `Serialize` (NaN/±Inf → string seperti fixture). Bentuk JSON khusus
  dibangun dengan `serde_json::json!` di file uji. Service bercache: buat sekali di luar closure (`let mut s =
  ...;`) lalu pakai di closure `FnMut`.
- Jalankan satu area: `cargo test --test astro_parity` (tambahkan `--release` bila lambat; kode debug Rust jauh
  lebih lambat untuk deret VSOP/ELP).
