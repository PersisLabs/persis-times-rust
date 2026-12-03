use crate::{Error, Kastner, KastnerInput, KastnerResult};

/// Port objek `KastnerCalculator` (extras/kastner.ts): alias kompatibel dengan nama Dart `KastnerCalculator.hitung`
/// / `kastnerRun`.
#[derive(Debug, Default, Clone, Copy)]
pub struct KastnerCalculator;

impl KastnerCalculator {
    /// Ambang "hilal pertama terlihat" (= [`Kastner::AMBANG_DM`]).
    pub const AMBANG_DM: f64 = Kastner::AMBANG_DM;

    /// = [`Kastner::hitung_kastner`].
    pub fn hitung(inp: &KastnerInput) -> Result<KastnerResult, Error> {
        Kastner::hitung_kastner(inp)
    }
}
