use std::fmt;

/// Tanggal Hijriah aritmetik (urfi), hasil [`JulianDay::jd_ke_hijriah`](crate::JulianDay::jd_ke_hijriah) /
/// [`JulianDay::cjdn_ke_hijriah`](crate::JulianDay::cjdn_ke_hijriah).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct TanggalHijriah {
    /// 1–30.
    pub tanggal: i32,
    /// 1–12.
    pub bulan: i32,
    /// Tahun Hijriah.
    pub tahun: i32,
    /// Lihat [`NAMA_BULAN_HIJRIAH`](crate::NAMA_BULAN_HIJRIAH).
    pub nama_bulan: String,
    /// Senin … Ahad.
    pub nama_hari: String,
    /// Legi, Pahing, Pon, Wage, Kliwon.
    pub pasaran: String,
}

impl TanggalHijriah {
    /// Mis. `"Rabu, 21 Jumadal Akhirah 1448"` (sama dengan `jdkh` tanpa optResult).
    pub fn format(&self) -> String {
        format!("{}, {} {} {}", self.nama_hari, self.tanggal, self.nama_bulan, self.tahun)
    }
}

impl fmt::Display for TanggalHijriah {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format())
    }
}
