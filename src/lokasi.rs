/// Port `Lokasi` (persis_times/lib/src/service/calendar_service.dart): titik acuan hisab MABIMS.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Lokasi {
    pub g_lat: f64,
    pub g_lon: f64,
    pub tm_zn: f64,
}
