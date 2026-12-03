/// Ephemeris satu benda: asensiorekta, deklinasi, semidiameter, paralaks horizontal.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct EclipseEphemerisBody {
    pub ra: Option<f64>,
    pub dec: Option<f64>,
    pub sd: Option<f64>,
    pub hp: Option<f64>,
}
