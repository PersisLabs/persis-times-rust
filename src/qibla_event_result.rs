/// Port `QiblaEventResult` Dart (`model/qibla/qibla_event_result.dart`). Satu peristiwa rashdul kiblat /
/// antipoda Ka'bah.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct QiblaEventResult {
    pub jd: f64,
    pub jam_des: f64,
    pub tinggi: f64,
    pub deklinasi: f64,
}
