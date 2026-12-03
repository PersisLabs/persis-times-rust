/// Port tipe `KalenderKey` (extras/hari-raya.ts): kunci kalender. API menerima string (nilai lain diperlakukan
/// sebagai MABIMS); pakai [`KalenderKey::value`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum KalenderKey {
    /// `"mabims"`.
    Mabims,
    /// `"turki"`.
    Turki,
    /// `"ummulqura"`.
    Ummulqura,
}

impl KalenderKey {
    /// Nilai string TS.
    pub fn value(self) -> &'static str {
        match self {
            KalenderKey::Mabims => "mabims",
            KalenderKey::Turki => "turki",
            KalenderKey::Ummulqura => "ummulqura",
        }
    }
}
