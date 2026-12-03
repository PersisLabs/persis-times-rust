use crate::QiblaEventResult;

/// Port `QiblaYearlyEvent` Dart (`model/qibla/qibla_yearly_result.dart`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct QiblaYearlyEvent {
    pub tahun: i32,
    pub event1: QiblaEventResult,
    pub event2: QiblaEventResult,
}
