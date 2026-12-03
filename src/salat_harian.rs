use crate::{SalatDailyResult, TanggalSipil};

/// Satu baris jadwal salat dari [`SalatService::jadwal_salat`](crate::SalatService::jadwal_salat).
///
/// Tanggal mengikuti kalender Masehi library: Gregorian sejak 15 Oktober 1582, Julian sebelumnya. Tahun astronomis
/// (0 = 1 SM). `jd` = Julian Day tengah hari lokal tanggal tersebut.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SalatHarian {
    /// 1–31.
    pub tanggal: i32,
    /// 1–12.
    pub bulan: i32,
    pub tahun: i32,
    pub jd: f64,
    pub waktu: SalatDailyResult,
}

impl SalatHarian {
    /// Tanggal baris ini sebagai [`TanggalSipil`] (apa adanya, tanpa normalisasi kalender).
    ///
    /// CATATAN Rust: Go mengembalikan `time.Time` Gregorian proleptik (tanggal Julian sebelum 1582 yang tidak ada
    /// di Gregorian dinormalisasi); di sini nilainya sama persis dengan `tahun`/`bulan`/`tanggal`.
    pub fn tanggal_masehi(&self) -> TanggalSipil {
        TanggalSipil::new(self.tahun, self.bulan, self.tanggal)
    }
}
