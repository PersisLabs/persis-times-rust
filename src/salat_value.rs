use crate::SalatStatus;

/// Port `SalatValue` (persis_times/lib/src/model/salat/salat_value.dart).
///
/// `time`: jam desimal waktu lokal; `None` bila tidak ada waktu.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SalatValue {
    pub time: Option<f64>,
    pub status: SalatStatus,
}

impl SalatValue {
    /// `true` bila `status == SalatStatus::Normal`.
    pub fn is_normal(&self) -> bool {
        self.status == SalatStatus::Normal
    }
}
