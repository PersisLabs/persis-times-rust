/// Port `QiblaDailyShadow` Dart (`model/qibla/qibla_daily_result.dart`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct QiblaDailyShadow {
    pub tanggal: String,
    pub bayangan1: f64,
    pub bayangan2: f64,
}
