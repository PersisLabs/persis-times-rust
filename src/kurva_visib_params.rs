use crate::KurvaCity;

/// Port `KurvaVisibParams` (extras/kurva-visib.ts): parameter
/// [`KurvaVisib::compute_kurva_visib`](crate::KurvaVisib::compute_kurva_visib).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KurvaVisibParams {
    /// Bulan Hijriah.
    pub bln_h: i32,
    /// Tahun Hijriah.
    pub thn_h: i32,
    /// Tambahan hari dari ijtimak.
    pub tbh_hari: i32,
    /// Daftar lokasi.
    pub cities: Vec<KurvaCity>,
}
