/// Port `SunDataTopo` Dart (`model/sun/sun_data_topo.dart`). Data toposentrik Matahari.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SunDataTopo {
    pub longitude_apparent: f64,
    pub latitude_apparent: f64,
    pub right_ascension: f64,
    pub declination: f64,
    pub azimuth: f64,
    pub altitude_airless_upper: f64,
    pub altitude_airless_center: f64,
    pub altitude_airless_lower: f64,
    pub altitude_apparent_upper: f64,
    pub altitude_apparent_center: f64,
    pub altitude_apparent_lower: f64,
    // CATATAN: ejaan "Observered" dipertahankan sesuai Dart.
    pub altitude_observered_upper: f64,
    pub altitude_observered_center: f64,
    pub altitude_observered_lower: f64,
    pub semidiameter: f64,
    pub greenwich_hour_angle: f64,
    pub local_hour_angle: f64,
}
