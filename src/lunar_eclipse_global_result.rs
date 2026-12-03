use crate::{EclipseEphemerisBody, LunarBesselianResult};

/// Hasil gerhana Bulan global/geosentrik (port `LunarEclipseGlobalResult` Dart). Kontak dalam JD; `None` bila
/// kontak tersebut tidak terjadi.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LunarEclipseGlobalResult {
    pub is_valid: bool,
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
    pub magnitude_penumbral: Option<f64>,
    pub magnitude_umbral: Option<f64>,
    pub radius_penumbral: Option<f64>,
    pub radius_umbral: Option<f64>,
    pub besselian: Option<LunarBesselianResult>,
    pub sun: Option<EclipseEphemerisBody>,
    pub moon: Option<EclipseEphemerisBody>,
    pub jenis: String,
}
