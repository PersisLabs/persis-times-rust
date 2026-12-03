use crate::QiblaEventResult;

/// Port `QiblaResult` Dart (`model/qibla/qibla_result.dart`). `bayangan1`/`bayangan2` `None` bila bayangan
/// kiblat tidak terjadi pada hari itu.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct QiblaResult {
    pub arah_spherical: f64,
    pub arah_ellipsoid: f64,
    pub arah_vincenty: f64,
    pub jarak_spherical_km: f64,
    pub jarak_ellipsoid_km: f64,
    pub jarak_vincenty_km: f64,
    pub bayangan1: Option<f64>,
    pub bayangan2: Option<f64>,
    pub rashdul1: QiblaEventResult,
    pub rashdul2: QiblaEventResult,
    pub antipoda1: QiblaEventResult,
    pub antipoda2: QiblaEventResult,
}
