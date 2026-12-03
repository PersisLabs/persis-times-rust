/// Port `PetaVisibilitasHilalResult` Dart (`model/awal_bulan/peta_visibilitas_hilal_result.dart`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct PetaVisibilitasHilalResult {
    pub geojd_ijtimak: f64,
    #[cfg_attr(feature = "serde", serde(rename = "sunsetJD"))]
    pub sunset_jd: f64,
    // Parameter dasar
    pub elong_geo: f64,
    pub elongasi: f64,
    pub arcv: f64,
    pub daz: f64,
    pub crescent_width: f64,
    pub moon_altitude: f64,
    pub moon_topo_altitude_obs_center: f64,
    pub moon_geo_altitude: f64,
    pub moon_lower_limb_altitude: f64,
    // Kriteria Odeh
    pub q_odeh: f64,
    pub zona_odeh: String,
    // Kriteria Yallop
    pub w_prime: f64,
    pub q_yallop: f64,
    pub zona_yallop: String,
    // Kriteria SAAO
    pub dalt1: f64,
    pub dalt2: f64,
    pub saao_status: String,
    // Kriteria Maunder
    pub maunder_minimum: f64,
    pub maunder_visible: bool,
    // Kriteria Bruin
    pub bruin_minimum: f64,
    pub bruin_visible: bool,
    // Kriteria IR MABIMS
    pub mabims_visible: bool,
    pub mabims_status: String,
    // Kriteria Turki/KHGT
    pub turki_visible: bool,
    pub turki_status: String,
}
