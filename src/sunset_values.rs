/// Port `SunsetValues` (extras/visibility-engine.ts): semua nilai astronomis saat ghurub yang dipakai kriteria.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SunsetValues {
    /// Tinggi toposentris pusat Bulan tanpa refraksi (`htc`).
    pub moon_alt_topo: f64,
    /// Tinggi mar'i (observed) Bulan (`htoc`).
    pub moon_alt_mari: f64,
    /// Tinggi geosentris Bulan.
    pub moon_alt_geo: f64,
    /// Tinggi toposentris Matahari.
    pub sun_alt_topo: f64,
    /// ARCV Odeh (toposentris) = moon_alt_topo + |sun_alt_topo|.
    pub arcv: f64,
    /// ARCV Yallop (geosentris) = moon_alt_geo − sun_alt_geo.
    pub arcv_geo: f64,
    /// |Az Bulan − Az Matahari| toposentris.
    pub daz: f64,
    /// Elongasi geosentris (ARCL Yallop).
    pub elo_geo: f64,
    /// W Odeh (menit busur): SD_topo × (1 − cos ARCL_topo) × 60.
    pub w: f64,
    /// W' Yallop: SD_topo × (1 − cos ARCL_geo) × 60.
    pub w_yallop: f64,
}
