/// Port `VincentyResult` (extras/vincenty.ts).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct VincentyResult {
    /// Jarak geodesik (meter).
    pub jarak_meter: f64,
    /// Jarak geodesik (km).
    pub jarak_km: f64,
    /// Azimut awal di titik 1 menuju titik 2 (derajat dari utara).
    pub azimut_awal: f64,
    /// Azimut di titik 2 menuju titik 1 (derajat).
    pub azimut_balik: f64,
}
