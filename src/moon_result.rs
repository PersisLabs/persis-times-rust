/// Port `MoonResult` Dart (`model/moon/moon_result.dart`). Hasil MoonService.calculate.
///
/// `jd_moon_rise`/`jd_moon_transit`/`jd_moon_set`: JD terbit/transit/terbenam Bulan; `None` bila moonTransitRiseSet = 0.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct MoonResult {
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
    pub geo_phase_angle: f64,
    pub geo_illuminated_fraction: f64,
    pub geo_bright_limb_angle: f64,
    pub geo_sun_elongation: f64,
    // ── TOPOSENTRIK ──
    pub topo_longitude_apparent: f64,
    pub topo_latitude_apparent: f64,
    pub topo_right_ascension_apparent: f64,
    pub topo_declination_apparent: f64,
    pub topo_greenwich_hour_angle_apparent: f64,
    pub topo_local_hour_angle_apparent: f64,
    pub topo_semidiameter_apparent: f64,
    pub topo_phase_angle_apparent: f64,
    pub topo_illuminated_fraction_apparent: f64,
    pub topo_bright_limb_angle_apparent: f64,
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
    // Elongasi Bulan–Matahari toposentrik (apparent).
    pub topo_sun_elongation_apparent: f64,
    pub jd_moon_rise: Option<f64>,
    pub jd_moon_transit: Option<f64>,
    pub jd_moon_set: Option<f64>,
}
