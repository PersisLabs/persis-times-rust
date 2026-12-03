/// Elemen Besselian gerhana Bulan (port `LunarBesselianResult` Dart). Setiap koefisien berisi 5 suku polinom dalam
/// jam terhadap `t0`.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LunarBesselianResult {
    pub jde: f64,
    pub delta_t: f64,
    pub t0: f64,

    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub d: Vec<f64>,

    pub f1: Vec<f64>,
    pub f2: Vec<f64>,
    pub sm: Vec<f64>,

    pub mu: Vec<f64>,

    pub hp: Vec<f64>,
    pub dm: Vec<f64>,
}

impl LunarBesselianResult {
    /// Valid bila koefisien `x`, `y`, `f1`, `f2`, `sm` masing-masing 5 dan `jde`/`delta_t`/`t0` bukan NaN.
    pub fn is_valid(&self) -> bool {
        self.x.len() == 5
            && self.y.len() == 5
            && self.f1.len() == 5
            && self.f2.len() == 5
            && self.sm.len() == 5
            && !self.jde.is_nan()
            && !self.delta_t.is_nan()
            && !self.t0.is_nan()
    }
}
