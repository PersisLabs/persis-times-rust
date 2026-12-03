use crate::{KurvaMeta, KurvaPoint};

/// Hasil [`KurvaVisib::compute_kurva_visib`](crate::KurvaVisib::compute_kurva_visib) (extras/kurva-visib.ts).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KurvaVisibResult {
    /// Posisi hilal per lokasi (lokasi yang gagal dihitung dilewati).
    pub points: Vec<KurvaPoint>,
    /// Metadata judul, atau `None` bila tidak ada lokasi yang berhasil.
    pub meta: Option<KurvaMeta>,
}
