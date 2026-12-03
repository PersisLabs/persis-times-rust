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

mod dart;
mod data_store;
mod error;

pub use error::Error;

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
mod contact_circle;
mod extras_internal;
mod fase_bulan;
mod gerhana_bulan_peta;
mod hari_raya;
mod hari_raya_berikutnya;
mod ijtimak_geo;
mod kalender_key;
mod kastner;
mod kastner_calculator;
mod kastner_input;
mod kastner_mode;
mod kastner_observer;
mod kastner_optics;
mod kastner_result;
mod kurva_city;
mod kurva_kriteria;
mod kurva_meta;
mod kurva_point;
mod kurva_refs;
mod kurva_visib;
mod kurva_visib_params;
mod kurva_visib_result;
mod lat_batch_args;
mod lat_row_result;
mod moon_like;
mod moon_phase_event;
mod ramadan_helper;
mod rentang_ramadan;
mod saao_result;
mod sun_like;
mod sunset_time;
mod sunset_values;
mod tanggal_hari_raya;
mod titik_peta;
mod vincenty;
mod vincenty_result;
mod visibility_akurasi;
mod visibility_astro;
mod visibility_compute_params;
mod visibility_engine;
mod visibility_info;
mod visibility_method;
mod visibility_result;
mod zona_odeh;

pub use contact_circle::*;
pub use fase_bulan::*;
pub use gerhana_bulan_peta::*;
pub use hari_raya::*;
pub use hari_raya_berikutnya::*;
pub use ijtimak_geo::*;
pub use kalender_key::*;
pub use kastner::*;
pub use kastner_calculator::*;
pub use kastner_input::*;
pub use kastner_mode::*;
pub use kastner_observer::*;
pub use kastner_optics::*;
pub use kastner_result::*;
pub use kurva_city::*;
pub use kurva_kriteria::*;
pub use kurva_meta::*;
pub use kurva_point::*;
pub use kurva_refs::*;
pub use kurva_visib::*;
pub use kurva_visib_params::*;
pub use kurva_visib_result::*;
pub use lat_batch_args::*;
pub use lat_row_result::*;
pub use moon_like::*;
pub use moon_phase_event::*;
pub use ramadan_helper::*;
pub use rentang_ramadan::*;
pub use saao_result::*;
pub use sun_like::*;
pub use sunset_time::*;
pub use sunset_values::*;
pub use tanggal_hari_raya::*;
pub use titik_peta::*;
pub use vincenty::*;
pub use vincenty_result::*;
pub use visibility_akurasi::*;
pub use visibility_astro::*;
pub use visibility_compute_params::*;
pub use visibility_engine::*;
pub use visibility_info::*;
pub use visibility_method::*;
pub use visibility_result::*;
pub use zona_odeh::*;
