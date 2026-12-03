/// Port `SunResult` Dart (`model/sun/sun_result.dart`). Hasil SunService.calculate.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SunResult {
    pub jd: f64,
    pub delta_t: f64,
    // ── GEOSENTRIK ──
    pub geo_longitude_true: f64,
    pub geo_longitude_apparent: f64,
    pub geo_latitude_true: f64,
    pub geo_latitude_apparent: f64,
    pub geo_distance_km: f64,
    pub geo_distance_au: f64,
    pub geo_distance_er: f64,
    pub geo_right_ascension_apparent: f64,
    pub geo_declination_apparent: f64,
    pub geo_greenwich_hour_angle_apparent: f64,
    pub geo_local_hour_angle_apparent: f64,
    pub geo_azimuth_apparent: f64,
    pub geo_altitude_apparent: f64,
    pub geo_horizontal_parallax: f64,
    pub geo_semidiameter: f64,
    pub equation_of_time: f64,
    // ── TOPOSENTRIK ──
    pub topo_longitude_apparent: f64,
    pub topo_latitude_apparent: f64,
    pub topo_right_ascension_apparent: f64,
    pub topo_declination_apparent: f64,
    pub topo_greenwich_hour_angle_apparent: f64,
    pub topo_local_hour_angle_apparent: f64,
    pub topo_semidiameter_apparent: f64,
    pub topo_azimuth_apparent: f64,
    // Tinggi toposentrik tanpa atmosfer
    pub topo_altitude_upper_airless: f64,
    pub topo_altitude_center_airless: f64,
    pub topo_altitude_lower_airless: f64,
    // Tinggi toposentrik apparent
    pub topo_altitude_upper_apparent: f64,
    pub topo_altitude_center_apparent: f64,
    pub topo_altitude_lower_apparent: f64,
    // Tinggi toposentrik observed
    pub topo_altitude_upper_observed: f64,
    pub topo_altitude_center_observed: f64,
    pub topo_altitude_lower_observed: f64,
}
