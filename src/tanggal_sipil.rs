/// Port `TanggalSipil` (extras/internal.ts): tanggal sipil tanpa jam dan tanpa zona waktu. Dipakai API nyaman
/// sebagai pengganti `time.Time` Go.
///
/// ```
/// use persis_times::TanggalSipil;
/// let t = TanggalSipil::new(2026, 12, 2);
/// assert_eq!((t.tahun, t.bulan, t.tanggal), (2026, 12, 2));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct TanggalSipil {
    /// Mis. 2026.
    pub tahun: i32,
    /// 1–12.
    pub bulan: i32,
    /// 1–31.
    pub tanggal: i32,
}

impl TanggalSipil {
    /// Tanggal dari tahun, bulan (1–12), tanggal (1–31).
    pub const fn new(tahun: i32, bulan: i32, tanggal: i32) -> TanggalSipil {
        TanggalSipil { tahun, bulan, tanggal }
    }
}
