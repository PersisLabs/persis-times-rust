/// Elemen Besselian gerhana Matahari (port `SolarBesselianResult`, persis_times
/// `lib/src/model/solar_eclipse/solar_besselian_result.dart`): koefisien polinom derajat 4 (indeks 0..4) terhadap
/// t (jam dari `t0`).
///
/// Semua field boleh `None` (`Default` = konstruktor Dart tanpa argumen).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SolarBesselianResult {
    pub jde: Option<f64>,
    pub delta_t: Option<f64>,
    pub t0: Option<f64>,

    pub x: Option<Vec<f64>>,
    pub y: Option<Vec<f64>>,
    pub d: Option<Vec<f64>>,
    pub mu: Option<Vec<f64>>,
    pub l1: Option<Vec<f64>>,
    pub l2: Option<Vec<f64>>,

    pub tanf1: Option<f64>,
    pub tanf2: Option<f64>,
}

impl SolarBesselianResult {
    /// Valid bila `jde` dan semua koefisien (`x`, `y`, `d`, `mu`, `l1`, `l2`) tidak `None` (getter Dart `isValid`).
    pub fn is_valid(&self) -> bool {
        self.jde.is_some()
            && self.x.is_some()
            && self.y.is_some()
            && self.d.is_some()
            && self.mu.is_some()
            && self.l1.is_some()
            && self.l2.is_some()
    }
}
