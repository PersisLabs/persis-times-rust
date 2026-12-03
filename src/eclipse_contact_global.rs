/// Kontak gerhana global: JD (dan JD kedua), koordinat geografis, azimut & altitude.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct EclipseContactGlobal {
    pub jd: Option<f64>,
    pub jd2: Option<f64>,
    pub longitude: Option<f64>,
    pub latitude: Option<f64>,
    pub azimuth: Option<f64>,
    pub altitude: Option<f64>,
}
