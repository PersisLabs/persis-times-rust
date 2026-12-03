/// Port `TitikPeta` (extras/gerhana-bulan-peta.ts): titik peta (derajat). Juga dipakai untuk
/// [`VisibilityResult::first_visible_coord`](crate::VisibilityResult::first_visible_coord).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct TitikPeta {
    /// Lintang.
    pub lat: f64,
    /// Bujur.
    pub lon: f64,
}
