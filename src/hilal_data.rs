/// Port `HilalData` Dart (`model/awal_bulan/hilal_data.dart`). Parameter hilal saat ghurub. Status kriteria:
/// 1.0 = memenuhi, 2.0 = tidak. `best_time` `None` bila Bulan tidak terbenam.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct HilalData {
    pub elongation_geo: f64,
    pub elongation_topo: f64,
    pub crescent_width_geo: f64,
    pub crescent_width_topo: f64,
    pub relative_altitude_geo: f64,
    pub relative_altitude_topo: f64,
    pub q_odeh: f64,
    pub best_time: Option<f64>,
    pub imkan_mabims_status: f64,
    pub imkan_turki_status: f64,
    pub wujud_hilal_status: f64,
}
