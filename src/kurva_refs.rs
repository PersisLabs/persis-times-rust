/// Port `KurvaRefs` (extras/kurva-visib.ts): nilai acuan diagram (rata-rata lokasi).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KurvaRefs {
    /// Tinggi hakiki Matahari.
    pub sun_alt: f64,
    /// Tinggi mar'i Matahari.
    pub sun_mari: f64,
    /// Paralaks tinggi Bulan.
    pub delta: f64,
    /// Semidiameter Bulan.
    pub moon_sd: f64,
    /// Semidiameter Matahari.
    pub sun_sd: f64,
}
