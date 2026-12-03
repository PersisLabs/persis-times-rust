use crate::{EclipseEphemerisBody, LunarBesselianResult};

/// Satu entri daftar gerhana Bulan global per rentang tahun Hijriah (port `LunarEclipseGlobalSummary` Dart,
/// lunar_eclipse_global_range_result.dart).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LunarEclipseGlobalSummary {
    pub tahun_hijri: i32,
    pub bulan_hijri: i32,
    pub p1: Option<f64>,
    pub u1: Option<f64>,
    pub u2: Option<f64>,
    pub mx: Option<f64>,
    pub u3: Option<f64>,
    pub u4: Option<f64>,
    pub p4: Option<f64>,
    pub durasi_penumbral: Option<f64>,
    pub durasi_umbral: Option<f64>,
    pub durasi_total: Option<f64>,
    pub besselian: Option<LunarBesselianResult>,
    pub sun: Option<EclipseEphemerisBody>,
    pub moon: Option<EclipseEphemerisBody>,
    pub jenis: String,
}
