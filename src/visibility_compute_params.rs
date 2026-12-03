/// Port `VisibilityComputeParams` (extras/visibility-engine.ts): parameter
/// [`VisibilityEngine::compute_visibility`](crate::VisibilityEngine::compute_visibility). Field opsional boleh
/// `None` (default: `lat_step` 3, `method` `"Odeh"`, `subuh_angle` −18, `akurasi` `"Akurasi Sedang"`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct VisibilityComputeParams {
    /// Bulan Hijriah.
    pub bln_h: i32,
    /// Tahun Hijriah.
    pub thn_h: i32,
    /// Tambahan hari dari ijtimak geosentris (0 = hari ijtimak).
    pub tbh_hari: i32,
    /// Jarak antar baris lintang (derajat); lintang 65° s/d −65°.
    pub lat_step: Option<f64>,
    /// Metode/kriteria (lihat [`VisibilityMethod`](crate::VisibilityMethod)).
    pub method: Option<String>,
    /// Sudut tinggi Matahari saat fajar/subuh (negatif).
    pub subuh_angle: Option<f64>,
    /// Akurasi (lihat [`VisibilityAkurasi`](crate::VisibilityAkurasi)).
    pub akurasi: Option<String>,
}
