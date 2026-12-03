/// Kontak gerhana lokal: JD beserta azimut & altitude (persis_times helper_eclipse.dart).
/// Nilai boleh `None`.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct EclipseContact {
    pub jd: Option<f64>,
    pub azimuth: Option<f64>,
    pub altitude: Option<f64>,
}
