/// Port `KurvaKriteria` (extras/kurva-visib.ts): definisi kurva kriteria (tanpa atribut warna/gaya).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KurvaKriteria {
    /// Id.
    pub id: String,
    /// Label.
    pub label: String,
    /// Label pendek.
    pub short_label: String,
    /// Syarat tinggi (sumbu tinggi mar'i); `None` = tanpa syarat tinggi.
    pub alt_mari: Option<f64>,
    /// Syarat elongasi.
    pub elong: f64,
    /// `true`: elongasi geosentris.
    pub geo_elong: bool,
}
