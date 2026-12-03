use crate::SalatValue;

/// Port `SalatDailyResult` (persis_times/lib/src/model/salat/salat_daily_result.dart).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SalatDailyResult {
    pub subuh: SalatValue,
    pub syuruk: SalatValue,
    pub duha: SalatValue,
    pub zuhur: SalatValue,
    pub asar: SalatValue,
    pub magrib: SalatValue,
    pub isya: SalatValue,
    pub nisfu_lail: SalatValue,
}

/// Satu pasangan (nama, nilai) dari [`SalatDailyResult::as_map`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SalatWaktu {
    pub nama: String,
    pub nilai: SalatValue,
}

impl SalatDailyResult {
    /// Semua waktu berurutan (subuh, syuruk, duha, zuhur, asar, magrib, isya, nisfuLail) dengan kunci nama
    /// Dart/TS-nya. Hasilnya `Vec` baru setiap pemanggilan; mengubahnya tidak memengaruhi `self`.
    pub fn as_map(&self) -> Vec<SalatWaktu> {
        [
            ("subuh", self.subuh),
            ("syuruk", self.syuruk),
            ("duha", self.duha),
            ("zuhur", self.zuhur),
            ("asar", self.asar),
            ("magrib", self.magrib),
            ("isya", self.isya),
            ("nisfuLail", self.nisfu_lail),
        ]
        .into_iter()
        .map(|(nama, nilai)| SalatWaktu { nama: nama.to_string(), nilai })
        .collect()
    }
}
