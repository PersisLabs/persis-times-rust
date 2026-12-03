/// Port `KurvaCity` (extras/kurva-visib.ts): lokasi input. `elev` default 0, `tz` default 7 (WIB) bila `None`.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KurvaCity {
    /// Kunci.
    pub key: String,
    /// Nama.
    pub name: String,
    /// Provinsi/negara.
    pub prov: String,
    /// Lintang.
    pub lat: f64,
    /// Bujur.
    pub lon: f64,
    /// Ketinggian (m) atau `None`.
    pub elev: Option<f64>,
    /// Zona waktu (jam) atau `None`.
    pub tz: Option<f64>,
}
