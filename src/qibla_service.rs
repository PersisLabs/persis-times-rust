use crate::dart::atoi;
use crate::{ArahKiblat, JulianDay, QiblaEventResult, QiblaMoonYearlyEvent, QiblaMoonYearlyResult, QiblaResult};

const JULIAN_DAY: JulianDay = JulianDay;

/// Port `QiblaService` Dart (`service/qibla_service.dart`). Parameter bernama Dart / objek opsi TS menjadi parameter
/// posisional (urutan = urutan field TS).
///
/// Menyimpan [`ArahKiblat`] (bercache **per nilai**) sehingga method memakai `&mut self`.
/// `QiblaService::default()` siap dipakai.
#[derive(Debug, Default, Clone)]
pub struct QiblaService {
    aq: ArahKiblat,
}

/// Satu baris [`QiblaService::get_qibla_range`] (Dart: `Map<String, dynamic>`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct QiblaRangeItem {
    pub jd: f64,
    pub bayangan1: Option<f64>,
    pub bayangan2: Option<f64>,
}

/// Satu baris [`QiblaService::get_rashdul_range`] (Dart: `Map<String, dynamic>`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct RashdulRangeItem {
    pub tahun: i32,
    pub rashdul1: QiblaEventResult,
    pub rashdul2: QiblaEventResult,
}

/// Satu baris [`QiblaService::get_antipoda_range`] (Dart: `Map<String, dynamic>`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct AntipodaRangeItem {
    pub tahun: i32,
    pub antipoda1: QiblaEventResult,
    pub antipoda2: QiblaEventResult,
}

impl QiblaService {
    /// Arah, jarak, bayangan kiblat harian, rashdul kiblat & antipoda untuk satu tanggal/lokasi.
    /// Default Dart: az_qiblat "spherical".
    #[allow(clippy::too_many_arguments)]
    pub fn get_qibla(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        tm_zn: f64,
        az_qiblat: &str,
    ) -> QiblaResult {
        let aq = &mut self.aq;
        QiblaResult {
            arah_spherical: aq.arah_qiblat_spherical(g_lon, g_lat),
            arah_ellipsoid: aq.arah_qibla_with_ellipsoid_correction(g_lon, g_lat),
            arah_vincenty: aq.arah_qibla_vincenty(g_lon, g_lat, "PtoQ"),
            jarak_spherical_km: aq.jarak_qiblat_spherical(g_lon, g_lat),
            jarak_ellipsoid_km: aq.jarak_qiblat_ellipsoid(g_lon, g_lat),
            jarak_vincenty_km: aq.arah_qibla_vincenty(g_lon, g_lat, "Dist") / 1000.0,
            bayangan1: aq.bayangan_qiblat_harian(g_lon, g_lat, tgl_m, bln_m, thn_m, tm_zn, az_qiblat, 1),
            bayangan2: aq.bayangan_qiblat_harian(g_lon, g_lat, tgl_m, bln_m, thn_m, tm_zn, az_qiblat, 2),
            rashdul1: aq.rashdul_qiblat(thn_m, tm_zn, 1),
            rashdul2: aq.rashdul_qiblat(thn_m, tm_zn, 2),
            antipoda1: aq.antipoda_kabah(thn_m, tm_zn, 1),
            antipoda2: aq.antipoda_kabah(thn_m, tm_zn, 2),
        }
    }

    /// Bayangan kiblat harian untuk rentang tanggal (inklusif). Default Dart: az_qiblat "spherical".
    #[allow(clippy::too_many_arguments)]
    pub fn get_qibla_range(
        &mut self,
        tgl_awal: i32,
        bln_awal: i32,
        thn_awal: i32,
        tgl_akhir: i32,
        bln_akhir: i32,
        thn_akhir: i32,
        g_lon: f64,
        g_lat: f64,
        tm_zn: f64,
        az_qiblat: &str,
    ) -> Vec<QiblaRangeItem> {
        let mut results = Vec::new();

        let jd_start = JULIAN_DAY.kmjd(f64::from(tgl_awal), f64::from(bln_awal), f64::from(thn_awal), 12.0, tm_zn);
        let jd_end = JULIAN_DAY.kmjd(f64::from(tgl_akhir), f64::from(bln_akhir), f64::from(thn_akhir), 12.0, tm_zn);

        let mut jd = jd_start;
        while jd <= jd_end {
            let tgl = atoi(&JULIAN_DAY.jdkm(jd, tm_zn, "TGL")) as i32;
            let bln = atoi(&JULIAN_DAY.jdkm(jd, tm_zn, "BLN")) as i32;
            let thn = atoi(&JULIAN_DAY.jdkm(jd, tm_zn, "THN")) as i32;

            let bayangan1 = self.aq.bayangan_qiblat_harian(g_lon, g_lat, tgl, bln, thn, tm_zn, az_qiblat, 1);
            let bayangan2 = self.aq.bayangan_qiblat_harian(g_lon, g_lat, tgl, bln, thn, tm_zn, az_qiblat, 2);

            results.push(QiblaRangeItem { jd, bayangan1, bayangan2 });
            jd += 1.0;
        }

        results
    }

    /// Rashdul kiblat Matahari (dua peristiwa) per tahun dalam rentang.
    pub fn get_rashdul_range(&mut self, tahun_awal: i32, tahun_akhir: i32, tm_zn: f64) -> Vec<RashdulRangeItem> {
        let mut results = Vec::new();

        for tahun in tahun_awal..=tahun_akhir {
            let rashdul1 = self.aq.rashdul_qiblat(tahun, tm_zn, 1);
            let rashdul2 = self.aq.rashdul_qiblat(tahun, tm_zn, 2);

            results.push(RashdulRangeItem { tahun, rashdul1, rashdul2 });
        }

        results
    }

    /// Antipoda Ka'bah (dua peristiwa) per tahun dalam rentang.
    pub fn get_antipoda_range(&mut self, tahun_awal: i32, tahun_akhir: i32, tm_zn: f64) -> Vec<AntipodaRangeItem> {
        let mut results = Vec::new();

        for tahun in tahun_awal..=tahun_akhir {
            let antipoda1 = self.aq.antipoda_kabah(tahun, tm_zn, 1);
            let antipoda2 = self.aq.antipoda_kabah(tahun, tm_zn, 2);

            results.push(AntipodaRangeItem { tahun, antipoda1, antipoda2 });
        }

        results
    }

    // RASHDUL QIBLAT DENGAN BULAN PER-RANGE

    /// Rashdul kiblat Bulan per tahun dalam rentang.
    pub fn get_rashdul_bulan_range(&mut self, tahun_awal: i32, tahun_akhir: i32, tm_zn: f64) -> QiblaMoonYearlyResult {
        self.get_rashdul_bulan_range_opsi(tahun_awal, tahun_akhir, tm_zn, false)
    }

    /// Sama dengan [`get_rashdul_bulan_range`](Self::get_rashdul_bulan_range), dengan opsi koreksi (opt-in).
    /// `koreksi = true` = kulminasi atas (lihat [`ArahKiblat::rashdul_qiblat_bulan_opsi`](crate::ArahKiblat::rashdul_qiblat_bulan_opsi));
    /// `false` = identik dengan Dart.
    pub fn get_rashdul_bulan_range_opsi(
        &mut self,
        tahun_awal: i32,
        tahun_akhir: i32,
        tm_zn: f64,
        koreksi: bool,
    ) -> QiblaMoonYearlyResult {
        let mut results = Vec::new();

        for tahun in tahun_awal..=tahun_akhir {
            let events = self.aq.rashdul_qiblat_bulan_opsi(tahun, tm_zn, koreksi);

            results.push(QiblaMoonYearlyEvent { tahun, events });
        }

        QiblaMoonYearlyResult { data: results }
    }
}
