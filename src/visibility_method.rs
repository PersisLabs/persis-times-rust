/// Port tipe `VisibilityMethod` (extras/visibility-engine.ts): nama metode/kriteria yang dikenali mesin. API
/// menerima string (TS: `VisibilityMethod | string`); pakai [`VisibilityMethod::value`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VisibilityMethod {
    /// `"Odeh"`.
    Odeh,
    /// `"Yallop"`.
    Yallop,
    /// `"Maunder"`.
    Maunder,
    /// `"SAAO"`.
    #[cfg_attr(feature = "serde", serde(rename = "SAAO"))]
    Saao,
    /// `"Bruin"`.
    Bruin,
    /// `"IR MABIMS"`.
    #[cfg_attr(feature = "serde", serde(rename = "IR MABIMS"))]
    IrMabims,
    /// `"IR Turki/KHGT"`.
    #[cfg_attr(feature = "serde", serde(rename = "IR Turki/KHGT"))]
    IrTurkiKhgt,
}

impl VisibilityMethod {
    /// Nilai string TS.
    pub fn value(self) -> &'static str {
        match self {
            VisibilityMethod::Odeh => "Odeh",
            VisibilityMethod::Yallop => "Yallop",
            VisibilityMethod::Maunder => "Maunder",
            VisibilityMethod::Saao => "SAAO",
            VisibilityMethod::Bruin => "Bruin",
            VisibilityMethod::IrMabims => "IR MABIMS",
            VisibilityMethod::IrTurkiKhgt => "IR Turki/KHGT",
        }
    }
}
