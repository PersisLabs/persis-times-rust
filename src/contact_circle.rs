use crate::TitikPeta;

/// Port `ContactCircle` (extras/gerhana-bulan-peta.ts): satu lingkaran kontak gerhana Bulan.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct ContactCircle {
    /// `p1`, `u1`, `u2`, `mx`, `u3`, `u4`, `p4`.
    pub key: String,
    /// Titik lingkaran.
    pub points: Vec<TitikPeta>,
}
