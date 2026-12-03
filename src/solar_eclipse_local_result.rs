use crate::{EclipseEphemerisBody, SolarBesselianResult};

/// Hasil hisab gerhana Matahari lokal (port `SolarEclipseLocalResult`, persis_times
/// `lib/src/model/solar_eclipse/solar_eclipse_local_result.dart`): kontak U1–U4, azimut/altitude, magnitudo,
/// obskurasi, durasi. Waktu dalam JD.
///
/// Field `None` = field opsional Dart yang tidak diisi.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SolarEclipseLocalResult {
    pub ada: bool,
    pub keterangan: String,
    pub besselian: Option<SolarBesselianResult>,
    #[cfg_attr(feature = "serde", serde(rename = "u1TD"))]
    pub u1_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u2TD"))]
    pub u2_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "mxTD"))]
    pub mx_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u3TD"))]
    pub u3_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u4TD"))]
    pub u4_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u1UT"))]
    pub u1_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u2UT"))]
    pub u2_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "mxUT"))]
    pub mx_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u3UT"))]
    pub u3_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u4UT"))]
    pub u4_ut: Option<f64>,
    pub alt_u1: Option<f64>,
    pub alt_u2: Option<f64>,
    pub alt_mx: Option<f64>,
    pub alt_u3: Option<f64>,
    pub alt_u4: Option<f64>,
    pub azm_u1: Option<f64>,
    pub azm_u2: Option<f64>,
    pub azm_mx: Option<f64>,
    pub azm_u3: Option<f64>,
    pub azm_u4: Option<f64>,
    pub sun_ephemeris: Option<EclipseEphemerisBody>,
    pub moon_ephemeris: Option<EclipseEphemerisBody>,
    pub magnitude: Option<f64>,
    pub obscuration: Option<f64>,
    pub jenis: String,
    pub durasi_gerhana: Option<f64>,
    pub durasi_totalitas: Option<f64>,
}
