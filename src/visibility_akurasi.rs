/// Port tipe `VisibilityAkurasi` (extras/visibility-engine.ts): `"Akurasi Sedang"` = Meeus
/// ([`SunCalculator`](crate::SunCalculator)/[`MoonCalculator`](crate::MoonCalculator), cepat); lainnya =
/// VSOP87/ELPMPP02. API menerima string; pakai [`VisibilityAkurasi::value`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VisibilityAkurasi {
    /// `"Akurasi Sedang"` (Meeus).
    #[cfg_attr(feature = "serde", serde(rename = "Akurasi Sedang"))]
    Sedang,
    /// `"Akurasi Tinggi"` (VSOP87/ELPMPP02).
    #[cfg_attr(feature = "serde", serde(rename = "Akurasi Tinggi"))]
    Tinggi,
}

impl VisibilityAkurasi {
    /// Nilai string TS.
    pub fn value(self) -> &'static str {
        match self {
            VisibilityAkurasi::Sedang => "Akurasi Sedang",
            VisibilityAkurasi::Tinggi => "Akurasi Tinggi",
        }
    }
}
