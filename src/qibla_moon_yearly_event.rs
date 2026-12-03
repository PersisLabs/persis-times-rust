use crate::QiblaEventResult;

/// Port `QiblaMoonYearlyEvent` Dart (`model/qibla/qibla_moon_yearly_result.dart`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct QiblaMoonYearlyEvent {
    pub tahun: i32,
    pub events: Vec<QiblaEventResult>,
}
