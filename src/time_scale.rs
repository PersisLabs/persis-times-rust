/// Skala waktu hasil JD (nilai = nama enum Dart).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimeScale {
    /// Julian Day dalam Dynamical Time (TD).
    #[cfg_attr(feature = "serde", serde(rename = "jdTD"))]
    JdTd,
    /// Julian Day dalam Universal Time (UT).
    #[cfg_attr(feature = "serde", serde(rename = "jdUT"))]
    JdUt,
}

impl TimeScale {
    /// Nama enum Dart: `"jdTD"` / `"jdUT"`.
    pub fn value(self) -> &'static str {
        match self {
            TimeScale::JdTd => "jdTD",
            TimeScale::JdUt => "jdUT",
        }
    }
}
