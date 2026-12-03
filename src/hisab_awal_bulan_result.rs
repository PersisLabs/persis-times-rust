use crate::{HilalData, MoonDataGeo, MoonDataTopo, SunDataGeo, SunDataTopo};

/// Port `HisabAwalBulanResult` Dart (`model/awal_bulan/hisab_awal_bulan_result.dart`). `moonset_jd` `None` bila
/// Bulan tidak terbenam (moon_transit_rise_set = 0).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct HisabAwalBulanResult {
    pub jd: f64,
    pub delta_t: f64,
    pub geojd_ijtimak: f64,
    pub topojd_ijtimak: f64,
    #[cfg_attr(feature = "serde", serde(rename = "sunsetJD"))]
    pub sunset_jd: f64,
    #[cfg_attr(feature = "serde", serde(rename = "moonsetJD"))]
    pub moonset_jd: Option<f64>,
    pub imkan_mabims_status: f64,
    pub imkan_turki_status: f64,
    pub wujud_hilal_status: f64,
    pub sun_geo: SunDataGeo,
    pub sun_topo: SunDataTopo,
    pub moon_geo: MoonDataGeo,
    pub moon_topo: MoonDataTopo,
    pub hilal: HilalData,
}
