//! Port `SunCalculator` (persis_times/lib/src/core/astronomy/sun_function_meeus.dart).

// Koefisien deret ditulis seperti tabel Meeus/Dart (mis. fase 3.14/3.142 adalah data, bukan π).
#![allow(clippy::approx_constant)]

use crate::dart::clean_opt;
use crate::{DynamicalTime, JulianDay, MathFunction, NutationCalculator};

const MF: MathFunction = MathFunction;
const NT: NutationCalculator = NutationCalculator;
const DT: DynamicalTime = DynamicalTime;
const JD: JulianDay = JulianDay;

/// Posisi Matahari VSOP87 tereduksi (Meeus bab 25 & 32). `SunCalculator::default()` langsung bisa dipakai.
///
/// Menyimpan cache L/B/R per jd (seperti Dart/Java), disimpan per nilai; karena itu method yang (secara langsung
/// atau tidak) memakai L/B/R menerima `&mut self`.
///
/// earthHeliocentricLongitude, earthHeliocentricLatitude, dan earthRadiusVector hanya bergantung pada `jd`
/// (TIDAK ada deltaT di versi Meeus ini — tau = (jd - 2451545)/365250 langsung dari jd). Method lain
/// memanggil satu atau lebih dari ketiganya dengan `jd` yang sama dalam satu iterasi → cache berbasis `jd`
/// sudah cukup.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SunCalculator {
    cache_l: Option<(f64, f64)>,
    cache_b: Option<(f64, f64)>,
    cache_r: Option<(f64, f64)>,
}

impl SunCalculator {
    /// EarthHeliocentricLongitude — DENGAN CACHE.
    pub fn earth_heliocentric_longitude(&mut self, jd: f64) -> f64 {
        // ✅ Cek cache dulu
        if let Some((c_jd, c_val)) = self.cache_l {
            if c_jd == jd {
                return c_val;
            }
        }

        let tau = (jd - 2451545.0) / 365250.0;

        // L0
        let mut l0 = 0.0;
        l0 += 175347046.0 * (0.0 + 0.0 * tau).cos();
        l0 += 3341656.0 * (4.6692568 + 6283.07585 * tau).cos();
        l0 += 34894.0 * (4.6261 + 12566.1517 * tau).cos();
        l0 += 3497.0 * (2.7441 + 5753.3849 * tau).cos();
        l0 += 3418.0 * (2.8289 + 3.5231 * tau).cos();
        l0 += 3136.0 * (3.6277 + 77713.7715 * tau).cos();
        l0 += 2676.0 * (4.4181 + 7860.4194 * tau).cos();
        l0 += 2343.0 * (6.1352 + 3930.2097 * tau).cos();
        l0 += 1324.0 * (0.7425 + 11506.7698 * tau).cos();
        l0 += 1273.0 * (2.0371 + 529.691 * tau).cos();
        l0 += 1199.0 * (1.1096 + 1577.3435 * tau).cos();
        l0 += 990.0 * (5.233 + 5884.927 * tau).cos();
        l0 += 902.0 * (2.045 + 26.298 * tau).cos();
        l0 += 857.0 * (3.508 + 398.149 * tau).cos();
        l0 += 780.0 * (1.179 + 5223.694 * tau).cos();
        l0 += 753.0 * (2.533 + 5507.553 * tau).cos();
        l0 += 505.0 * (4.583 + 18849.228 * tau).cos();
        l0 += 492.0 * (4.205 + 775.523 * tau).cos();
        l0 += 357.0 * (2.92 + 0.067 * tau).cos();
        l0 += 317.0 * (5.849 + 11790.629 * tau).cos();
        l0 += 284.0 * (1.899 + 796.298 * tau).cos();
        l0 += 271.0 * (0.315 + 10977.079 * tau).cos();
        l0 += 243.0 * (0.345 + 5486.778 * tau).cos();
        l0 += 206.0 * (4.806 + 2544.314 * tau).cos();
        l0 += 205.0 * (1.869 + 5573.143 * tau).cos();
        l0 += 202.0 * (2.458 + 6069.777 * tau).cos();
        l0 += 156.0 * (0.833 + 213.299 * tau).cos();
        l0 += 132.0 * (3.411 + 2942.463 * tau).cos();
        l0 += 126.0 * (1.083 + 20.775 * tau).cos();
        l0 += 115.0 * (0.645 + 0.98 * tau).cos();
        l0 += 103.0 * (0.636 + 4694.003 * tau).cos();
        l0 += 102.0 * (0.976 + 15720.839 * tau).cos();
        l0 += 102.0 * (4.267 + 7.114 * tau).cos();
        l0 += 99.0 * (6.21 + 2146.17 * tau).cos();
        l0 += 98.0 * (0.68 + 155.42 * tau).cos();
        l0 += 86.0 * (5.98 + 161000.69 * tau).cos();
        l0 += 85.0 * (1.3 + 6275.96 * tau).cos();
        l0 += 85.0 * (3.67 + 71430.7 * tau).cos();
        l0 += 80.0 * (1.81 + 17260.15 * tau).cos();
        l0 += 79.0 * (3.04 + 12036.46 * tau).cos();
        l0 += 75.0 * (1.76 + 5088.63 * tau).cos();
        l0 += 74.0 * (3.5 + 3154.69 * tau).cos();
        l0 += 74.0 * (4.68 + 801.82 * tau).cos();
        l0 += 70.0 * (0.83 + 9437.76 * tau).cos();
        l0 += 62.0 * (3.98 + 8827.39 * tau).cos();
        l0 += 61.0 * (1.82 + 7084.9 * tau).cos();
        l0 += 57.0 * (2.78 + 6286.6 * tau).cos();
        l0 += 56.0 * (4.39 + 14143.5 * tau).cos();
        l0 += 56.0 * (3.47 + 6279.55 * tau).cos();
        l0 += 52.0 * (0.19 + 12139.55 * tau).cos();
        l0 += 52.0 * (1.33 + 1748.02 * tau).cos();
        l0 += 51.0 * (0.28 + 5856.48 * tau).cos();
        l0 += 49.0 * (0.49 + 1194.45 * tau).cos();
        l0 += 41.0 * (5.37 + 8429.24 * tau).cos();
        l0 += 41.0 * (2.4 + 19651.05 * tau).cos();
        l0 += 39.0 * (6.17 + 10447.39 * tau).cos();
        l0 += 37.0 * (6.04 + 10213.29 * tau).cos();
        l0 += 37.0 * (2.57 + 1059.38 * tau).cos();
        l0 += 36.0 * (1.71 + 2352.87 * tau).cos();
        l0 += 36.0 * (1.78 + 6812.77 * tau).cos();
        l0 += 33.0 * (0.59 + 17789.85 * tau).cos();
        l0 += 30.0 * (0.44 + 83996.85 * tau).cos();
        l0 += 30.0 * (2.74 + 1349.87 * tau).cos();
        l0 += 25.0 * (3.16 + 4690.48 * tau).cos();

        // L1
        let mut l1 = 0.0;
        l1 += 628331966747.0 * (0.0 + 0.0 * tau).cos();
        l1 += 206059.0 * (2.678235 + 6283.07585 * tau).cos();
        l1 += 4303.0 * (2.6351 + 12566.1517 * tau).cos();
        l1 += 425.0 * (1.59 + 3.523 * tau).cos();
        l1 += 119.0 * (5.796 + 26.298 * tau).cos();
        l1 += 109.0 * (2.966 + 1577.344 * tau).cos();
        l1 += 93.0 * (2.59 + 18849.23 * tau).cos();
        l1 += 72.0 * (1.14 + 529.69 * tau).cos();
        l1 += 68.0 * (1.87 + 398.15 * tau).cos();
        l1 += 67.0 * (4.41 + 5507.55 * tau).cos();
        l1 += 59.0 * (2.89 + 5223.69 * tau).cos();
        l1 += 56.0 * (2.17 + 155.42 * tau).cos();
        l1 += 45.0 * (0.4 + 796.3 * tau).cos();
        l1 += 36.0 * (0.47 + 775.52 * tau).cos();
        l1 += 29.0 * (2.65 + 7.11 * tau).cos();
        l1 += 21.0 * (5.34 + 0.98 * tau).cos();
        l1 += 19.0 * (1.85 + 5486.78 * tau).cos();
        l1 += 19.0 * (4.97 + 213.3 * tau).cos();
        l1 += 17.0 * (2.99 + 6275.96 * tau).cos();
        l1 += 16.0 * (0.03 + 2544.31 * tau).cos();
        l1 += 16.0 * (1.43 + 2146.17 * tau).cos();
        l1 += 15.0 * (1.21 + 10977.08 * tau).cos();
        l1 += 12.0 * (2.83 + 1748.02 * tau).cos();
        l1 += 12.0 * (3.26 + 5088.63 * tau).cos();
        l1 += 12.0 * (5.27 + 1194.45 * tau).cos();
        l1 += 12.0 * (2.08 + 4694.0 * tau).cos();
        l1 += 11.0 * (0.77 + 553.57 * tau).cos();
        l1 += 10.0 * (1.3 + 6286.6 * tau).cos();
        l1 += 10.0 * (4.24 + 1349.87 * tau).cos();
        l1 += 9.0 * (2.7 + 242.73 * tau).cos();
        l1 += 9.0 * (5.64 + 951.72 * tau).cos();
        l1 += 8.0 * (5.3 + 2352.87 * tau).cos();
        l1 += 6.0 * (2.65 + 9437.76 * tau).cos();
        l1 += 6.0 * (4.67 + 4690.48 * tau).cos();

        // L2
        let mut l2 = 0.0;
        l2 += 52919.0 * (0.0 + 0.0 * tau).cos();
        l2 += 8720.0 * (1.0721 + 6283.0758 * tau).cos();
        l2 += 309.0 * (0.867 + 12566.152 * tau).cos();
        l2 += 27.0 * (0.05 + 3.52 * tau).cos();
        l2 += 16.0 * (5.19 + 26.3 * tau).cos();
        l2 += 16.0 * (3.68 + 155.42 * tau).cos();
        l2 += 10.0 * (0.76 + 18849.23 * tau).cos();
        l2 += 9.0 * (2.06 + 77713.77 * tau).cos();
        l2 += 7.0 * (0.83 + 775.52 * tau).cos();
        l2 += 5.0 * (4.66 + 1577.34 * tau).cos();
        l2 += 4.0 * (1.03 + 7.11 * tau).cos();
        l2 += 4.0 * (3.44 + 5573.14 * tau).cos();
        l2 += 3.0 * (5.14 + 796.3 * tau).cos();
        l2 += 3.0 * (6.05 + 5507.55 * tau).cos();
        l2 += 3.0 * (1.19 + 242.73 * tau).cos();
        l2 += 3.0 * (6.12 + 529.69 * tau).cos();
        l2 += 3.0 * (0.31 + 398.15 * tau).cos();
        l2 += 3.0 * (2.28 + 553.57 * tau).cos();
        l2 += 2.0 * (4.38 + 5223.69 * tau).cos();
        l2 += 2.0 * (3.75 + 0.98 * tau).cos();

        // L3
        let mut l3 = 0.0;
        l3 += 289.0 * (5.844 + 6283.076 * tau).cos();
        l3 += 35.0 * (0.0 + 0.0 * tau).cos();
        l3 += 17.0 * (5.49 + 12566.15 * tau).cos();
        l3 += 3.0 * (5.2 + 155.42 * tau).cos();
        l3 += 1.0 * (4.72 + 3.52 * tau).cos();
        l3 += 1.0 * (5.3 + 18849.23 * tau).cos();
        l3 += 1.0 * (5.97 + 242.73 * tau).cos();

        // L4
        let mut l4 = 0.0;
        l4 += 114.0 * (3.142 + 0.0 * tau).cos();
        l4 += 8.0 * (4.13 + 6283.08 * tau).cos();
        l4 += 1.0 * (3.84 + 12566.15 * tau).cos();

        // L5
        let mut l5 = 0.0;
        l5 += 1.0 * (3.14 + 0.0 * tau).cos();

        let mut l = (l0 + l1 * tau + l2 * tau.powf(2.0) + l3 * tau.powf(3.0) + l4 * tau.powf(4.0) + l5 * tau.powf(5.0))
            / 100000000.0;
        l = MF.deg(l);
        l = MF.modulo(l, 360.0);

        // ✅ Simpan ke cache sebelum return
        self.cache_l = Some((jd, l));
        l
    }

    /// EarthHeliocentricLatitude — DENGAN CACHE.
    pub fn earth_heliocentric_latitude(&mut self, jd: f64) -> f64 {
        // ✅ Cek cache dulu
        if let Some((c_jd, c_val)) = self.cache_b {
            if c_jd == jd {
                return c_val;
            }
        }

        let tau = (jd - 2451545.0) / 365250.0;

        // B0
        let mut b0 = 0.0;
        b0 += 280.0 * (3.199 + 84334.662 * tau).cos();
        b0 += 102.0 * (5.422 + 5507.553 * tau).cos();
        b0 += 80.0 * (3.88 + 5223.69 * tau).cos();
        b0 += 44.0 * (3.7 + 2352.87 * tau).cos();
        b0 += 32.0 * (4.0 + 1577.34 * tau).cos();

        // B1
        let mut b1 = 0.0;
        b1 += 9.0 * (3.9 + 5507.55 * tau).cos();
        b1 += 6.0 * (1.73 + 5223.69 * tau).cos();

        let mut b = (b0 + b1 * tau) / 100000000.0;
        b = MF.deg(b);

        // ✅ Simpan ke cache sebelum return
        self.cache_b = Some((jd, b));
        b
    }

    /// EarthRadiusVector — DENGAN CACHE.
    pub fn earth_radius_vector(&mut self, jd: f64) -> f64 {
        // ✅ Cek cache dulu
        if let Some((c_jd, c_val)) = self.cache_r {
            if c_jd == jd {
                return c_val;
            }
        }

        let tau = (jd - 2451545.0) / 365250.0;

        // R0
        let mut r0 = 0.0;
        r0 += 100013989.0 * (0.0 + 0.0 * tau).cos();
        r0 += 1670700.0 * (3.0984635 + 6283.07585 * tau).cos();
        r0 += 13956.0 * (3.05525 + 12566.1517 * tau).cos();
        r0 += 3084.0 * (5.1985 + 77713.7715 * tau).cos();
        r0 += 1628.0 * (1.1739 + 5753.3849 * tau).cos();
        r0 += 1576.0 * (2.8469 + 7860.4194 * tau).cos();
        r0 += 925.0 * (5.453 + 11506.77 * tau).cos();
        r0 += 542.0 * (4.564 + 3930.21 * tau).cos();
        r0 += 472.0 * (3.661 + 5884.927 * tau).cos();
        r0 += 346.0 * (0.964 + 5507.553 * tau).cos();
        r0 += 329.0 * (5.9 + 5223.694 * tau).cos();
        r0 += 307.0 * (0.299 + 5573.143 * tau).cos();
        r0 += 243.0 * (4.273 + 11790.629 * tau).cos();
        r0 += 212.0 * (5.847 + 1577.344 * tau).cos();
        r0 += 186.0 * (5.022 + 10977.079 * tau).cos();
        r0 += 175.0 * (3.012 + 18849.228 * tau).cos();
        r0 += 110.0 * (5.055 + 5486.778 * tau).cos();
        r0 += 98.0 * (0.89 + 6069.78 * tau).cos();
        r0 += 86.0 * (5.69 + 15720.84 * tau).cos();
        r0 += 86.0 * (1.27 + 161000.69 * tau).cos();
        r0 += 65.0 * (0.27 + 17260.15 * tau).cos();
        r0 += 63.0 * (0.92 + 529.69 * tau).cos();
        r0 += 57.0 * (2.01 + 83996.85 * tau).cos();
        r0 += 56.0 * (5.24 + 71430.7 * tau).cos();
        r0 += 49.0 * (3.25 + 2544.31 * tau).cos();
        r0 += 47.0 * (2.58 + 775.52 * tau).cos();
        r0 += 45.0 * (5.54 + 9437.76 * tau).cos();
        r0 += 43.0 * (6.01 + 6275.96 * tau).cos();
        r0 += 39.0 * (5.36 + 4694.0 * tau).cos();
        r0 += 38.0 * (2.39 + 8827.39 * tau).cos();
        r0 += 37.0 * (0.83 + 19651.05 * tau).cos();
        r0 += 37.0 * (4.9 + 12139.55 * tau).cos();
        r0 += 36.0 * (1.67 + 12036.46 * tau).cos();
        r0 += 35.0 * (1.84 + 2942.46 * tau).cos();
        r0 += 33.0 * (0.24 + 7084.9 * tau).cos();
        r0 += 32.0 * (0.18 + 5088.63 * tau).cos();
        r0 += 32.0 * (1.78 + 398.15 * tau).cos();
        r0 += 28.0 * (1.21 + 6286.6 * tau).cos();
        r0 += 28.0 * (1.9 + 6279.55 * tau).cos();
        r0 += 26.0 * (4.59 + 10447.39 * tau).cos();

        // R1
        let mut r1 = 0.0;
        r1 += 103019.0 * (1.10749 + 6283.07585 * tau).cos();
        r1 += 1721.0 * (1.0644 + 12566.1517 * tau).cos();
        r1 += 702.0 * (3.142 + 0.0 * tau).cos();
        r1 += 32.0 * (1.02 + 18849.23 * tau).cos();
        r1 += 31.0 * (2.84 + 5507.55 * tau).cos();
        r1 += 25.0 * (1.32 + 5223.69 * tau).cos();
        r1 += 18.0 * (1.42 + 1577.34 * tau).cos();
        r1 += 10.0 * (5.91 + 10977.08 * tau).cos();
        r1 += 9.0 * (1.42 + 6275.96 * tau).cos();
        r1 += 9.0 * (0.27 + 5486.78 * tau).cos();

        // R2
        let mut r2 = 0.0;
        r2 += 4359.0 * (5.7846 + 6283.0758 * tau).cos();
        r2 += 124.0 * (5.579 + 12566.152 * tau).cos();
        r2 += 12.0 * (3.14 + 0.0 * tau).cos();
        r2 += 9.0 * (3.63 + 77713.77 * tau).cos();
        r2 += 6.0 * (1.87 + 5573.14 * tau).cos();
        r2 += 3.0 * (5.47 + 18849.23 * tau).cos();

        // R3
        let mut r3 = 0.0;
        r3 += 145.0 * (4.273 + 6283.076 * tau).cos();
        r3 += 7.0 * (3.92 + 12566.15 * tau).cos();

        // R4
        let mut r4 = 0.0;
        r4 += 4.0 * (2.56 + 6283.08 * tau).cos();

        let r = (r0 + r1 * tau + r2 * tau.powf(2.0) + r3 * tau.powf(3.0) + r4 * tau.powf(4.0)) / 100000000.0;

        // ✅ Simpan ke cache sebelum return
        self.cache_r = Some((jd, r));
        r
    }

    /// SunGeocentricLongitude.
    /// CATATAN: parameter `deltaT` di method Meeus ini tidak dipakai (tau/T langsung dari `jd`), sama seperti Dart.
    pub fn sun_geocentric_longitude(&mut self, jd: f64, _delta_t: f64, optional: &str) -> f64 {
        let l = self.earth_heliocentric_longitude(jd);
        let b = self.earth_heliocentric_latitude(jd);
        let mut theta = l + 180.0;
        theta = MF.modulo(theta, 360.0);
        let beta = -b;

        // To True (Geometric) Geocentric Longitude with FK5 System
        let t = (jd - 2451545.0) / 36525.0;
        let lambda_prime = theta - 1.397 * t - 0.00031 * t.powf(2.0);
        let delta_theta = (-0.09033
            + 0.03916 * (MF.rad(lambda_prime).cos() + MF.rad(lambda_prime).sin()) * MF.rad(beta).tan())
            / 3600.0;
        let theta_fk5 = theta + delta_theta;

        // To Apparent Geocentric Longitude
        let delta_psi = NT.nutation_in_longitude(jd);
        let aberration = (-20.489 / self.earth_radius_vector(jd)) / 3600.0;
        let mut lambda = theta_fk5 + delta_psi + aberration;
        lambda = MF.modulo(lambda, 360.0);

        match optional {
            "True" => theta_fk5,
            "Appa" => lambda,
            _ => lambda,
        }
    }

    /// SunGeocentricLatitude.
    pub fn sun_geocentric_latitude(&mut self, jd: f64, _delta_t: f64, optional: &str) -> f64 {
        let l = self.earth_heliocentric_longitude(jd);
        let b = self.earth_heliocentric_latitude(jd);
        let mut theta = l + 180.0;
        theta = MF.modulo(theta, 360.0);
        let beta = -b;

        // To True (Geometric) Geocentric Latitude with FK5 System
        let t = (jd - 2451545.0) / 36525.0;
        let lambda_prime = theta - 1.397 * t - 0.00031 * t.powf(2.0);
        let delta_beta = (0.03916 * (MF.rad(lambda_prime).cos() - MF.rad(lambda_prime).sin())) / 3600.0;
        let beta_fk5 = beta + delta_beta;

        match optional {
            "True" => beta_fk5,
            "Appa" => beta_fk5,
            _ => beta_fk5,
        }
    }

    /// SunGeocentricDistance: jarak geosentrik Matahari.
    /// optResult: "AU" (bawaan), "KM", atau "ER" (spasi diabaikan, huruf bebas).
    /// Default Dart: optResult "" (= AU; parameter bernama `{String optResult}`).
    pub fn sun_geocentric_distance(&mut self, jd: f64, opt_result: &str) -> f64 {
        let r = self.earth_radius_vector(jd);
        let clean_opt = clean_opt(opt_result);
        match clean_opt.as_str() {
            "AU" => r,
            "KM" => r * 149597870.7,
            "ER" => r * 149597870.7 / 6371.0,
            _ => r,
        }
    }

    pub fn sun_geocentric_right_ascension(&mut self, jd: f64, delta_t: f64) -> f64 {
        let lambda = self.sun_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.sun_geocentric_latitude(jd, delta_t, "Appa");
        let epsilon = NT.obliquity_of_ecliptic(jd);

        MF.modulo(
            MF.deg(
                (MF.rad(lambda).sin() * MF.rad(epsilon).cos() - MF.rad(beta).tan() * MF.rad(epsilon).sin())
                    .atan2(MF.rad(lambda).cos()),
            ),
            360.0,
        )
    }

    pub fn sun_geocentric_declination(&mut self, jd: f64, delta_t: f64) -> f64 {
        let lambda = self.sun_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.sun_geocentric_latitude(jd, delta_t, "Appa");
        let epsilon = NT.obliquity_of_ecliptic(jd);

        MF.deg(
            (MF.rad(beta).sin() * MF.rad(epsilon).cos()
                + MF.rad(beta).cos() * MF.rad(epsilon).sin() * MF.rad(lambda).sin())
            .asin(),
        )
    }

    pub fn greenwich_mean_siderial_time(&self, jd: f64) -> f64 {
        let t = JD.jc(jd);

        MF.modulo(
            280.46061837 + 360.98564736629 * (jd - 2451545.0) + 0.000387933 * t.powf(2.0) - (t.powf(3.0) / 38710000.0),
            360.0,
        )
    }

    pub fn greenwich_apparent_siderial_time(&self, jd: f64, _delta_t: f64) -> f64 {
        let gmst = self.greenwich_mean_siderial_time(jd);
        let d_psi = NT.nutation_in_longitude(jd);
        let eps = NT.obliquity_of_ecliptic(jd);

        MF.modulo(gmst + d_psi * MF.rad(eps).cos(), 360.0)
    }

    pub fn local_apparent_siderial_time(&self, jd: f64, delta_t: f64, g_lon: f64) -> f64 {
        let gast = self.greenwich_apparent_siderial_time(jd, delta_t);

        MF.modulo(gast + g_lon, 360.0)
    }

    pub fn sun_geocentric_greenwich_hour_angle(&mut self, jd: f64, delta_t: f64) -> f64 {
        let gast = self.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.sun_geocentric_right_ascension(jd, delta_t);

        MF.modulo(gast - alpha, 360.0)
    }

    pub fn sun_geocentric_local_hour_angle(&mut self, jd: f64, delta_t: f64, g_lon: f64) -> f64 {
        let gast = self.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.sun_geocentric_right_ascension(jd, delta_t);

        MF.modulo(gast + g_lon - alpha, 360.0)
    }

    pub fn sun_geocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
        let lha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);
        let dec = self.sun_geocentric_declination(jd, delta_t);

        MF.modulo(
            MF.deg(
                MF.rad(lha)
                    .sin()
                    .atan2(MF.rad(lha).cos() * MF.rad(g_lat).sin() - MF.rad(dec).tan() * MF.rad(g_lat).cos()),
            ) + 180.0,
            360.0,
        )
    }

    pub fn sun_geocentric_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
        let lha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);
        let dec = self.sun_geocentric_declination(jd, delta_t);

        MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(dec).sin() + MF.rad(g_lat).cos() * MF.rad(dec).cos() * MF.rad(lha).cos())
                .asin(),
        )
    }

    pub fn sun_geocentric_semidiameter(&mut self, jd: f64, _delta_t: f64) -> f64 {
        let r = self.earth_radius_vector(jd);
        let s0 = 15.0 + 59.63 / 60.0; // 15'59.63" dalam menit
        let s = (s0 / r) / 60.0; // hasil dalam derajat
        s
    }

    pub fn sun_equatorial_horizontal_parallax(&mut self, jd: f64, _delta_t: f64) -> f64 {
        let er = self.earth_radius_vector(jd);
        let phi = 8.794 / (er * 3600.0); // hasil dalam derajat
        phi
    }

    pub fn term_u(&self, g_lat: f64) -> f64 {
        (0.99664719 * MF.rad(g_lat).tan()).atan()
    }

    pub fn term_x(&self, g_lat: f64, elev: f64) -> f64 {
        let u = self.term_u(g_lat);

        u.cos() + (elev / 6378140.0) * MF.rad(g_lat).cos()
    }

    pub fn term_y(&self, g_lat: f64, elev: f64) -> f64 {
        let u = self.term_u(g_lat);

        0.99664719 * u.sin() + (elev / 6378140.0) * MF.rad(g_lat).sin()
    }

    pub fn term_n(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lambda = self.sun_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.sun_geocentric_latitude(jd, delta_t, "Appa");
        let theta = self.local_apparent_siderial_time(jd, delta_t, g_lon);
        let x = self.term_x(g_lat, elev);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);

        MF.rad(lambda).cos() * MF.rad(beta).cos() - x * MF.rad(phi).sin() * MF.rad(theta).cos()
    }

    pub fn parallax_in_the_sun_right_ascension(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let x = self.term_x(g_lat, elev);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        let ha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);
        let dec = self.sun_geocentric_declination(jd, delta_t);

        MF.deg(
            (-x * MF.rad(phi).sin() * MF.rad(ha).sin())
                .atan2(MF.rad(dec).cos() - x * MF.rad(phi).sin() * MF.rad(ha).cos()),
        )
    }

    pub fn parallax_in_the_sun_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let h = self.sun_geocentric_altitude(jd, delta_t, g_lon, g_lat);
        let y = self.term_y(g_lat, elev);
        let x = self.term_x(g_lat, elev);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        // CATATAN: Meeus (dan versi Bulan) memakai asin; Dart memakai sin di sini — dipertahankan.

        MF.deg(((y * y + x * x).sqrt() * MF.rad(phi).sin() * MF.rad(h).cos()).sin())
    }

    pub fn atmospheric_refraction_from_airless_altitude(
        &self,
        airless_altitude: f64,
        pressure: f64,
        temperature: f64,
    ) -> f64 {
        let h = airless_altitude;
        let p = pressure;
        let t = temperature;
        (1.02 / MF.rad(h + 10.3 / (h + 5.11)).tan() * p / 1010.0 * 283.0 / (273.0 + t) + 0.0019279204034639303) / 60.0
    }

    pub fn sun_topocentric_longitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lambda = self.sun_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.sun_geocentric_latitude(jd, delta_t, "Appa");
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        let theta = self.local_apparent_siderial_time(jd, delta_t, g_lon);
        let eps = NT.obliquity_of_ecliptic(jd);
        let x = self.term_x(g_lat, elev);
        let y = self.term_y(g_lat, elev);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg(
                (MF.rad(lambda).sin() * MF.rad(beta).cos()
                    - MF.rad(phi).sin() * (y * MF.rad(eps).sin() + x * MF.rad(eps).cos() * MF.rad(theta).sin()))
                .atan2(n),
            ),
            360.0,
        )
    }

    pub fn sun_topocentric_latitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd_p = self.sun_topocentric_longitude(jd, delta_t, g_lon, g_lat, elev);
        let beta = self.sun_geocentric_latitude(jd, delta_t, "Appa");
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        let theta = self.local_apparent_siderial_time(jd, delta_t, g_lon);
        let eps = NT.obliquity_of_ecliptic(jd);
        let x = self.term_x(g_lat, elev);
        let y = self.term_y(g_lat, elev);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.deg(
            (MF.rad(lmbd_p).cos()
                * (MF.rad(beta).sin()
                    - MF.rad(phi).sin() * (y * MF.rad(eps).cos() - x * MF.rad(eps).sin() * MF.rad(theta).sin()))
                / n)
                .atan(),
        )
    }

    pub fn sun_topocentric_right_ascension(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let alpha = self.sun_geocentric_right_ascension(jd, delta_t);
        let d_alpha = self.parallax_in_the_sun_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        alpha + d_alpha
    }

    pub fn sun_topocentric_declination(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let dec = self.sun_geocentric_declination(jd, delta_t);
        let y = self.term_y(g_lat, elev);
        let x = self.term_x(g_lat, elev);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        let d_alph = self.parallax_in_the_sun_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        let ha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);

        MF.deg(
            ((MF.rad(dec).sin() - y * MF.rad(phi).sin()) * MF.rad(d_alph).cos())
                .atan2(MF.rad(dec).cos() - x * MF.rad(phi).sin() * MF.rad(ha).cos()),
        )
    }

    pub fn sun_topocentric_greenwich_hour_angle(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let gast = self.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.sun_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(gast - alpha, 360.0)
    }

    pub fn sun_topocentric_local_hour_angel(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let lha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);
        let d_alph = self.parallax_in_the_sun_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        lha - d_alph
    }

    pub fn sun_topocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lha_p = self.sun_topocentric_local_hour_angel(jd, delta_t, g_lon, g_lat, elev);
        let dlt_p = self.sun_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg(
                MF.rad(lha_p)
                    .sin()
                    .atan2(MF.rad(lha_p).cos() * MF.rad(g_lat).sin() - MF.rad(dlt_p).tan() * MF.rad(g_lat).cos()),
            ) + 180.0,
            360.0,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sun_topocentric_altitude(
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
        let dec = self.sun_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let lha = self.sun_topocentric_local_hour_angel(jd, delta_t, g_lon, g_lat, elev);
        let dip = 1.75 / 60.0 * elev.sqrt();
        let sdm = self.sun_topocentric_semidiameter(jd, delta_t, g_lon, g_lat, elev);

        //Airless Altitude
        let htc = MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(dec).sin() + MF.rad(g_lat).cos() * MF.rad(dec).cos() * MF.rad(lha).cos())
                .asin(),
        ); //center

        let htu = htc + sdm; //upper
        let htl = htc - sdm; //Lower

        //Refraksi Upper,Center dan Lower
        let rhtu = self.atmospheric_refraction_from_airless_altitude(htu, pres, temp);
        let rhtc = self.atmospheric_refraction_from_airless_altitude(htc, pres, temp);
        let rhtl = self.atmospheric_refraction_from_airless_altitude(htl, pres, temp);

        //Apparent Altitude
        let htau = htu + rhtu;
        let htac = htc + rhtc;
        let htal = htl + rhtl;

        //observered Altitude

        let htou = htau + dip;
        let htoc = htac + dip;
        let htol = htal + dip;

        match opt {
            "htu" => htu,
            "htc" => htc,
            "htl" => htl,
            "htau" => htau,
            "htac" => htac,
            "htal" => htal,
            "htou" => htou,
            "htoc" => htoc,
            "htol" => htol,
            _ => htc,
        }
    }

    pub fn sun_topocentric_semidiameter(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd_p = self.sun_topocentric_longitude(jd, delta_t, g_lon, g_lat, elev);
        let beta_p = self.sun_topocentric_latitude(jd, delta_t, g_lon, g_lat, elev);
        let s = self.sun_geocentric_semidiameter(jd, delta_t);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.deg((MF.rad(lmbd_p).cos() * MF.rad(beta_p).cos() * MF.rad(s).sin() / n).asin())
    }

    pub fn equation_of_time(&mut self, jd: f64, delta_t: f64) -> f64 {
        let jde = jd + delta_t / 86400.0;
        let t = JD.jc(jde);
        let tau = JD.jm(t);

        let alpha = self.sun_geocentric_right_ascension(jd, delta_t);
        let d_psi = NT.nutation_in_longitude(jd);
        let epsln = NT.obliquity_of_ecliptic(jd);

        let lo = MF.modulo(
            280.4664567 + 360007.6982779 * tau + 0.03032028 * tau.powf(2.0) + tau.powf(3.0) / 49931.0
                - tau.powf(4.0) / 15300.0
                - tau.powf(5.0) / 2000000.0,
            360.0,
        );

        let mut e = lo - 0.0057183 - alpha + d_psi * MF.rad(epsln).cos();

        if (e.abs() * 4.0) < 20.0 {
            e /= 15.0;
        } else if (e.abs() * 4.0 >= 20.0) && (e > 0.0) {
            e = e / 15.0 - 24.0;
        } else if (e.abs() * 4.0 >= 20.0) && (e < 0.0) {
            e = e / 15.0 + 24.0;
        } else {
            e /= 15.0;
        }

        e
    }

    pub fn jd_ghurub_syams(&mut self, jd_nm: f64, g_lat: f64, g_lon: f64, g_alt: f64, tm_zn: f64) -> f64 {
        let mut jd_gs = 0.0;
        let mut jd_egs: f64;
        let mut dlt_s: f64;
        let mut sd_s: f64;
        let mut eot: f64;
        let mut rf_s: f64;
        let mut dip: f64;
        let mut alt_ts: f64;
        let mut cosha_s: f64;
        let mut ha_s: f64;
        let mut kwd: f64;
        let mut j_sun_set = 17.0;

        // ✅ FIX: Konversi jdNM ke local calendar day
        let cjdn: f64 = (jd_nm + 0.5 + tm_zn / 24.0).floor();

        for _itr in 1..=2 {
            // jdGS tetap dalam UT: LCT - tmZn
            jd_gs = cjdn - 0.5 + (j_sun_set - tm_zn) / 24.0;
            jd_egs = jd_gs + DT.delta_t(jd_gs) / 86400.0;

            dlt_s = self.sun_geocentric_declination(jd_egs, 0.0);
            sd_s = self.sun_geocentric_semidiameter(jd_egs, 0.0);
            eot = self.equation_of_time(jd_egs, 0.0);

            rf_s = 34.16 / 60.0;
            dip = 2.1 * g_alt.sqrt() / 60.0;
            alt_ts = -(sd_s + rf_s + dip - 0.0024);

            cosha_s = (MF.rad(alt_ts).sin() - MF.rad(g_lat).sin() * MF.rad(dlt_s).sin())
                / (MF.rad(g_lat).cos() * MF.rad(dlt_s).cos());

            if cosha_s.abs() < 1.0 {
                ha_s = MF.deg(cosha_s.acos());
                kwd = g_lon / 15.0 - tm_zn;
                j_sun_set = ha_s / 15.0 + 12.0 - eot - kwd;
                jd_gs = cjdn - 0.5 + (j_sun_set - tm_zn) / 24.0;
            } else {
                jd_gs = 0.0;
            }
        }

        jd_gs
    }

    pub fn jd_ghurub_syams2(&mut self, jd_nm: f64, g_lat: f64, g_lon: f64, g_alt: f64, tm_zn: f64) -> f64 {
        let mut jd_gs = 0.0;
        let mut jd_egs: f64;
        let mut dlt_s: f64;
        let mut sd_s: f64;
        let mut eot: f64;
        let mut rf_s: f64;
        let mut dip: f64;
        let mut alt_ts: f64;
        let mut cosha_s: f64;
        let mut ha_s: f64;
        let mut kwd: f64;
        let mut j_sun_set = 17.0;

        // ✅ FIX: Konversi jdNM ke local calendar day
        // CATATAN: berbeda dari jdGhurubSyams, tanggal kalender diambil dari jdNM (UT) tanpa tmZn.
        let cjdn: f64 = (jd_nm + 0.5 + 0.0 / 24.0).floor();

        for _itr in 1..=2 {
            // jdGS tetap dalam UT: LCT - tmZn
            jd_gs = cjdn - 0.5 + (j_sun_set - tm_zn) / 24.0;
            jd_egs = jd_gs + DT.delta_t(jd_gs) / 86400.0;

            dlt_s = self.sun_geocentric_declination(jd_egs, 0.0);
            sd_s = self.sun_geocentric_semidiameter(jd_egs, 0.0);
            eot = self.equation_of_time(jd_egs, 0.0);

            rf_s = 34.16 / 60.0;
            dip = 2.1 * g_alt.sqrt() / 60.0;
            alt_ts = -(sd_s + rf_s + dip - 0.0024);

            cosha_s = (MF.rad(alt_ts).sin() - MF.rad(g_lat).sin() * MF.rad(dlt_s).sin())
                / (MF.rad(g_lat).cos() * MF.rad(dlt_s).cos());

            if cosha_s.abs() < 1.0 {
                ha_s = MF.deg(cosha_s.acos());
                kwd = g_lon / 15.0 - tm_zn;
                j_sun_set = ha_s / 15.0 + 12.0 - eot - kwd;
                jd_gs = cjdn - 0.5 + (j_sun_set - tm_zn) / 24.0;
            } else {
                jd_gs = 0.0;
            }
        }

        jd_gs
    }
}
