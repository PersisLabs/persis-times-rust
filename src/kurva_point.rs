/// Port `KurvaPoint` (extras/kurva-visib.ts): posisi hilal saat ghurub di satu lokasi (`_CityPoint`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KurvaPoint {
    /// Kunci lokasi.
    pub key: String,
    /// Nama.
    pub name: String,
    /// Provinsi/negara.
    pub prov: String,
    /// Beda azimut Bulan − Matahari (toposentris), dinormalkan ke (−180, 180].
    pub daz: f64,
    /// Tinggi hakiki (toposentris, tanpa refraksi) pusat Bulan.
    pub alt_topo: f64,
    /// Tinggi mar'i pusat Bulan.
    pub alt_mari: f64,
    /// Elongasi geosentris.
    pub elo_geo: f64,
    /// Elongasi toposentris.
    pub elo_topo: f64,
    /// Tinggi hakiki pusat Matahari.
    pub sun_alt: f64,
    /// Tinggi mar'i pusat Matahari.
    pub sun_mari: f64,
    /// Semidiameter Bulan.
    pub moon_sd: f64,
    /// Semidiameter Matahari.
    pub sun_sd: f64,
    /// Paralaks tinggi Bulan (derajat).
    pub par: f64,
    /// `true` bila ghurub terjadi sebelum ijtimak geosentris.
    pub belum: bool,
}
