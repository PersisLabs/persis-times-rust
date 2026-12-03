/// Hasil [`VisibilityEngine::calc_sunset`](crate::VisibilityEngine::calc_sunset) (extras/visibility-engine.ts): JD
/// ghurub (UT) dan ΔT (detik) iterasi terakhir.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SunsetTime {
    /// JD (UT) ghurub.
    pub jd_sunset: f64,
    /// ΔT (detik).
    pub dlt_t: f64,
}
