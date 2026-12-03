use crate::{EclipseEphemerisBodyGlobal, SolarBesselianResult};

/// Ringkasan gerhana Matahari global per bulan Hijriah (port `SolarEclipseGlobalSummary`, persis_times
/// `lib/src/model/solar_eclipse/solar_eclipse_global_range_result.dart`); hasil
/// [`SolarEclipseService::solar_eclipse_global_range_hijri`](crate::SolarEclipseService::solar_eclipse_global_range_hijri).
///
/// Field `None` = field opsional Dart yang tidak diisi.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SolarEclipseGlobalSummary {
    pub tahun_hijri: i32,
    pub bulan_hijri: i32,
    #[cfg_attr(feature = "serde", serde(rename = "p1TD"))]
    pub p1_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u1TD"))]
    pub u1_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "c1TD"))]
    pub c1_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u2TD"))]
    pub u2_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "p2TD"))]
    pub p2_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "mxTD"))]
    pub mx_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "p3TD"))]
    pub p3_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u3TD"))]
    pub u3_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "c2TD"))]
    pub c2_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u4TD"))]
    pub u4_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "p4TD"))]
    pub p4_td: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "p1UT"))]
    pub p1_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u1UT"))]
    pub u1_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "c1UT"))]
    pub c1_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u2UT"))]
    pub u2_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "p2UT"))]
    pub p2_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "mxUT"))]
    pub mx_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "p3UT"))]
    pub p3_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u3UT"))]
    pub u3_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "c2UT"))]
    pub c2_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "u4UT"))]
    pub u4_ut: Option<f64>,
    #[cfg_attr(feature = "serde", serde(rename = "p4UT"))]
    pub p4_ut: Option<f64>,
    pub lon_p1: Option<f64>,
    pub lon_u1: Option<f64>,
    pub lon_c1: Option<f64>,
    pub lon_u2: Option<f64>,
    pub lon_p2: Option<f64>,
    pub lon_mx: Option<f64>,
    pub lon_p3: Option<f64>,
    pub lon_u3: Option<f64>,
    pub lon_c2: Option<f64>,
    pub lon_u4: Option<f64>,
    pub lon_p4: Option<f64>,
    pub lat_p1: Option<f64>,
    pub lat_u1: Option<f64>,
    pub lat_c1: Option<f64>,
    pub lat_u2: Option<f64>,
    pub lat_p2: Option<f64>,
    pub lat_mx: Option<f64>,
    pub lat_p3: Option<f64>,
    pub lat_u3: Option<f64>,
    pub lat_c2: Option<f64>,
    pub lat_u4: Option<f64>,
    pub lat_p4: Option<f64>,
    pub azm_p1: Option<f64>,
    pub azm_u1: Option<f64>,
    pub azm_c1: Option<f64>,
    pub azm_u2: Option<f64>,
    pub azm_p2: Option<f64>,
    pub azm_mx: Option<f64>,
    pub azm_p3: Option<f64>,
    pub azm_u3: Option<f64>,
    pub azm_c2: Option<f64>,
    pub azm_u4: Option<f64>,
    pub azm_p4: Option<f64>,
    pub alt_p1: Option<f64>,
    pub alt_u1: Option<f64>,
    pub alt_c1: Option<f64>,
    pub alt_u2: Option<f64>,
    pub alt_p2: Option<f64>,
    pub alt_mx: Option<f64>,
    pub alt_p3: Option<f64>,
    pub alt_u3: Option<f64>,
    pub alt_c2: Option<f64>,
    pub alt_u4: Option<f64>,
    pub alt_p4: Option<f64>,
    pub magnitude: Option<f64>,
    pub durasi_totalitas: Option<f64>,
    pub lebar: Option<f64>,
    pub jenis: String,
    pub besselian: Option<SolarBesselianResult>,
    pub sun_ephemeris: Option<EclipseEphemerisBodyGlobal>,
    pub moon_ephemeris: Option<EclipseEphemerisBodyGlobal>,
}
