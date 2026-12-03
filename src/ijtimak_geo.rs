/// Hasil [`VisibilityEngine::pre_hitung_ijtimak`](crate::VisibilityEngine::pre_hitung_ijtimak)
/// (extras/visibility-engine.ts).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct IjtimakGeo {
    /// JD ijtimak geosentris.
    pub jd_ijtimak: f64,
    /// ΔT (detik) yang dipakai.
    pub delta_t: f64,
}
