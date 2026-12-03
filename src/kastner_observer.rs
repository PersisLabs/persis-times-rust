/// Port `KastnerObserver` (extras/kastner.ts): lokasi pengamat. Bujur timur positif, lintang utara positif (derajat
/// desimal). `name` format VB `"NEGARA Kota"`. Default Java (konstruktor 3 argumen): elev 0, tz 7, temp 10, pres
/// 1010 — lihat [`KastnerObserver::new`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KastnerObserver {
    /// Nama lokasi.
    pub name: String,
    /// Lintang.
    pub lat: f64,
    /// Bujur.
    pub lon: f64,
    /// Ketinggian (m).
    pub elev: f64,
    /// Zona waktu (jam).
    pub tz: f64,
    /// Suhu (°C).
    pub temp: f64,
    /// Tekanan (mbar).
    pub pres: f64,
}

impl KastnerObserver {
    /// Pengamat dengan elev 0, tz 7, temp 10, pres 1010.
    pub fn new(name: &str, lat: f64, lon: f64) -> KastnerObserver {
        KastnerObserver { name: name.to_string(), lat, lon, elev: 0.0, tz: 7.0, temp: 10.0, pres: 1010.0 }
    }
}
