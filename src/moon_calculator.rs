//! Port `MoonCalculator` (persis_times/lib/src/core/astronomy/moon_function_meeus.dart).

#![allow(clippy::neg_multiply)] // suku deret ditulis seperti tabel Meeus/Dart (mis. `-1.0 * m_prime`).

use crate::dart::{clean_opt, parse_float};
use crate::{DynamicalTime, JulianDay, MathFunction, NutationCalculator, SunCalculator};

const MF: MathFunction = MathFunction;
const NT: NutationCalculator = NutationCalculator;
const DT: DynamicalTime = DynamicalTime;
const JD: JulianDay = JulianDay;

/// Posisi Bulan (Meeus bab 47, 49, 54). `MoonCalculator::default()` langsung bisa dipakai.
///
/// Menyimpan cache bujur/lintang/jarak per (jd, opt) (seperti Dart/Java), disimpan per nilai, beserta
/// [`SunCalculator`] bercache miliknya sendiri; karena itu method menerima `&mut self`.
///
/// moonGeocentricLongitude, moonGeocentricLatitude, dan moonGeocentricDistance masing-masing hanya bergantung
/// pada `jd` (deltaT tidak dipakai dalam rumus, dan opt mengubah hasil akhir → kunci cache menyertakan opt).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct MoonCalculator {
    sn: SunCalculator,
    cache_lon: Option<(f64, String, f64)>,
    cache_lat: Option<(f64, String, f64)>,
    cache_dist: Option<(f64, String, f64)>,
}

impl MoonCalculator {
    /// MoonGeocentricLongitude (λ) — DENGAN CACHE.
    pub fn moon_geocentric_longitude(&mut self, jd: f64, _delta_t: f64, opt: &str) -> f64 {
        // ✅ Cek cache dulu
        if let Some((c_jd, c_opt, c_val)) = &self.cache_lon {
            if *c_jd == jd && c_opt == opt {
                return *c_val;
            }
        }

        let t = (jd - 2451545.0) / 36525.0;

        // Fundamental arguments (dalam derajat)
        let mut l_prime = 218.3164477 + 481267.88123421 * t - 0.0015786 * t.powf(2.0) + t.powf(3.0) / 538841.0
            - t.powf(4.0) / 65194000.0;
        let mut d = 297.8501921 + 445267.1114034 * t - 0.0018819 * t.powf(2.0) + t.powf(3.0) / 545868.0
            - t.powf(4.0) / 113065000.0;
        let mut m = 357.5291092 + 35999.0502909 * t - 0.0001536 * t.powf(2.0) + t.powf(3.0) / 24490000.0;
        let mut m_prime = 134.9633964 + 477198.8675055 * t + 0.0087414 * t.powf(2.0) + t.powf(3.0) / 69699.0
            - t.powf(4.0) / 14712000.0;
        let mut f = 93.272095 + 483202.0175233 * t - 0.0036539 * t.powf(2.0) - t.powf(3.0) / 3526000.0
            + t.powf(4.0) / 863310000.0;
        let mut a1 = 119.75 + 131.849 * t;
        let mut a2 = 53.09 + 479264.29 * t;
        // CATATAN: Dart juga menghitung a3 = 313.45 + 481266.484*t di sini tetapi tidak memakainya.
        let e = 1.0 - 0.002516 * t - 0.0000074 * t.powf(2.0);

        // Konversi ke radian
        l_prime = MF.rad(MF.modulo(l_prime, 360.0));
        d = MF.rad(MF.modulo(d, 360.0));
        m = MF.rad(MF.modulo(m, 360.0));
        m_prime = MF.rad(MF.modulo(m_prime, 360.0));
        f = MF.rad(MF.modulo(f, 360.0));
        a1 = MF.rad(MF.modulo(a1, 360.0));
        a2 = MF.rad(MF.modulo(a2, 360.0));

        // Perhitungan Longitude (dalam satuan 0.000001 derajat)
        let mut l_m = 0.0;
        l_m += 6288774.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += 1274027.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += 658314.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += 213618.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f).sin();
        l_m += -185116.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += -114332.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f).sin();
        l_m += 58793.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f).sin();
        l_m += 57066.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += 53322.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += 45758.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += -40923.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += -34720.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += -30383.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += 15327.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 0.0 * m_prime + -2.0 * f).sin();
        l_m += -12528.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f).sin();
        l_m += 10980.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + -2.0 * f).sin();
        l_m += 10675.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += 10034.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 3.0 * m_prime + 0.0 * f).sin();
        l_m += 8548.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f).sin();
        l_m += -7888.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += -6766.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += -5163.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += 4987.0 * e.powf(1.0) * (1.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += 4036.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += 3994.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f).sin();
        l_m += 3861.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += 3665.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -3.0 * m_prime + 0.0 * f).sin();
        l_m += -2689.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + -2.0 * m_prime + 0.0 * f).sin();
        l_m += -2602.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f).sin();
        l_m += 2390.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + -2.0 * m_prime + 0.0 * f).sin();
        l_m += -2348.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += 2236.0 * e.powf(2.0) * (2.0 * d + -2.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += -2120.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 2.0 * m_prime + 0.0 * f).sin();
        l_m += -2069.0 * e.powf(2.0) * (0.0 * d + 2.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += 2048.0 * e.powf(2.0) * (2.0 * d + -2.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += -1773.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 1.0 * m_prime + -2.0 * f).sin();
        l_m += -1595.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f).sin();
        l_m += 1215.0 * e.powf(1.0) * (4.0 * d + -1.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += -1110.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 2.0 * f).sin();
        l_m += -892.0 * e.powf(0.0) * (3.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += -810.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += 759.0 * e.powf(1.0) * (4.0 * d + -1.0 * m + -2.0 * m_prime + 0.0 * f).sin();
        l_m += -713.0 * e.powf(2.0) * (0.0 * d + 2.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += -700.0 * e.powf(2.0) * (2.0 * d + 2.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += 691.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + -2.0 * m_prime + 0.0 * f).sin();
        l_m += 596.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 0.0 * m_prime + -2.0 * f).sin();
        l_m += 549.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += 537.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 4.0 * m_prime + 0.0 * f).sin();
        l_m += 520.0 * e.powf(1.0) * (4.0 * d + -1.0 * m + 0.0 * m_prime + 0.0 * f).sin();
        l_m += -487.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f).sin();
        l_m += -399.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + 0.0 * m_prime + -2.0 * f).sin();
        l_m += -381.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 2.0 * m_prime + -2.0 * f).sin();
        l_m += 351.0 * e.powf(1.0) * (1.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += -340.0 * e.powf(0.0) * (3.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f).sin();
        l_m += 330.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -3.0 * m_prime + 0.0 * f).sin();
        l_m += 327.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 2.0 * m_prime + 0.0 * f).sin();
        l_m += -323.0 * e.powf(2.0) * (0.0 * d + 2.0 * m + 1.0 * m_prime + 0.0 * f).sin();
        l_m += 299.0 * e.powf(1.0) * (1.0 * d + 1.0 * m + -1.0 * m_prime + 0.0 * f).sin();
        l_m += 294.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 3.0 * m_prime + 0.0 * f).sin();
        // Baris berikut bernilai 0, tetap disertakan untuk konsistensi
        l_m += 0.0 * (2.0 * d + 0.0 * m + -1.0 * m_prime + -2.0 * f).sin();

        // Tambahan periodik
        l_m += 3958.0 * a1.sin() + 1962.0 * (l_prime - f).sin() + 318.0 * a2.sin();

        // Longitude geometrik (derajat)
        let mut l_m_true = MF.deg(l_prime) + l_m / 1000000.0;
        l_m_true = MF.modulo(l_m_true, 360.0);

        // Longitude apparent (dengan nutasi)
        let mut l_m_appa = l_m_true + NT.nutation_in_longitude(jd);
        l_m_appa = MF.modulo(l_m_appa, 360.0);

        let result = match opt {
            "" | "True" => l_m_true,
            "Appa" => l_m_appa,
            _ => l_m_appa,
        };

        // ✅ Simpan ke cache sebelum return
        self.cache_lon = Some((jd, opt.to_string(), result));
        result
    }

    /// MoonGeocentricLatitude (β) — DENGAN CACHE.
    pub fn moon_geocentric_latitude(&mut self, jd: f64, _delta_t: f64, opt: &str) -> f64 {
        // ✅ Cek cache dulu
        if let Some((c_jd, c_opt, c_val)) = &self.cache_lat {
            if *c_jd == jd && c_opt == opt {
                return *c_val;
            }
        }

        let t = (jd - 2451545.0) / 36525.0;

        // Fundamental arguments
        let mut l_prime = 218.3164477 + 481267.88123421 * t - 0.0015786 * t.powf(2.0) + t.powf(3.0) / 538841.0
            - t.powf(4.0) / 65194000.0;
        let mut d = 297.8501921 + 445267.1114034 * t - 0.0018819 * t.powf(2.0) + t.powf(3.0) / 545868.0
            - t.powf(4.0) / 113065000.0;
        let mut m = 357.5291092 + 35999.0502909 * t - 0.0001536 * t.powf(2.0) + t.powf(3.0) / 24490000.0;
        let mut m_prime = 134.9633964 + 477198.8675055 * t + 0.0087414 * t.powf(2.0) + t.powf(3.0) / 69699.0
            - t.powf(4.0) / 14712000.0;
        let mut f = 93.272095 + 483202.0175233 * t - 0.0036539 * t.powf(2.0) - t.powf(3.0) / 3526000.0
            + t.powf(4.0) / 863310000.0;
        let mut a1 = 119.75 + 131.849 * t;
        let mut a3 = 313.45 + 481266.484 * t;
        // CATATAN: Dart juga menghitung a2 = 53.09 + 479264.29*t di sini tetapi tidak memakainya.
        let e = 1.0 - 0.002516 * t - 0.0000074 * t.powf(2.0);

        // Konversi ke radian
        l_prime = MF.rad(MF.modulo(l_prime, 360.0));
        d = MF.rad(MF.modulo(d, 360.0));
        m = MF.rad(MF.modulo(m, 360.0));
        m_prime = MF.rad(MF.modulo(m_prime, 360.0));
        f = MF.rad(MF.modulo(f, 360.0));
        a1 = MF.rad(MF.modulo(a1, 360.0));
        a3 = MF.rad(MF.modulo(a3, 360.0));

        // Perhitungan Latitude (dalam satuan 0.000001 derajat)
        let mut b_m = 0.0;
        b_m += 5128122.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 1.0 * f).sin();
        b_m += 280602.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 1.0 * f).sin();
        b_m += 277693.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + -1.0 * f).sin();
        b_m += 173237.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += 55413.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 1.0 * f).sin();
        b_m += 46271.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -1.0 * m_prime + -1.0 * f).sin();
        b_m += 32573.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 1.0 * f).sin();
        b_m += 17198.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 1.0 * f).sin();
        b_m += 9266.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 1.0 * m_prime + -1.0 * f).sin();
        b_m += 8822.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 2.0 * m_prime + -1.0 * f).sin();
        b_m += 8216.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += 4324.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -2.0 * m_prime + -1.0 * f).sin();
        b_m += 4200.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 1.0 * m_prime + 1.0 * f).sin();
        b_m += -3359.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += 2463.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + -1.0 * m_prime + 1.0 * f).sin();
        b_m += 2211.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 0.0 * m_prime + 1.0 * f).sin();
        b_m += 2065.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + -1.0 * m_prime + -1.0 * f).sin();
        b_m += -1870.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + -1.0 * m_prime + -1.0 * f).sin();
        b_m += 1828.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -1.0 * m_prime + -1.0 * f).sin();
        b_m += -1794.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 1.0 * f).sin();
        b_m += -1749.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 3.0 * f).sin();
        b_m += -1565.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + -1.0 * m_prime + 1.0 * f).sin();
        b_m += -1491.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + 0.0 * m_prime + 1.0 * f).sin();
        b_m += -1475.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 1.0 * m_prime + 1.0 * f).sin();
        b_m += -1410.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 1.0 * m_prime + -1.0 * f).sin();
        b_m += -1344.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += -1335.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += 1107.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 3.0 * m_prime + 1.0 * f).sin();
        b_m += 1021.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += 833.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -1.0 * m_prime + 1.0 * f).sin();
        b_m += 777.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + -3.0 * f).sin();
        b_m += 671.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -2.0 * m_prime + 1.0 * f).sin();
        b_m += 607.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 0.0 * m_prime + -3.0 * f).sin();
        b_m += 596.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 2.0 * m_prime + -1.0 * f).sin();
        b_m += 491.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 1.0 * m_prime + -1.0 * f).sin();
        b_m += -451.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -2.0 * m_prime + 1.0 * f).sin();
        b_m += 439.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 3.0 * m_prime + -1.0 * f).sin();
        b_m += 422.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 2.0 * m_prime + 1.0 * f).sin();
        b_m += 421.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -3.0 * m_prime + -1.0 * f).sin();
        b_m += -366.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + -1.0 * m_prime + 1.0 * f).sin();
        b_m += -351.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + 0.0 * m_prime + 1.0 * f).sin();
        b_m += 331.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + 0.0 * m_prime + 1.0 * f).sin();
        b_m += 315.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 1.0 * m_prime + 1.0 * f).sin();
        b_m += 302.0 * e.powf(2.0) * (2.0 * d + -2.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += -283.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 3.0 * f).sin();
        b_m += -229.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + 1.0 * m_prime + -1.0 * f).sin();
        b_m += 223.0 * e.powf(1.0) * (1.0 * d + 1.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += 223.0 * e.powf(1.0) * (1.0 * d + 1.0 * m + 0.0 * m_prime + 1.0 * f).sin();
        b_m += -220.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + -2.0 * m_prime + -1.0 * f).sin();
        b_m += -220.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + -1.0 * m_prime + -1.0 * f).sin();
        b_m += -185.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + 1.0 * m_prime + 1.0 * f).sin();
        b_m += 181.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + -2.0 * m_prime + -1.0 * f).sin();
        b_m += -177.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 2.0 * m_prime + 1.0 * f).sin();
        b_m += 176.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -2.0 * m_prime + -1.0 * f).sin();
        b_m += 166.0 * e.powf(1.0) * (4.0 * d + -1.0 * m + -1.0 * m_prime + -1.0 * f).sin();
        b_m += -164.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + 1.0 * m_prime + -1.0 * f).sin();
        b_m += 132.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + 1.0 * m_prime + -1.0 * f).sin();
        b_m += -119.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + -1.0 * m_prime + -1.0 * f).sin();
        b_m += 115.0 * e.powf(1.0) * (4.0 * d + -1.0 * m + 0.0 * m_prime + -1.0 * f).sin();
        b_m += 107.0 * e.powf(2.0) * (2.0 * d + -2.0 * m + 0.0 * m_prime + 1.0 * f).sin();

        // Tambahan periodik
        b_m += -2235.0 * l_prime.sin()
            + 382.0 * a3.sin()
            + 175.0 * (a1 - f).sin()
            + 175.0 * (a1 + f).sin()
            + 127.0 * (l_prime - m_prime).sin()
            - 115.0 * (l_prime + m_prime).sin();

        b_m /= 1000000.0;

        let result = match opt {
            "" | "True" => b_m,
            "Appa" => b_m,
            _ => b_m,
        };

        // ✅ Simpan ke cache sebelum return
        self.cache_lat = Some((jd, opt.to_string(), result));
        result
    }

    /// MoonGeocentricDistance (r) — DENGAN CACHE.
    /// optResult: "KM" (bawaan), "AU", atau "ER" (spasi diabaikan, huruf bebas).
    /// Default Dart: optResult "" (= KM; parameter bernama `{String optResult}`).
    pub fn moon_geocentric_distance(&mut self, jd: f64, opt_result: &str) -> f64 {
        let clean_opt = clean_opt(opt_result);

        // ✅ Cek cache dulu
        if let Some((c_jd, c_opt, c_val)) = &self.cache_dist {
            if *c_jd == jd && *c_opt == clean_opt {
                return *c_val;
            }
        }

        let t = (jd - 2451545.0) / 36525.0;

        // Fundamental arguments
        // CATATAN: Dart juga menghitung L', A1, A2, A3 di sini tetapi tidak memakainya.
        let mut d = 297.8501921 + 445267.1114034 * t - 0.0018819 * t.powf(2.0) + t.powf(3.0) / 545868.0
            - t.powf(4.0) / 113065000.0;
        let mut m = 357.5291092 + 35999.0502909 * t - 0.0001536 * t.powf(2.0) + t.powf(3.0) / 24490000.0;
        let mut m_prime = 134.9633964 + 477198.8675055 * t + 0.0087414 * t.powf(2.0) + t.powf(3.0) / 69699.0
            - t.powf(4.0) / 14712000.0;
        let mut f = 93.272095 + 483202.0175233 * t - 0.0036539 * t.powf(2.0) - t.powf(3.0) / 3526000.0
            + t.powf(4.0) / 863310000.0;
        let e = 1.0 - 0.002516 * t - 0.0000074 * t.powf(2.0);

        // Konversi ke radian
        d = MF.rad(MF.modulo(d, 360.0));
        m = MF.rad(MF.modulo(m, 360.0));
        m_prime = MF.rad(MF.modulo(m_prime, 360.0));
        f = MF.rad(MF.modulo(f, 360.0));

        // Perhitungan Distance (dalam satuan 0.001 km)
        let mut r_m = 0.0;
        r_m += -20905355.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += -3699111.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += -2955968.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += -569925.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f).cos();
        r_m += 48888.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += -3149.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f).cos();
        r_m += 246158.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f).cos();
        r_m += -152138.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += -170733.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += -204586.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += -129620.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += 108743.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += 104755.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += 10321.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 0.0 * m_prime + -2.0 * f).cos();
        r_m += 0.0 * (0.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f).cos();
        r_m += 79661.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 1.0 * m_prime + -2.0 * f).cos();
        r_m += -34782.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += -23210.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 3.0 * m_prime + 0.0 * f).cos();
        r_m += -21636.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f).cos();
        r_m += 24208.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += 30824.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += -8379.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += -16675.0 * e.powf(1.0) * (1.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += -12831.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += -10445.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f).cos();
        r_m += -11650.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += 14403.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -3.0 * m_prime + 0.0 * f).cos();
        r_m += -7003.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + -2.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (2.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f).cos();
        r_m += 10056.0 * e.powf(1.0) * (2.0 * d + -1.0 * m + -2.0 * m_prime + 0.0 * f).cos();
        r_m += 6322.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += -9884.0 * e.powf(2.0) * (2.0 * d + -2.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += 5751.0 * e.powf(1.0) * (0.0 * d + 1.0 * m + 2.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (0.0 * d + 2.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += -4950.0 * e.powf(2.0) * (2.0 * d + -2.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += 4130.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + 1.0 * m_prime + -2.0 * f).cos();
        r_m += 0.0 * (2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f).cos();
        r_m += -3958.0 * e.powf(1.0) * (4.0 * d + -1.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (0.0 * d + 0.0 * m + 2.0 * m_prime + 2.0 * f).cos();
        r_m += 3258.0 * e.powf(0.0) * (3.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += 2616.0 * e.powf(1.0) * (2.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += -1897.0 * e.powf(1.0) * (4.0 * d + -1.0 * m + -2.0 * m_prime + 0.0 * f).cos();
        r_m += -2117.0 * e.powf(2.0) * (0.0 * d + 2.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += 2354.0 * e.powf(2.0) * (2.0 * d + 2.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (2.0 * d + 1.0 * m + -2.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (2.0 * d + -1.0 * m + 0.0 * m_prime + -2.0 * f).cos();
        r_m += -1423.0 * e.powf(0.0) * (4.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += -1117.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 4.0 * m_prime + 0.0 * f).cos();
        r_m += -1571.0 * e.powf(1.0) * (4.0 * d + -1.0 * m + 0.0 * m_prime + 0.0 * f).cos();
        r_m += -1739.0 * e.powf(0.0) * (1.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (2.0 * d + 1.0 * m + 0.0 * m_prime + -2.0 * f).cos();
        r_m += -4421.0 * e.powf(0.0) * (0.0 * d + 0.0 * m + 2.0 * m_prime + -2.0 * f).cos();
        r_m += 0.0 * (1.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (3.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (4.0 * d + 0.0 * m + -3.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (2.0 * d + -1.0 * m + 2.0 * m_prime + 0.0 * f).cos();
        r_m += 1165.0 * e.powf(2.0) * (0.0 * d + 2.0 * m + 1.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (1.0 * d + 1.0 * m + -1.0 * m_prime + 0.0 * f).cos();
        r_m += 0.0 * (2.0 * d + 0.0 * m + 3.0 * m_prime + 0.0 * f).cos();
        r_m += 8752.0 * e.powf(0.0) * (2.0 * d + 0.0 * m + -1.0 * m_prime + -2.0 * f).cos();

        // Jarak dalam km
        r_m = 385000.56 + r_m / 1000.0;

        // Pemilihan hasil
        let result = match clean_opt.as_str() {
            "AU" => r_m / 149597870.7,
            "KM" => r_m,
            "ER" => r_m / 6371.0,
            _ => r_m,
        };

        // ✅ Simpan ke cache sebelum return
        self.cache_dist = Some((jd, clean_opt.to_string(), result));
        result
    }

    /// MoonGeocentricRightAscension: asensiorekta geosentrik Bulan.
    pub fn moon_geocentric_right_ascension(&mut self, jd: f64, delta_t: f64) -> f64 {
        let lmbd = self.moon_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.moon_geocentric_latitude(jd, delta_t, "Appa");
        let epsln = NT.obliquity_of_ecliptic(jd);

        MF.modulo(
            MF.deg(
                (MF.rad(lmbd).sin() * MF.rad(epsln).cos() - MF.rad(beta).tan() * MF.rad(epsln).sin())
                    .atan2(MF.rad(lmbd).cos()),
            ),
            360.0,
        )
    }

    /// MoonGeocentricDeclination: deklinasi geosentrik Bulan.
    pub fn moon_geocentric_declination(&mut self, jd: f64, delta_t: f64) -> f64 {
        let lmbd = self.moon_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.moon_geocentric_latitude(jd, delta_t, "Appa");
        let epsln = NT.obliquity_of_ecliptic(jd);

        MF.deg(
            (MF.rad(beta).sin() * MF.rad(epsln).cos() + MF.rad(beta).cos() * MF.rad(epsln).sin() * MF.rad(lmbd).sin())
                .asin(),
        )
    }

    pub fn moon_geocentric_greenwich_hour_angle(&mut self, jd: f64, delta_t: f64) -> f64 {
        let gast = self.sn.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.moon_geocentric_right_ascension(jd, delta_t);

        MF.modulo(gast - alpha, 360.0)
    }

    pub fn moon_geocentric_local_hour_angel(&mut self, jd: f64, delta_t: f64, g_lon: f64) -> f64 {
        let gast = self.sn.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.moon_geocentric_right_ascension(jd, delta_t);

        MF.modulo(gast + g_lon - alpha, 360.0)
    }

    pub fn moon_geocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
        let lha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);
        let dec = self.moon_geocentric_declination(jd, delta_t);

        MF.modulo(
            MF.deg(
                MF.rad(lha)
                    .sin()
                    .atan2(MF.rad(lha).cos() * MF.rad(g_lat).sin() - MF.rad(dec).tan() * MF.rad(g_lat).cos()),
            ) + 180.0,
            360.0,
        )
    }

    pub fn moon_geocentric_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
        let lha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);
        let dec = self.moon_geocentric_declination(jd, delta_t);

        MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(dec).sin() + MF.rad(g_lat).cos() * MF.rad(dec).cos() * MF.rad(lha).cos())
                .asin(),
        )
    }

    /// MoonEquatorialHorizontalParallax: paralaks horizontal ekuatorial Bulan.
    pub fn moon_equatorial_horizontal_parallax(&mut self, jd: f64, _delta_t: f64) -> f64 {
        let distance = self.moon_geocentric_distance(jd, "KM");

        MF.deg((6378.14 / distance).asin())
    }

    pub fn moon_geocentric_semidiameter(&mut self, jd: f64, delta_t: f64) -> f64 {
        let k = 0.272481;
        let pi = self.moon_equatorial_horizontal_parallax(jd, delta_t);

        MF.deg((k * MF.rad(pi).sin()).asin())
    }

    pub fn moon_sun_geocentric_elongation(&mut self, jd: f64, delta_t: f64) -> f64 {
        let delta_sun = self.sn.sun_geocentric_declination(jd, delta_t);
        let alpha_sun = self.sn.sun_geocentric_right_ascension(jd, delta_t);
        let delta_moon = self.moon_geocentric_declination(jd, delta_t);
        let alpha_moon = self.moon_geocentric_right_ascension(jd, delta_t);

        MF.deg(
            (MF.rad(delta_sun).sin() * MF.rad(delta_moon).sin()
                + MF.rad(delta_sun).cos() * MF.rad(delta_moon).cos() * MF.rad(alpha_sun - alpha_moon).cos())
            .acos(),
        )
    }

    pub fn moon_geocentric_phase_angle(&mut self, jd: f64, delta_t: f64) -> f64 {
        let r_sun = self.sn.sun_geocentric_distance(jd, "KM");
        let r_moon = self.moon_geocentric_distance(jd, "KM");
        let d = self.moon_sun_geocentric_elongation(jd, delta_t);

        MF.deg((r_sun * MF.rad(d).sin()).atan2(r_moon - r_sun * MF.rad(d).cos()))
    }

    pub fn moon_geocentric_disk_illuminated_fraction(&mut self, jd: f64, delta_t: f64) -> f64 {
        let r_sun = self.sn.sun_geocentric_distance(jd, "KM");
        let r_moon = self.moon_geocentric_distance(jd, "KM");
        let d = self.moon_sun_geocentric_elongation(jd, delta_t);
        let i = MF.deg((r_sun * MF.rad(d).sin()).atan2(r_moon - r_sun * MF.rad(d).cos()));

        ((1.0 + MF.rad(i).cos()) / 2.0) * 100.0
    }

    pub fn moon_geocentric_bright_limb_angle(&mut self, jd: f64, delta_t: f64) -> f64 {
        let delta_sun = self.sn.sun_geocentric_declination(jd, delta_t);
        let alpha_sun = self.sn.sun_geocentric_right_ascension(jd, delta_t);
        let delta_moon = self.moon_geocentric_declination(jd, delta_t);
        let alpha_moon = self.moon_geocentric_right_ascension(jd, delta_t);

        MF.modulo(
            MF.deg((MF.rad(delta_sun).cos() * MF.rad(alpha_sun - alpha_moon).sin()).atan2(
                MF.rad(delta_sun).sin() * MF.rad(delta_moon).cos()
                    - MF.rad(delta_sun).cos() * MF.rad(delta_moon).sin() * MF.rad(alpha_sun - alpha_moon).cos(),
            )),
            360.0,
        )
    }

    pub fn term_n(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lambda = self.moon_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.moon_geocentric_latitude(jd, delta_t, "Appa");
        let thta = self.sn.local_apparent_siderial_time(jd, delta_t, g_lon);
        let x = self.sn.term_x(g_lat, elev);
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);

        MF.rad(lambda).cos() * MF.rad(beta).cos() - x * MF.rad(phi).sin() * MF.rad(thta).cos()
    }

    pub fn parallax_in_the_moon_right_ascension(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let x = self.sn.term_x(g_lat, elev);
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        let ha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);
        let dec = self.moon_geocentric_declination(jd, delta_t);

        MF.deg(
            (-x * MF.rad(phi).sin() * MF.rad(ha).sin())
                .atan2(MF.rad(dec).cos() - x * MF.rad(phi).sin() * MF.rad(ha).cos()),
        )
    }

    pub fn atmospheric_refraction_from_apparent_altitude(&self, apparent_altitude: f64, pres: f64, temp: f64) -> f64 {
        let h = apparent_altitude;
        let p = pres;
        let t = temp;

        (1.0 / MF.rad(h + 7.31 / (h + 4.4)).tan() * p / 1010.0 * 283.0 / (273.0 + t) + 0.0013515216737560731) / 60.0
    }

    pub fn parallax_in_the_moon_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let h = self.moon_geocentric_altitude(jd, delta_t, g_lon, g_lat);
        let y = self.sn.term_y(g_lat, elev);
        let x = self.sn.term_x(g_lat, elev);
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);

        MF.deg(((y * y + x * x).sqrt() * MF.rad(phi).sin() * MF.rad(h).cos()).asin())
    }

    pub fn moon_topocentric_longitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd = self.moon_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.moon_geocentric_latitude(jd, delta_t, "Appa");
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        let thta = self.sn.local_apparent_siderial_time(jd, delta_t, g_lon);
        let eps = NT.obliquity_of_ecliptic(jd);
        let x = self.sn.term_x(g_lat, elev);
        let y = self.sn.term_y(g_lat, elev);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg(
                (MF.rad(lmbd).sin() * MF.rad(beta).cos()
                    - MF.rad(phi).sin() * (y * MF.rad(eps).sin() + x * MF.rad(eps).cos() * MF.rad(thta).sin()))
                .atan2(n),
            ),
            360.0,
        )
    }

    pub fn moon_topocentric_latitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd_p = self.moon_topocentric_longitude(jd, delta_t, g_lon, g_lat, elev);
        let beta = self.moon_geocentric_latitude(jd, delta_t, "Appa");
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        let thta = self.sn.local_apparent_siderial_time(jd, delta_t, g_lon);
        let eps = NT.obliquity_of_ecliptic(jd);
        let x = self.sn.term_x(g_lat, elev);
        let y = self.sn.term_y(g_lat, elev);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.deg(
            (MF.rad(lmbd_p).cos()
                * (MF.rad(beta).sin()
                    - MF.rad(phi).sin() * (y * MF.rad(eps).cos() - x * MF.rad(eps).sin() * MF.rad(thta).sin()))
                / n)
                .atan(),
        )
    }

    pub fn moon_topocentric_right_ascension(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let alpha = self.moon_geocentric_right_ascension(jd, delta_t);
        let d_alph = self.parallax_in_the_moon_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        alpha + d_alph
    }

    pub fn moon_topocentric_declination(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let dec = self.moon_geocentric_declination(jd, delta_t);
        let y = self.sn.term_y(g_lat, elev);
        let x = self.sn.term_x(g_lat, elev);
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        let d_alph = self.parallax_in_the_moon_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        let ha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);

        MF.deg(
            ((MF.rad(dec).sin() - y * MF.rad(phi).sin()) * MF.rad(d_alph).cos())
                .atan2(MF.rad(dec).cos() - x * MF.rad(phi).sin() * MF.rad(ha).cos()),
        )
    }

    pub fn moon_topocentric_greenwich_hour_angle(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let gast = self.sn.greenwich_apparent_siderial_time(jd, delta_t);
        let alph = self.moon_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(gast - alph, 360.0)
    }

    pub fn moon_topocentric_local_hour_angel(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let lha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);
        let d_alph = self.parallax_in_the_moon_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        lha - d_alph
    }

    pub fn moon_topocentric_semidiameter(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd_p = self.moon_topocentric_longitude(jd, delta_t, g_lon, g_lat, elev);
        let beta_p = self.moon_topocentric_latitude(jd, delta_t, g_lon, g_lat, elev);
        let s = self.moon_geocentric_semidiameter(jd, delta_t);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.deg((MF.rad(lmbd_p).cos() * MF.rad(beta_p).cos() * MF.rad(s).sin() / n).asin())
    }

    pub fn moon_topocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lha_p = self.moon_topocentric_local_hour_angel(jd, delta_t, g_lon, g_lat, elev);
        let dlt_p = self.moon_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg(
                MF.rad(lha_p)
                    .sin()
                    .atan2(MF.rad(lha_p).cos() * MF.rad(g_lat).sin() - MF.rad(dlt_p).tan() * MF.rad(g_lat).cos()),
            ) + 180.0,
            360.0,
        )
    }

    /// Tinggi topozentrik Bulan; `opt` memilih hasil:
    ///
    /// - htu  = Airless topocentric altitude of The Moon's Upper Limb
    /// - htc  = Airless topocentric altitude of The Moon's Center Limb (bawaan)
    /// - htl  = Airless topocentric altitude of The Moon's Lower Limb
    /// - htal = Apparent topocentric altitude of The Moon's Lower Limb
    /// - htac = Apparent topocentric altitude of The Moon's Center Limb
    /// - htau = Apparent topocentric altitude of The Moon's Upper Limb
    /// - htou = Observed altitude of The Moon's Upper Limb
    /// - htoc = Observed altitude of The Moon's Center Limb
    /// - htol = Observed altitude of The Moon's Lower Limb
    /// - Rhtc / Rhtu / Rhtl = refraksi; Dip = kerendahan ufuk
    #[allow(clippy::too_many_arguments)]
    pub fn moon_topocentric_altitude(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        opt: &str,
    ) -> f64 {
        let dec = self.moon_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let l_ha = self.moon_topocentric_local_hour_angel(jd, delta_t, g_lon, g_lat, elev);

        let htc = MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(dec).sin() + MF.rad(g_lat).cos() * MF.rad(dec).cos() * MF.rad(l_ha).cos())
                .asin(),
        );

        let dip = 1.75 / 60.0 * elev.sqrt();
        let sdc = self.moon_topocentric_semidiameter(jd, delta_t, g_lon, g_lat, elev);

        let htu = htc + sdc;
        let htl = htc - sdc;

        let rhtu = self.sn.atmospheric_refraction_from_airless_altitude(htu, pres, temp);
        let rhtc = self.sn.atmospheric_refraction_from_airless_altitude(htc, pres, temp);
        let rhtl = self.sn.atmospheric_refraction_from_airless_altitude(htl, pres, temp);

        let htau = htu + rhtu;
        let htac = htc + rhtc;
        let htal = htl + rhtl;

        let htoc = htac + dip;
        let htou = htau + dip;
        let htol = htal + dip;

        match opt {
            // Airless Altitude
            "htu" => htu,
            "htc" => htc,
            "htl" => htl,
            // Apparent Altitude
            "htau" => htau,
            "htac" => htac,
            "htal" => htal,
            // Observered Altitude
            "htou" => htou,
            "htoc" => htoc,
            "htol" => htol,
            // Refraksi
            "Rhtc" => rhtc,
            "Rhtu" => rhtu,
            "Rhtl" => rhtl,
            // Dip
            "Dip" => dip,
            _ => htc,
        }
    }

    pub fn moon_sun_topocentric_elongation(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let dlta_s = self.sn.sun_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let alph_s = self.sn.sun_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        let dlta_m = self.moon_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let alph_m = self.moon_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        MF.deg(
            (MF.rad(dlta_s).sin() * MF.rad(dlta_m).sin()
                + MF.rad(dlta_s).cos() * MF.rad(dlta_m).cos() * MF.rad(alph_s - alph_m).cos())
            .acos(),
        )
    }

    pub fn moon_topocentric_phase_angle(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let r_sn = self.sn.sun_geocentric_distance(jd, "KM");
        let r_mn = self.moon_geocentric_distance(jd, "KM");
        let d = self.moon_sun_topocentric_elongation(jd, delta_t, g_lon, g_lat, elev);

        MF.deg((r_sn * MF.rad(d).sin()).atan2(r_mn - r_sn * MF.rad(d).cos()))
    }

    pub fn moon_topocentric_disk_illuminated_fraction(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let r_sn = self.sn.sun_geocentric_distance(jd, "KM");
        let r_mn = self.moon_geocentric_distance(jd, "KM");
        let d = self.moon_sun_topocentric_elongation(jd, delta_t, g_lon, g_lat, elev);

        let i = MF.deg((r_sn * MF.rad(d).sin()).atan2(r_mn - r_sn * MF.rad(d).cos()));

        ((1.0 + MF.rad(i).cos()) / 2.0) * 100.0
    }

    pub fn moon_topocentric_bright_limb_angle(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let dlta_sn = self.sn.sun_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let alph_sn = self.sn.sun_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        let dlta_mn = self.moon_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let alph_mn = self.moon_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg((MF.rad(dlta_sn).cos() * MF.rad(alph_sn - alph_mn).sin()).atan2(
                MF.rad(dlta_sn).sin() * MF.rad(dlta_mn).cos()
                    - MF.rad(dlta_sn).cos() * MF.rad(dlta_mn).sin() * MF.rad(alph_sn - alph_mn).cos(),
            )),
            360.0,
        )
    }

    pub fn moon_phases_modified(&self, hijri_month: i32, hijri_year: i32, moon_phase_kind: i32) -> f64 {
        let mut k = f64::from(hijri_month + 12 * hijri_year - 17050);

        let k_ii = match moon_phase_kind {
            1 => 0.0,
            2 => 0.25,
            3 => 0.5,
            4 => 0.75,
            _ => 0.0,
        };

        k = MF.floor(k) + k_ii;

        let t = k / 1236.85;
        let t2 = t * t;
        let t3 = t2 * t;
        let t4 = t3 * t;

        let jde_mmp = 2451550.09766 + 29.530588861 * k + 0.00015437 * t2 - 0.00000015 * t3 + 0.00000000073 * t4;

        let e = 1.0 - 0.002516 * t - 0.0000074 * t2;

        let mut m = 2.5534 + 29.1053567 * k - 0.0000014 * t2 - 0.00000011 * t3;
        m = MF.rad(MF.modulo(m, 360.0));

        let mut mp = 201.5643 + 385.81693528 * k + 0.0107582 * t2 + 0.00001238 * t3 - 0.000000058 * t4;
        mp = MF.rad(MF.modulo(mp, 360.0));

        let mut f = 160.7108 + 390.67050284 * k - 0.0016118 * t2 - 0.00000227 * t3 + 0.000000011 * t4;
        f = MF.rad(MF.modulo(f, 360.0));

        let mut om = 124.7746 - 1.56375588 * k + 0.0020672 * t2 + 0.00000215 * t3;
        om = MF.rad(MF.modulo(om, 360.0));

        let a1 = MF.rad(MF.modulo(299.77 + 0.107408 * k - 0.009173 * t * t, 360.0));
        let a2 = MF.rad(MF.modulo(251.88 + 0.016321 * k, 360.0));
        let a3 = MF.rad(MF.modulo(251.83 + 26.651886 * k, 360.0));
        let a4 = MF.rad(MF.modulo(349.42 + 36.412478 * k, 360.0));
        let a5 = MF.rad(MF.modulo(84.66 + 18.206239 * k, 360.0));
        let a6 = MF.rad(MF.modulo(141.74 + 53.303771 * k, 360.0));
        let a7 = MF.rad(MF.modulo(207.14 + 2.453732 * k, 360.0));
        let a8 = MF.rad(MF.modulo(154.84 + 7.30686 * k, 360.0));
        let a9 = MF.rad(MF.modulo(34.52 + 27.261239 * k, 360.0));
        let a10 = MF.rad(MF.modulo(207.19 + 0.121824 * k, 360.0));
        let a11 = MF.rad(MF.modulo(291.34 + 1.844379 * k, 360.0));
        let a12 = MF.rad(MF.modulo(161.72 + 24.198154 * k, 360.0));
        let a13 = MF.rad(MF.modulo(239.56 + 25.513099 * k, 360.0));
        let a14 = MF.rad(MF.modulo(331.55 + 3.592518 * k, 360.0));

        let mut jde_corr1: f64;
        match moon_phase_kind {
            1 => {
                jde_corr1 = -0.4072 * mp.sin()
                    + 0.17241 * e * m.sin()
                    + 0.01608 * (2.0 * mp).sin()
                    + 0.01039 * (2.0 * f).sin()
                    + 0.00739 * e * (mp - m).sin()
                    - 0.00514 * e * (mp + m).sin()
                    + 0.00208 * e * e * (2.0 * m).sin()
                    - 0.00111 * (mp - 2.0 * f).sin()
                    - 0.00057 * (mp + 2.0 * f).sin()
                    + 0.00056 * e * (2.0 * mp + m).sin()
                    - 0.00042 * (3.0 * mp).sin()
                    + 0.00042 * e * (m + 2.0 * f).sin()
                    + 0.00038 * e * (m - 2.0 * f).sin()
                    - 0.00024 * e * (2.0 * mp - m).sin()
                    - 0.00017 * om.sin()
                    - 0.00007 * (mp + 2.0 * m).sin()
                    + 0.00004 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00004 * (3.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00003 * (mp + m + 2.0 * f).sin()
                    + 0.00003 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (mp - m - 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin()
                    + 0.00002 * (4.0 * mp).sin();
            }
            3 => {
                jde_corr1 = -0.40614 * mp.sin()
                    + 0.17302 * e * m.sin()
                    + 0.01614 * (2.0 * mp).sin()
                    + 0.01043 * (2.0 * f).sin()
                    + 0.00734 * e * (mp - m).sin()
                    - 0.00514 * e * (mp + m).sin()
                    + 0.00209 * e * e * (2.0 * m).sin()
                    - 0.00111 * (mp - 2.0 * f).sin()
                    - 0.00057 * (mp + 2.0 * f).sin()
                    + 0.00056 * e * (2.0 * mp + m).sin()
                    - 0.00042 * (3.0 * mp).sin()
                    + 0.00042 * e * (m + 2.0 * f).sin()
                    + 0.00038 * e * (m - 2.0 * f).sin()
                    - 0.00024 * e * (2.0 * mp - m).sin()
                    - 0.00017 * om.sin()
                    - 0.00007 * (mp + 2.0 * m).sin()
                    + 0.00004 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00004 * (3.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00003 * (mp + m + 2.0 * f).sin()
                    + 0.00003 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (mp - m - 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin()
                    + 0.00002 * (4.0 * mp).sin();
            }
            2 | 4 => {
                jde_corr1 = -0.62801 * mp.sin() + 0.17172 * e * m.sin() - 0.01183 * e * (mp + m).sin()
                    + 0.00862 * (2.0 * mp).sin()
                    + 0.00804 * (2.0 * f).sin()
                    + 0.00454 * e * (mp - m).sin()
                    + 0.00204 * e * e * (2.0 * m).sin()
                    - 0.0018 * (mp - 2.0 * f).sin()
                    - 0.0007 * (mp + 2.0 * f).sin()
                    - 0.0004 * (3.0 * mp).sin()
                    - 0.00034 * e * (2.0 * mp - m).sin()
                    + 0.00032 * e * (m + 2.0 * f).sin()
                    + 0.00032 * e * (m - 2.0 * f).sin()
                    - 0.00028 * e * e * (mp + 2.0 * m).sin()
                    + 0.00027 * e * (2.0 * mp + m).sin()
                    - 0.00017 * om.sin()
                    - 0.00005 * (mp - m - 2.0 * f).sin()
                    + 0.00004 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00004 * (mp + m + 2.0 * f).sin()
                    + 0.00004 * (mp - 2.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (3.0 * m).sin()
                    + 0.00002 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00002 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin();
            }
            _ => {
                jde_corr1 = 0.0;
            }
        }

        // Extra correction for Quarter phases
        if moon_phase_kind == 2 || moon_phase_kind == 4 {
            let w = 0.00306 - 0.00038 * e * m.cos() + 0.00026 * mp.cos() - 0.00002 * (mp - m).cos()
                + 0.00002 * (mp + m).cos()
                + 0.00002 * (2.0 * f).cos();
            if moon_phase_kind == 2 {
                jde_corr1 += w;
            } else if moon_phase_kind == 4 {
                jde_corr1 -= w;
            }
        }

        let jde_corr2 = 0.000325 * a1.sin()
            + 0.000165 * a2.sin()
            + 0.000164 * a3.sin()
            + 0.000126 * a4.sin()
            + 0.00011 * a5.sin()
            + 0.000062 * a6.sin()
            + 0.00006 * a7.sin()
            + 0.000056 * a8.sin()
            + 0.000047 * a9.sin()
            + 0.000042 * a10.sin()
            + 0.00004 * a11.sin()
            + 0.000037 * a12.sin()
            + 0.000035 * a13.sin()
            + 0.000023 * a14.sin();

        jde_mmp + jde_corr1 + jde_corr2
    }

    pub fn jde_eclipse_modified(&self, hijri_month: i32, hijri_year: i32, eclipse_kind: i32) -> f64 {
        let k = match eclipse_kind {
            1 => MF.floor(f64::from(hijri_month + 12 * hijri_year) - 17048.5) + 0.0,
            2 => (f64::from(hijri_month + 12 * hijri_year) - 17049.5).floor() + 0.5,
            _ => (f64::from(hijri_month + 12 * hijri_year) - 17048.5).floor() + 0.0,
        };

        let t = k / 1236.85;
        let t2 = t * t;
        let t3 = t2 * t;
        let t4 = t3 * t;

        let jde_mmp = 2451550.09766 + 29.530588861 * k + 0.00015437 * t2 - 0.000000150 * t3 + 0.00000000073 * t4;

        let e = 1.0 - 0.002516 * t - 0.0000074 * t2;

        let mut m = 2.5534 + 29.1053567 * k - 0.0000014 * t2 - 0.00000011 * t3;
        m = MF.rad(MF.modulo(m, 360.0));

        let mut mp = 201.5643 + 385.81693528 * k + 0.0107582 * t2 + 0.00001238 * t3 - 0.000000058 * t4;
        mp = MF.rad(MF.modulo(mp, 360.0));

        let mut f = 160.7108 + 390.67050284 * k - 0.0016118 * t2 - 0.00000227 * t3 + 0.000000011 * t4;
        f = MF.rad(MF.modulo(f, 360.0));

        let mut omg = 124.7746 - 1.56375588 * k + 0.0020672 * t2 + 0.00000215 * t3;
        omg = MF.rad(MF.modulo(omg, 360.0));

        if MF.abs(f.sin()) > 0.36 {
            0.0
        } else {
            let mut f1 = MF.deg(f) - 0.02665 * omg.sin();
            f1 = MF.rad(MF.modulo(f1, 360.0));

            let mut a1 = 299.77 + 0.107408 * k - 0.009173 * t2;
            a1 = MF.rad(MF.modulo(a1, 360.0));

            let mut jde_corr: f64;
            match eclipse_kind {
                1 => {
                    jde_corr = -0.4075 * mp.sin() + 0.1721 * e * m.sin();
                }
                2 => {
                    jde_corr = -0.4065 * mp.sin() + 0.1727 * e * m.sin();
                }
                _ => {
                    jde_corr = -0.4075 * mp.sin() + 0.1721 * e * m.sin();
                }
            }

            jde_corr = jde_corr + 0.0161 * (2.0 * mp).sin() - 0.0097 * (2.0 * f1).sin() + 0.0073 * e * (mp - m).sin()
                - 0.0050 * e * (mp + m).sin()
                - 0.0023 * (mp - 2.0 * f1).sin()
                + 0.0021 * e * (2.0 * m).sin()
                + 0.0012 * (mp + 2.0 * f1).sin()
                + 0.0006 * e * (2.0 * mp + m).sin()
                - 0.0004 * (3.0 * mp).sin()
                - 0.0003 * e * (m + 2.0 * f1).sin()
                + 0.0003 * a1.sin()
                - 0.0002 * e * (m - 2.0 * f1).sin()
                - 0.0002 * e * (2.0 * mp - m).sin()
                - 0.0002 * omg.sin();

            jde_mmp + jde_corr
        }
    }

    pub fn moon_phases_modified_jd(&self, jd: f64, moon_phase_kind: i32) -> f64 {
        // Perhitungan nilai k (nomor fase bulan sejak Januari 2000)
        // k = 0 adalah nomor fase bulan baru pada 6 Januari 2000
        let mut k = MF.floor((jd - 2451548.0) / 29.530589);

        let k_ii = match moon_phase_kind {
            1 => 0.0,
            2 => 0.25,
            3 => 0.5,
            4 => 0.75,
            _ => 0.0,
        };

        k = MF.floor(k) + k_ii;

        let t = k / 1236.85;
        let t2 = t * t;
        let t3 = t2 * t;
        let t4 = t3 * t;

        let jde_mmp = 2451550.09766 + 29.530588861 * k + 0.00015437 * t2 - 0.00000015 * t3 + 0.00000000073 * t4;

        let e = 1.0 - 0.002516 * t - 0.0000074 * t2;

        let mut m = 2.5534 + 29.1053567 * k - 0.0000014 * t2 - 0.00000011 * t3;
        m = MF.rad(MF.modulo(m, 360.0));

        let mut mp = 201.5643 + 385.81693528 * k + 0.0107582 * t2 + 0.00001238 * t3 - 0.000000058 * t4;
        mp = MF.rad(MF.modulo(mp, 360.0));

        let mut f = 160.7108 + 390.67050284 * k - 0.0016118 * t2 - 0.00000227 * t3 + 0.000000011 * t4;
        f = MF.rad(MF.modulo(f, 360.0));

        let mut om = 124.7746 - 1.56375588 * k + 0.0020672 * t2 + 0.00000215 * t3;
        om = MF.rad(MF.modulo(om, 360.0));

        let a1 = MF.rad(MF.modulo(299.77 + 0.107408 * k - 0.009173 * t * t, 360.0));
        let a2 = MF.rad(MF.modulo(251.88 + 0.016321 * k, 360.0));
        let a3 = MF.rad(MF.modulo(251.83 + 26.651886 * k, 360.0));
        let a4 = MF.rad(MF.modulo(349.42 + 36.412478 * k, 360.0));
        let a5 = MF.rad(MF.modulo(84.66 + 18.206239 * k, 360.0));
        let a6 = MF.rad(MF.modulo(141.74 + 53.303771 * k, 360.0));
        let a7 = MF.rad(MF.modulo(207.14 + 2.453732 * k, 360.0));
        let a8 = MF.rad(MF.modulo(154.84 + 7.30686 * k, 360.0));
        let a9 = MF.rad(MF.modulo(34.52 + 27.261239 * k, 360.0));
        let a10 = MF.rad(MF.modulo(207.19 + 0.121824 * k, 360.0));
        let a11 = MF.rad(MF.modulo(291.34 + 1.844379 * k, 360.0));
        let a12 = MF.rad(MF.modulo(161.72 + 24.198154 * k, 360.0));
        let a13 = MF.rad(MF.modulo(239.56 + 25.513099 * k, 360.0));
        let a14 = MF.rad(MF.modulo(331.55 + 3.592518 * k, 360.0));

        let mut jde_corr1: f64;
        match moon_phase_kind {
            1 => {
                jde_corr1 = -0.4072 * mp.sin()
                    + 0.17241 * e * m.sin()
                    + 0.01608 * (2.0 * mp).sin()
                    + 0.01039 * (2.0 * f).sin()
                    + 0.00739 * e * (mp - m).sin()
                    - 0.00514 * e * (mp + m).sin()
                    + 0.00208 * e * e * (2.0 * m).sin()
                    - 0.00111 * (mp - 2.0 * f).sin()
                    - 0.00057 * (mp + 2.0 * f).sin()
                    + 0.00056 * e * (2.0 * mp + m).sin()
                    - 0.00042 * (3.0 * mp).sin()
                    + 0.00042 * e * (m + 2.0 * f).sin()
                    + 0.00038 * e * (m - 2.0 * f).sin()
                    - 0.00024 * e * (2.0 * mp - m).sin()
                    - 0.00017 * om.sin()
                    - 0.00007 * (mp + 2.0 * m).sin()
                    + 0.00004 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00004 * (3.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00003 * (mp + m + 2.0 * f).sin()
                    + 0.00003 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (mp - m - 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin()
                    + 0.00002 * (4.0 * mp).sin();
            }
            3 => {
                jde_corr1 = -0.40614 * mp.sin()
                    + 0.17302 * e * m.sin()
                    + 0.01614 * (2.0 * mp).sin()
                    + 0.01043 * (2.0 * f).sin()
                    + 0.00734 * e * (mp - m).sin()
                    - 0.00514 * e * (mp + m).sin()
                    + 0.00209 * e * e * (2.0 * m).sin()
                    - 0.00111 * (mp - 2.0 * f).sin()
                    - 0.00057 * (mp + 2.0 * f).sin()
                    + 0.00056 * e * (2.0 * mp + m).sin()
                    - 0.00042 * (3.0 * mp).sin()
                    + 0.00042 * e * (m + 2.0 * f).sin()
                    + 0.00038 * e * (m - 2.0 * f).sin()
                    - 0.00024 * e * (2.0 * mp - m).sin()
                    - 0.00017 * om.sin()
                    - 0.00007 * (mp + 2.0 * m).sin()
                    + 0.00004 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00004 * (3.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00003 * (mp + m + 2.0 * f).sin()
                    + 0.00003 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (mp - m - 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin()
                    + 0.00002 * (4.0 * mp).sin();
            }
            2 | 4 => {
                jde_corr1 = -0.62801 * mp.sin() + 0.17172 * e * m.sin() - 0.01183 * e * (mp + m).sin()
                    + 0.00862 * (2.0 * mp).sin()
                    + 0.00804 * (2.0 * f).sin()
                    + 0.00454 * e * (mp - m).sin()
                    + 0.00204 * e * e * (2.0 * m).sin()
                    - 0.0018 * (mp - 2.0 * f).sin()
                    - 0.0007 * (mp + 2.0 * f).sin()
                    - 0.0004 * (3.0 * mp).sin()
                    - 0.00034 * e * (2.0 * mp - m).sin()
                    + 0.00032 * e * (m + 2.0 * f).sin()
                    + 0.00032 * e * (m - 2.0 * f).sin()
                    - 0.00028 * e * e * (mp + 2.0 * m).sin()
                    + 0.00027 * e * (2.0 * mp + m).sin()
                    - 0.00017 * om.sin()
                    - 0.00005 * (mp - m - 2.0 * f).sin()
                    + 0.00004 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00004 * (mp + m + 2.0 * f).sin()
                    + 0.00004 * (mp - 2.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (3.0 * m).sin()
                    + 0.00002 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00002 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin();
            }
            _ => {
                jde_corr1 = 0.0;
            }
        }

        // Koreksi tambahan untuk Kuartal (First/Last Quarter)
        if moon_phase_kind == 2 || moon_phase_kind == 4 {
            let w = 0.00306 - 0.00038 * e * m.cos() + 0.00026 * mp.cos() - 0.00002 * (mp - m).cos()
                + 0.00002 * (mp + m).cos()
                + 0.00002 * (2.0 * f).cos();
            if moon_phase_kind == 2 {
                jde_corr1 += w;
            } else if moon_phase_kind == 4 {
                jde_corr1 -= w;
            }
        }

        let jde_corr2 = 0.000325 * a1.sin()
            + 0.000165 * a2.sin()
            + 0.000164 * a3.sin()
            + 0.000126 * a4.sin()
            + 0.00011 * a5.sin()
            + 0.000062 * a6.sin()
            + 0.00006 * a7.sin()
            + 0.000056 * a8.sin()
            + 0.000047 * a9.sin()
            + 0.000042 * a10.sin()
            + 0.00004 * a11.sin()
            + 0.000037 * a12.sin()
            + 0.000035 * a13.sin()
            + 0.000023 * a14.sin();

        jde_mmp + jde_corr1 + jde_corr2
    }

    /// CATATAN: interpolasi 3 titik atas selisih bujur Matahari−Bulan tidak menangani loncatan 0°/360°
    /// (bila salah satu bujur melewati 0° di sekitar ijtimak hasilnya bisa meleset) — perilaku Dart dipertahankan.
    pub fn geocentric_conjunction(&mut self, hijri_month: i32, hijri_year: i32, delta_t: f64, opt_r: &str) -> f64 {
        let mut jd_nm_geo = 0.0;
        let jd_nm = self.moon_phases_modified(hijri_month, hijri_year, 1);

        let x1 = jd_nm - 1.0 / 24.0;
        let x2 = jd_nm;
        let x3 = jd_nm + 1.0 / 24.0;

        let y1 =
            self.sn.sun_geocentric_longitude(x1, delta_t, "Appa") - self.moon_geocentric_longitude(x1, delta_t, "Appa");
        let y2 =
            self.sn.sun_geocentric_longitude(x2, delta_t, "Appa") - self.moon_geocentric_longitude(x2, delta_t, "Appa");
        let y3 =
            self.sn.sun_geocentric_longitude(x3, delta_t, "Appa") - self.moon_geocentric_longitude(x3, delta_t, "Appa");

        let a = y2 - y1;
        let b = y3 - y2;
        let c = b - a;

        let mut n0 = 0.0;

        for _i in 1..=2 {
            n0 = -2.0 * y2 / (a + b + c * n0);
            jd_nm_geo = jd_nm + n0 / 24.0;
        }

        let lon_g = self.sn.sun_geocentric_longitude(jd_nm_geo, delta_t, "Appa");

        match opt_r {
            "Ijtima" => jd_nm_geo,
            "Bujur" => lon_g,
            _ => jd_nm_geo,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn topocentric_conjunction(
        &mut self,
        hijri_month: i32,
        hijri_year: i32,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        opt_r: &str,
    ) -> f64 {
        let mut jd_nm_topo = 0.0;
        let jd_nm = self.moon_phases_modified(hijri_month, hijri_year, 1);

        let x1 = jd_nm - 1.0 / 24.0;
        let x2 = jd_nm;
        let x3 = jd_nm + 1.0 / 24.0;

        let y1 = self.sn.sun_topocentric_longitude(x1, delta_t, g_lon, g_lat, elev)
            - self.moon_topocentric_longitude(x1, delta_t, g_lon, g_lat, elev);
        let y2 = self.sn.sun_topocentric_longitude(x2, delta_t, g_lon, g_lat, elev)
            - self.moon_topocentric_longitude(x2, delta_t, g_lon, g_lat, elev);
        let y3 = self.sn.sun_topocentric_longitude(x3, delta_t, g_lon, g_lat, elev)
            - self.moon_topocentric_longitude(x3, delta_t, g_lon, g_lat, elev);

        let a = y2 - y1;
        let b = y3 - y2;
        let c = b - a;

        let mut n0 = 0.0;
        n0 = -2.0 * y2 / (a + b + c * n0);

        for _i in 1..=3 {
            n0 = -2.0 * y2 / (a + b + c * n0);
            jd_nm_topo = jd_nm + n0 / 24.0;
        }

        let lon_t = self.sn.sun_topocentric_longitude(jd_nm_topo, delta_t, g_lon, g_lat, elev);

        match opt_r {
            "Ijtima" => jd_nm_topo,
            "Bujur" => lon_t,
            _ => jd_nm_topo,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn moon_transit_rise_set(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        _elev: f64,
        tm_zn: f64,
        trs_type: &str,
        max_itr: i32,
    ) -> f64 {
        let mut dltm = 0.0;
        let mut ttrs = 0.0;

        // CATATAN: `tmZn` dipakai sebagai jam lokal sekaligus zona waktu (→ 0h UT), lalu mundur 1 hari.
        let mut jd00_ut = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), tm_zn, tm_zn) + -1.0;

        for _d_itr in 1..=3 {
            let jde00_ut = jd00_ut + DT.delta_t(jd00_ut) / 86400.0;
            let alpha_mm1d = self.moon_geocentric_right_ascension(jde00_ut - 1.0, 0.0);
            let alpha_m00d = self.moon_geocentric_right_ascension(jde00_ut - 0.0, 0.0);
            let alpha_mp1d = self.moon_geocentric_right_ascension(jde00_ut + 1.0, 0.0);

            let (delta_mm1d, delta_m00d, delta_mp1d);
            if trs_type == "TRANSIT" {
                delta_m00d = 0.0;
                delta_mm1d = 0.0;
                delta_mp1d = 0.0;
            } else {
                delta_mm1d = self.moon_geocentric_declination(jde00_ut - 1.0, 0.0);
                delta_m00d = self.moon_geocentric_declination(jde00_ut - 0.0, 0.0);
                delta_mp1d = self.moon_geocentric_declination(jde00_ut + 1.0, 0.0);
            }

            let pi = self.moon_equatorial_horizontal_parallax(jde00_ut, 0.0);

            let h0 = -(34.0 / 60.0) + 0.7275 * pi; //- 0.0353 * math.Sqrt(elev);
            let cos_ha0 = (MF.rad(h0).sin() - MF.rad(g_lat).sin() * MF.rad(delta_m00d).sin())
                / (MF.rad(g_lat).cos() * MF.rad(delta_m00d).cos());

            let ha0 = if cos_ha0.abs() <= 1.0 {
                MF.deg(cos_ha0.acos())
            } else {
                // CATATAN: |cosHA0| > 1 (Bulan tak terbit/terbenam) → ha0 = 0, RISE/SET jadi setara TRANSIT.
                0.0
            };

            let t = (jde00_ut - 2451545.0) / 36525.0;

            let mut theta0 = (100.46061837) + (36000.770053608 * t) + (0.000387933 * t * t)
                - (t.powf(3.0) / 38710000.0)
                + (NT.nutation_in_longitude(jde00_ut) * MF.rad(NT.obliquity_of_ecliptic(jde00_ut)).cos());

            theta0 = MF.modulo(theta0, 360.0);

            let mut m = (alpha_m00d - g_lon - theta0) / 360.0;

            match trs_type {
                "TRANSIT" => {
                    // m = m (tidak berubah)
                }
                "RISE" => {
                    m -= ha0 / 360.0;
                }
                "SET" => {
                    m += ha0 / 360.0;
                }
                _ => {}
            }

            m = MF.modulo(m, 1.0);

            for _itr in 1..=max_itr {
                let mut s_theta0 = theta0 + 360.985647 * m;
                s_theta0 = MF.modulo(s_theta0, 360.0);
                let n_t = m;
                let alpha_m = MF.modulo(
                    alpha_m00d
                        + n_t / 2.0
                            * (MF.modulo(alpha_m00d - alpha_mm1d, 360.0)
                                + MF.modulo(alpha_mp1d - alpha_m00d, 360.0)
                                + n_t
                                    * (MF.modulo(alpha_mp1d - alpha_m00d, 360.0)
                                        - MF.modulo(alpha_m00d - alpha_mm1d, 360.0))),
                    360.0,
                );

                let delta_m = if trs_type == "TRANSIT" {
                    0.0
                } else {
                    delta_m00d
                        + n_t / 2.0
                            * ((delta_m00d - delta_mm1d)
                                + (delta_mp1d - delta_m00d)
                                + n_t * ((delta_mp1d - delta_m00d) - (delta_m00d - delta_mm1d)))
                };

                let mut ha = s_theta0 + g_lon - alpha_m;

                if MF.modulo(ha, 360.0) > 180.0 {
                    ha = MF.modulo(ha, 360.0) - 360.0;
                } else {
                    ha = MF.modulo(ha, 360.0);
                }

                let h = MF.deg(
                    (MF.rad(g_lat).sin() * MF.rad(delta_m).sin()
                        + MF.rad(g_lat).cos() * MF.rad(delta_m).cos() * MF.rad(ha).cos())
                    .asin(),
                );

                match trs_type {
                    "TRANSIT" => {
                        dltm = -ha / 360.0;
                    }
                    "RISE" | "SET" => {
                        dltm = (h - h0) / (360.0 * MF.rad(delta_m).cos() * MF.rad(g_lat).cos() * MF.rad(ha).sin());
                    }
                    _ => {}
                }

                m = MF.modulo(m + dltm, 1.0);
            }

            let jd_trs = jd00_ut + m;
            let jd00_lt = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), 0.0, tm_zn);
            // CATATAN: Dart menghitung ttrs di sini lalu menimpanya di bawah; pemanggilan dipertahankan.
            let _ = parse_float(&JD.jdkm(jd_trs, tm_zn, "JAMDES"));

            if (jd_trs >= (jd00_lt + 0.0)) && (jd_trs <= (jd00_lt + 1.0)) {
                ttrs = parse_float(&JD.jdkm(jd_trs, tm_zn, "JAMDES"));
            } else {
                jd00_ut += 1.0;
                // CATATAN: 0 juga berarti "tidak ditemukan", ambigu dengan pukul 00:00.
                ttrs = 0.0;
            }
        }
        ttrs
    }
}
