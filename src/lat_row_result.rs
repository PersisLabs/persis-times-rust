/// Port `LatRowResult` (extras/visibility-engine.ts): hasil satu baris lintang.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LatRowResult {
    /// Lintang.
    pub lat: f64,
    /// Batas bujur per zona (urutan sesuai ambang metode); 180 = seluruh baris, `None` = kosong.
    pub zones: Vec<Option<f64>>,
    /// Batas kurva merah (zona tak mungkin terlihat, di sisi timur).
    pub merah: Option<f64>,
    /// Batas garis ketinggian 0–5°.
    pub alt_lines: Vec<Option<f64>>,
    /// Bujur ghurub = 00:00 UT (hanya IR Turki/KHGT, selain itu `None`).
    #[cfg_attr(feature = "serde", serde(rename = "sunset00UT"))]
    pub sunset00_ut: Option<f64>,
}
