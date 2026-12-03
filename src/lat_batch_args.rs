/// Port `LatBatchArgs` (extras/visibility-engine.ts): argumen
/// [`VisibilityEngine::process_lat_batch`](crate::VisibilityEngine::process_lat_batch).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LatBatchArgs {
    /// Tanggal Masehi.
    pub tgl_m: i32,
    /// Bulan Masehi.
    pub bln_m: i32,
    /// Tahun Masehi.
    pub thn_m: i32,
    /// Bulan Hijriah.
    pub bln_h: i32,
    /// Tahun Hijriah.
    pub thn_h: i32,
    /// JD ijtimak geosentris.
    pub jd_ijtimak_geo: f64,
    /// Metode (lihat [`VisibilityMethod`](crate::VisibilityMethod)); nilai lain (termasuk `""`) → tanpa zona.
    pub method: String,
    /// Akurasi (`None` → `"Akurasi Sedang"`).
    pub akurasi: Option<String>,
    /// Daftar lintang.
    pub lat_list: Vec<f64>,
}
