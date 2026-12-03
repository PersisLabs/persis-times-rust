use crate::{EclipseEphemerisBody, LunarBesselianResult};

/// Hasil gerhana Bulan untuk lokasi pengamat (port `LunarEclipseLocalResult` Dart). Kontak dalam JD; azimut/altitude
/// Bulan toposentrik pada tiap kontak; `None` bila kontak tersebut tidak terjadi.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LunarEclipseLocalResult {
    pub is_valid: bool,
    pub ada: bool,
    pub p1: Option<f64>,
    pub u1: Option<f64>,
    pub u2: Option<f64>,
    pub mx: Option<f64>,
    pub u3: Option<f64>,
    pub u4: Option<f64>,
    pub p4: Option<f64>,
    pub azm_p1: Option<f64>,
    pub azm_u1: Option<f64>,
    pub azm_u2: Option<f64>,
    pub azm_mx: Option<f64>,
    pub azm_u3: Option<f64>,
    pub azm_u4: Option<f64>,
    pub azm_p4: Option<f64>,
    pub alt_p1: Option<f64>,
    pub alt_u1: Option<f64>,
    pub alt_u2: Option<f64>,
    pub alt_mx: Option<f64>,
    pub alt_u3: Option<f64>,
    pub alt_u4: Option<f64>,
    pub alt_p4: Option<f64>,
    pub durasi_penumbral: Option<f64>,
    pub durasi_umbral: Option<f64>,
    pub durasi_total: Option<f64>,
    pub magnitude_penumbral: Option<f64>,
    pub magnitude_umbral: Option<f64>,
    pub radius_penumbral: Option<f64>,
    pub radius_umbral: Option<f64>,
    pub delta_t: Option<f64>,
    pub besselian: Option<LunarBesselianResult>,
    pub sun: Option<EclipseEphemerisBody>,
    pub moon: Option<EclipseEphemerisBody>,
    pub jenis: String,
}
