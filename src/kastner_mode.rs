use crate::Error;

/// Port enum `KastnerMode` (extras/kastner.ts): mode pengamatan. Nilai string TS lewat [`KastnerMode::value`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum KastnerMode {
    /// `"kasatMata"`: mata telanjang.
    KasatMata,
    /// `"binokular"`.
    Binokular,
    /// `"teleskop"`.
    Teleskop,
}

impl KastnerMode {
    /// Nilai string TS (`"kasatMata"`, `"binokular"`, `"teleskop"`).
    pub fn value(self) -> &'static str {
        match self {
            KastnerMode::KasatMata => "kasatMata",
            KastnerMode::Binokular => "binokular",
            KastnerMode::Teleskop => "teleskop",
        }
    }

    /// Konstanta dari nilai TS; [`Error::Argumen`] bila tidak dikenal (Java: `IllegalArgumentException`).
    pub fn from_value(v: &str) -> Result<KastnerMode, Error> {
        match v {
            "kasatMata" => Ok(KastnerMode::KasatMata),
            "binokular" => Ok(KastnerMode::Binokular),
            "teleskop" => Ok(KastnerMode::Teleskop),
            _ => Err(Error::Argumen(format!("KastnerMode tidak dikenal: {v}"))),
        }
    }

    /// Label tampilan (`kastnerModeLabel`): "Kasat Mata", "Binokular", "Teleskop".
    pub fn label(self) -> &'static str {
        match self {
            KastnerMode::KasatMata => "Kasat Mata",
            KastnerMode::Binokular => "Binokular",
            KastnerMode::Teleskop => "Teleskop",
        }
    }
}
