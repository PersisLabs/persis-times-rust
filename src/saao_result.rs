/// Hasil [`VisibilityEngine::saao`](crate::VisibilityEngine::saao) (extras/visibility-engine.ts). Positif =
/// memenuhi.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SaaoResult {
    /// Alat optik.
    pub v1: f64,
    /// Mata telanjang.
    pub v2: f64,
}
