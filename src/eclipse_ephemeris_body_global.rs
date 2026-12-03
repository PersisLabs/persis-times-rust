/// Ephemeris global satu benda.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct EclipseEphemerisBodyGlobal {
    pub ra: Option<f64>,
    pub dec: Option<f64>,
    pub sd: Option<f64>,
    pub hp: Option<f64>,
}
