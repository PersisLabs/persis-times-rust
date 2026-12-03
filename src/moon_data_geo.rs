/// Port `MoonDataGeo` Dart (`model/moon/moon_data_geo.dart`). Data geosentrik Bulan.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct MoonDataGeo {
    pub longitude_true: f64,
    pub longitude_apparent: f64,
    pub latitude_true: f64,
    pub latitude_apparent: f64,
    pub right_ascension: f64,
    pub declination: f64,
    #[cfg_attr(feature = "serde", serde(rename = "distanceAU"))]
    pub distance_au: f64,
    pub distance_km: f64,
    #[cfg_attr(feature = "serde", serde(rename = "distanceER"))]
    pub distance_er: f64,
    pub greenwich_hour_angle: f64,
    pub local_hour_angle: f64,
    pub horizontal_parallax: f64,
    pub semidiameter: f64,
    pub azimuth: f64,
    pub altitude: f64,
    pub phase_angle: f64,
    pub disk_illumination_fraction: f64,
    pub bright_limb_angle: f64,
}
