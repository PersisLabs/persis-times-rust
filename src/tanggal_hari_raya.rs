/// Port `TanggalHariRaya` (extras/hari-raya.ts): satu tanggal hari raya (TS memperluas `TanggalSipil`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct TanggalHariRaya {
    /// Tahun Masehi.
    pub tahun: i32,
    /// 1–12.
    pub bulan: i32,
    /// 1–31.
    pub tanggal: i32,
    /// CJDN tanggal itu.
    pub cjdn: i64,
    /// Format `yyyy-MM-ddT00:00:00.000`.
    pub iso: String,
}
