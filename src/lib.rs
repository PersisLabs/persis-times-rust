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
mod eclipse_contact;
mod eclipse_contact_global;
mod eclipse_ephemeris;
mod eclipse_ephemeris_body;
mod eclipse_ephemeris_body_global;
mod eclipse_ephemeris_global;
mod moon_data_geo;
mod moon_data_topo;
mod moon_distance;
mod moon_function;
mod moon_latitude;
mod moon_longitude;
mod moon_result;
mod nutation_and_obliquity;
mod sun_data_geo;
mod sun_data_topo;
mod sun_function;
mod sun_result;

pub use eclipse_contact::*;
pub use eclipse_contact_global::*;
pub use eclipse_ephemeris::*;
pub use eclipse_ephemeris_body::*;
pub use eclipse_ephemeris_body_global::*;
pub use eclipse_ephemeris_global::*;
pub use moon_data_geo::*;
pub use moon_data_topo::*;
pub use moon_distance::*;
pub use moon_function::*;
pub use moon_latitude::*;
pub use moon_longitude::*;
pub use moon_result::*;
pub use nutation_and_obliquity::*;
pub use sun_data_geo::*;
pub use sun_data_topo::*;
pub use sun_function::*;
pub use sun_result::*;

// == meeus ==
mod moon_calculator;
mod nutation_calculator;
mod sun_calculator;

pub use moon_calculator::*;
pub use nutation_calculator::*;
pub use sun_calculator::*;

// == salat + kalender + efemeris ==
mod calendar_service;
mod ihtiyath;
mod lokasi;
mod lokasi2;
mod moon_service;
mod prayer_method;
mod salat_daily_result;
mod salat_harian;
mod salat_service;
mod salat_status;
mod salat_value;
mod sun_service;
mod tanggal_sipil;
mod waktu_salat;

pub use calendar_service::*;
pub use ihtiyath::*;
pub use lokasi::*;
pub use lokasi2::*;
pub use moon_service::*;
pub use prayer_method::*;
pub use salat_daily_result::*;
pub use salat_harian::*;
pub use salat_service::*;
pub use salat_status::*;
pub use salat_value::*;
pub use sun_service::*;
pub use tanggal_sipil::*;
pub use waktu_salat::*;

// == hisab (kiblat, awal bulan, peta visibilitas) ==
mod arah_kiblat;
mod arah_kiblat_trig;
mod hilal_data;
mod hisab_awal_bulan_result;
mod hisab_awal_bulan_service;
mod peta_visibilitas_hilal_result;
mod peta_visibilitas_service;
mod qibla_daily_result;
mod qibla_daily_shadow;
mod qibla_event_result;
mod qibla_moon_yearly_event;
mod qibla_moon_yearly_result;
mod qibla_result;
mod qibla_service;
mod qibla_yearly_event;
mod qibla_yearly_result;

pub use arah_kiblat::*;
pub use hilal_data::*;
pub use hisab_awal_bulan_result::*;
pub use hisab_awal_bulan_service::*;
pub use peta_visibilitas_hilal_result::*;
pub use peta_visibilitas_service::*;
pub use qibla_daily_result::*;
pub use qibla_daily_shadow::*;
pub use qibla_event_result::*;
pub use qibla_moon_yearly_event::*;
pub use qibla_moon_yearly_result::*;
pub use qibla_result::*;
pub use qibla_service::*;
pub use qibla_yearly_event::*;
pub use qibla_yearly_result::*;

// == gerhana Bulan ==
mod lunar_besselian_result;
mod lunar_eclipse_global_result;
mod lunar_eclipse_global_summary;
mod lunar_eclipse_local_result;
mod lunar_eclipse_local_summary;
mod lunar_eclipse_service;

pub use lunar_besselian_result::*;
pub use lunar_eclipse_global_result::*;
pub use lunar_eclipse_global_summary::*;
pub use lunar_eclipse_local_result::*;
pub use lunar_eclipse_local_summary::*;
pub use lunar_eclipse_service::*;

// == gerhana Matahari ==
mod solar_besselian_result;
mod solar_eclipse_global_result;
mod solar_eclipse_global_summary;
mod solar_eclipse_local_result;
mod solar_eclipse_local_summary;
mod solar_eclipse_service;
mod solar_eclipse_service_contacts;
mod solar_eclipse_service_global;
mod solar_eclipse_service_range;

pub use solar_besselian_result::*;
pub use solar_eclipse_global_result::*;
pub use solar_eclipse_global_summary::*;
pub use solar_eclipse_local_result::*;
pub use solar_eclipse_local_summary::*;
pub use solar_eclipse_service::*;

// == extras ==
