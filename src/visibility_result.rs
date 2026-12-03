use crate::{TitikPeta, VisibilityInfo};

/// Port `VisibilityResult` (extras/visibility-engine.ts). Titik peta `LatLon` TS (`[lat, lon]`) = `[f64; 2]`.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct VisibilityResult {
    /// Indeks 0..n−1 = zona kriteria (urutan ambang), indeks terakhir = zona merah; poligon kosong = zona tidak ada.
    pub polygons: Vec<Vec<[f64; 2]>>,
    /// Garis ketinggian 0..5° (sudah dihaluskan); kosong bila < 2 titik.
    pub altitude_lines: Vec<Vec<[f64; 2]>>,
    /// Garis ghurub = 00:00 UT (hanya IR Turki/KHGT).
    #[cfg_attr(feature = "serde", serde(rename = "sunset00UTLine"))]
    pub sunset00_ut_line: Vec<[f64; 2]>,
    /// Titik paling timur zona visibel (hanya IR Turki/KHGT), atau `None`.
    pub first_visible_coord: Option<TitikPeta>,
    /// Info ijtimak, tanggal hitung, dan fajar NZ.
    pub info: VisibilityInfo,
}
