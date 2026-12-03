/// Port `SalatStatus` (persis_times/lib/src/model/salat/salat_status.dart). Nilainya nama enum Dart/TS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum SalatStatus {
    /// Waktu terhitung normal.
    Normal,
    /// Matahari selalu di atas ufuk (tidak terbenam/terbit).
    Up,
    /// Matahari selalu di bawah ufuk.
    Down,
    /// Langit tidak pernah cukup gelap (fajar/syafak tidak hilang).
    Bright,
    /// Matahari tidak pernah mencapai ketinggian yang diminta (selalu gelap).
    Dark,
    /// Tidak dapat dihitung karena waktu acuannya tidak normal.
    Invalid,
}

impl SalatStatus {
    /// Nama enum Dart/TS persis.
    pub fn value(self) -> &'static str {
        match self {
            SalatStatus::Normal => "normal",
            SalatStatus::Up => "up",
            SalatStatus::Down => "down",
            SalatStatus::Bright => "bright",
            SalatStatus::Dark => "dark",
            SalatStatus::Invalid => "invalid",
        }
    }

    /// Port extension `SalatStatusExtension.label` (TS `salatStatusLabel`): hanya nama enum.
    pub fn label(self) -> &'static str {
        self.value()
    }
}
