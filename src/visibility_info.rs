/// Bagian info dari [`VisibilityResult`](crate::VisibilityResult) (extras/visibility-engine.ts).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct VisibilityInfo {
    /// JD ijtimak geosentris.
    pub jd_ijtimak: f64,
    /// Tanggal Masehi hitung.
    pub tgl_m: i32,
    /// Bulan Masehi hitung.
    pub bln_m: i32,
    /// Tahun Masehi hitung.
    pub thn_m: i32,
    /// JD (UT) fajar Selandia Baru (hanya IR Turki/KHGT).
    #[cfg_attr(feature = "serde", serde(rename = "jdFajarNZ"))]
    pub jd_fajar_nz: Option<f64>,
    /// Ijtimak sebelum fajar NZ (hanya IR Turki/KHGT).
    #[cfg_attr(feature = "serde", serde(rename = "ijtimakSebelumFajarNZ"))]
    pub ijtimak_sebelum_fajar_nz: Option<bool>,
}
