/// Port `MoonPhaseEvent` (extras/fase-bulan.ts). Tanggal & jam dalam waktu lokal `tm_zn`.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct MoonPhaseEvent {
    /// Tahun Masehi.
    pub tahun: i32,
    /// Bulan Masehi.
    pub bulan: i32,
    /// Tanggal.
    pub tanggal: i32,
    /// Jam desimal lokal.
    pub hour: f64,
    /// 1 = Bulan Baru, 2 = Kuartir Pertama, 3 = Purnama, 4 = Kuartir Akhir (lihat
    /// [`NAMA_FASE_BULAN`](crate::NAMA_FASE_BULAN)).
    pub kind: i32,
    /// JD (UT) peristiwa.
    #[cfg_attr(feature = "serde", serde(rename = "jdUT"))]
    pub jd_ut: f64,
}
