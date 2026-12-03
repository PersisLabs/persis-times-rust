use crate::{EclipseEphemerisBody, LunarBesselianResult};

/// Satu entri daftar gerhana Bulan lokal per rentang tahun Hijriah (port `LunarEclipseLocalSummary` Dart,
/// lunar_eclipse_local_range_result.dart).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LunarEclipseLocalSummary {
    pub tahun_hijri: i32,
    pub bulan_hijri: i32,
    // Kontak gerhana (JD)
    pub p1: Option<f64>,
    pub u1: Option<f64>,
    pub u2: Option<f64>,
    pub mx: Option<f64>,
    pub u3: Option<f64>,
    pub u4: Option<f64>,
    pub p4: Option<f64>,
    // Altitude
    pub alt_p1: Option<f64>,
    pub alt_u1: Option<f64>,
    pub alt_u2: Option<f64>,
    pub alt_mx: Option<f64>,
    pub alt_u3: Option<f64>,
    pub alt_u4: Option<f64>,
    pub alt_p4: Option<f64>,
    // Azimut
    pub azm_p1: Option<f64>,
    pub azm_u1: Option<f64>,
    pub azm_u2: Option<f64>,
    pub azm_mx: Option<f64>,
    pub azm_u3: Option<f64>,
    pub azm_u4: Option<f64>,
    pub azm_p4: Option<f64>,
    // Durasi
    pub durasi_penumbral: Option<f64>,
    pub durasi_umbral: Option<f64>,
    pub durasi_total: Option<f64>,
    // Magnitudo
    pub magnitude_penumbral: Option<f64>,
    pub magnitude_umbral: Option<f64>,
    // Radius
    pub radius_penumbral: Option<f64>,
    pub radius_umbral: Option<f64>,
    // Delta T
    pub delta_t: Option<f64>,
    // Elemen Besselian
    pub besselian: Option<LunarBesselianResult>,
    // Data ephemeris saat puncak
    pub sun_data: Option<EclipseEphemerisBody>,
    pub moon_data: Option<EclipseEphemerisBody>,
    // Jenis gerhana
    pub jenis: String,
}
