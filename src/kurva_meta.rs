/// Port `KurvaMeta` (extras/kurva-visib.ts): metadata judul diagram.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KurvaMeta {
    /// Nama bulan Hijriah + tahun.
    pub bulan: String,
    /// Tanggal ijtimak (WIB).
    pub ijtimak_date: String,
    /// Jam ijtimak (WIB).
    pub ijtimak_time: String,
    /// Tanggal hitung (WIB).
    pub hitung_date: String,
}
