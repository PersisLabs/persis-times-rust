use crate::QiblaDailyShadow;

/// Port `QiblaDailyResult` Dart (`model/qibla/qibla_daily_result.dart`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct QiblaDailyResult {
    pub data: Vec<QiblaDailyShadow>,
}
