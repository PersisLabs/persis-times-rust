/// Port `Lokasi2` (persis_times/lib/src/service/calendar_service.dart): titik acuan hisab Turki/KHGT.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Lokasi2 {
    pub g_lat: f64,
    pub g_lon: f64,
    pub tm_zn: f64,
}
