use crate::{KastnerMode, KastnerObserver, KastnerOptics};

/// Port `KastnerInput` (extras/kastner.ts): input perhitungan Kastner.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KastnerInput {
    /// Bulan Hijriah 1..12.
    pub bln_h: i32,
    /// Tahun Hijriah.
    pub thn_h: i32,
    /// Tambahan hari dari ijtimak.
    pub tambah_hari: i32,
    /// Jumlah menit setelah ghurub yang disimulasikan.
    pub jumlah_menit: i32,
    /// Mode pengamatan.
    pub mode: KastnerMode,
    /// Pengamat.
    pub obs: KastnerObserver,
    /// Optik untuk langit latar (VB: `fkl*`).
    pub sky: KastnerOptics,
    /// Optik untuk hilal (VB: `fkh*`).
    pub hilal: KastnerOptics,
}
