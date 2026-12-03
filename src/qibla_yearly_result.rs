use crate::QiblaYearlyEvent;

/// Port `QiblaYearlyResult` Dart (`model/qibla/qibla_yearly_result.dart`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct QiblaYearlyResult {
    pub data: Vec<QiblaYearlyEvent>,
}
