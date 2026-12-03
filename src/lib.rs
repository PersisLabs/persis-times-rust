//! # persis-times
//!
//! Port Rust dari library Dart [`persis_times`](https://pub.dev/packages/persis_times) v1.0.47, mesin hisab
//! aplikasi **PERSIS TIMES** (Dewan Hisab dan Rukyat PP Persatuan Islam): posisi Matahari VSOP87D & Bulan
//! ELPMPP02, waktu salat, arah kiblat, kalender Hijriah (MABIMS, Wujudul Hilal, Ummul Qura, Turki/KHGT), hisab
//! awal bulan, visibilitas hilal, serta gerhana Bulan dan Matahari.
//!
//! Hasilnya diuji paritas terhadap package Dart asli dengan fixture
//! [persis-times-fixtures](https://github.com/PersisLabs/persis-times-fixtures).
//!
//! Konvensi: nama tipe sama dengan versi Dart/Go, nama method dan field `snake_case`
//! (`waktuSalatHarian` → `waktu_salat_harian`). Parameter opsional Dart ditulis lengkap; yang boleh kosong
//! bertipe `Option`. Fitur `serde` menambahkan `Serialize`/`Deserialize` dengan nama field sama dengan Dart.

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

#[allow(dead_code)] // TODO port: hapus setelah semua modul memakai helper Dart.
mod dart;
#[allow(dead_code)] // TODO port: hapus setelah modul astro memakai tabel.
mod data_store;

// == dasar ==
mod dynamical_time;
mod julian_day;
mod math_function;
mod safe_math;
mod tanggal_hijriah;
mod time_scale;

pub use dynamical_time::*;
pub use julian_day::*;
pub use math_function::*;
pub use safe_math::*;
pub use tanggal_hijriah::*;
pub use time_scale::*;

// == astro (VSOP87D, ELPMPP02, nutasi) + model bersama ==

// == meeus ==
mod moon_calculator;
mod nutation_calculator;
mod sun_calculator;

pub use moon_calculator::*;
pub use nutation_calculator::*;
pub use sun_calculator::*;

// == salat + kalender + efemeris ==

// == hisab (kiblat, awal bulan, peta visibilitas) ==

// == gerhana Bulan ==

// == gerhana Matahari ==

// == extras ==
