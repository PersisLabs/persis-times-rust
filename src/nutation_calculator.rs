//! Port `NutationCalculator` (persis_times/lib/src/core/astronomy/nutation_meeus.dart).

#![allow(clippy::neg_multiply)] // suku deret ditulis seperti tabel Meeus/Dart (mis. `-1.0 * m_prime`).

use crate::MathFunction;

const MF: MathFunction = MathFunction;

/// Nutasi & obliquitas ekliptika (Meeus, Astronomical Algorithms bab 22). Tanpa state, langsung bisa dipakai:
/// `NutationCalculator.nutation_in_longitude(jd)`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NutationCalculator;

impl NutationCalculator {
    /// NutationInLongitude (Δψ).
    pub fn nutation_in_longitude(&self, jd: f64) -> f64 {
        let t = (jd - 2451545.0) / 36525.0;

        // Fundamental arguments (dalam derajat)
        let mut d = 297.85036 + 445267.11148 * t - 0.0019142 * t.powf(2.0) + t.powf(3.0) / 189474.0;
        let mut m = 357.52772 + 35999.05034 * t - 0.0001603 * t.powf(2.0) - t.powf(3.0) / 300000.0;
        let mut m_prime = 134.96298 + 477198.867398 * t + 0.0086972 * t.powf(2.0) + t * 3.0 / 56250.0; // CATATAN: Meeus memakai T³/56250; Dart menulis `t * 3 / 56250` (dipertahankan demi paritas).
        let mut f = 93.27191 + 483202.017538 * t - 0.0036825 * t.powf(2.0) + t.powf(3.0) / 327270.0;
        let mut omg = 125.04452 - 1934.136261 * t + 0.0020708 * t.powf(2.0) + t.powf(3.0) / 450000.0;

        // Konversi ke radian setelah di-mod 360
        d = MF.rad(MF.modulo(d, 360.0));
        m = MF.rad(MF.modulo(m, 360.0));
        m_prime = MF.rad(MF.modulo(m_prime, 360.0));
        f = MF.rad(MF.modulo(f, 360.0));
        omg = MF.rad(MF.modulo(omg, 360.0));

        // Perhitungan Delta Psi (dalam satuan 0.0001 arcsecond)
        let mut dlt_psi = 0.0;
        dlt_psi += (-171996.0 + -174.2 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (-13187.0 + -1.6 * t) * (-2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-2274.0 + -0.2 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (2062.0 + 0.2 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 2.0 * omg).sin();
        dlt_psi += (1426.0 + -3.4 * t) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (712.0 + 0.1 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (-517.0 + 1.2 * t) * (-2.0 * d + 1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-386.0 + -0.4 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (-301.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (217.0 + -0.5 * t) * (-2.0 * d + -1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-158.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (129.0 + 0.1 * t) * (-2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (123.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (63.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (63.0 + 0.1 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (-59.0 + 0.0 * t) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-58.0 + -0.1 * t) * (0.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (-51.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (48.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (46.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -2.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (-38.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-31.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (29.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (29.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (26.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 0.0 * omg).sin();
        dlt_psi += (-22.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 0.0 * omg).sin();
        dlt_psi += (21.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (17.0 + -0.1 * t) * (0.0 * d + 2.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (16.0 + 0.0 * t) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (-16.0 + 0.1 * t) * (-2.0 * d + 2.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-15.0 + 0.0 * t) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (-13.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (-12.0 + 0.0 * t) * (0.0 * d + -1.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (11.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 2.0 * m_prime + -2.0 * f + 0.0 * omg).sin();
        dlt_psi += (-10.0 + 0.0 * t) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (-8.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (7.0 + 0.0 * t) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-7.0 + 0.0 * t) * (-2.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (-7.0 + 0.0 * t) * (0.0 * d + -1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-7.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (6.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (6.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 2.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (6.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (-6.0 + 0.0 * t) * (2.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (-6.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (5.0 + 0.0 * t) * (0.0 * d + -1.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (-5.0 + 0.0 * t) * (-2.0 * d + -1.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (-5.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (-5.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (4.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f + 1.0 * omg).sin();
        dlt_psi += (4.0 + 0.0 * t) * (-2.0 * d + 1.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).sin();
        dlt_psi += (4.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + -2.0 * f + 0.0 * omg).sin();
        dlt_psi += (-4.0 + 0.0 * t) * (-1.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (-4.0 + 0.0 * t) * (-2.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (-4.0 + 0.0 * t) * (1.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (3.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 0.0 * omg).sin();
        dlt_psi += (-3.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -2.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-3.0 + 0.0 * t) * (-1.0 * d + -1.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (-3.0 + 0.0 * t) * (0.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).sin();
        dlt_psi += (-3.0 + 0.0 * t) * (0.0 * d + -1.0 * m + 1.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-3.0 + 0.0 * t) * (2.0 * d + -1.0 * m + -1.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-3.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 3.0 * m_prime + 2.0 * f + 2.0 * omg).sin();
        dlt_psi += (-3.0 + 0.0 * t) * (2.0 * d + -1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).sin();

        // Konversi dari 0.0001 arcsecond ke derajat
        dlt_psi /= 36000000.0;

        dlt_psi
    }

    /// NutationInObliquity (Δε).
    pub fn nutation_in_obliquity(&self, jd: f64) -> f64 {
        let t = (jd - 2451545.0) / 36525.0;

        // Fundamental arguments (dalam derajat)
        let mut d = 297.85036 + 445267.11148 * t - 0.0019142 * t.powf(2.0) + t.powf(3.0) / 189474.0;
        let mut m = 357.52772 + 35999.05034 * t - 0.0001603 * t.powf(2.0) - t.powf(3.0) / 300000.0;
        let mut m_prime = 134.96298 + 477198.867398 * t + 0.0086972 * t.powf(2.0) + t * 3.0 / 56250.0; // CATATAN: Meeus memakai T³/56250; Dart menulis `t * 3 / 56250` (dipertahankan demi paritas).
        let mut f = 93.27191 + 483202.017538 * t - 0.0036825 * t.powf(2.0) + t.powf(3.0) / 327270.0;
        let mut omg = 125.04452 - 1934.136261 * t + 0.0020708 * t.powf(2.0) + t.powf(3.0) / 450000.0;

        // Konversi ke radian setelah di-mod 360
        d = MF.rad(MF.modulo(d, 360.0));
        m = MF.rad(MF.modulo(m, 360.0));
        m_prime = MF.rad(MF.modulo(m_prime, 360.0));
        f = MF.rad(MF.modulo(f, 360.0));
        omg = MF.rad(MF.modulo(omg, 360.0));

        // Perhitungan Delta Epsilon (dalam satuan 0.0001 arcsecond)
        let mut dlt_eps = 0.0;
        dlt_eps += (92025.0 + 8.9 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (5736.0 + -3.1 * t) * (-2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (977.0 + -0.5 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (-895.0 + 0.5 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 2.0 * omg).cos();
        dlt_eps += (54.0 + -0.1 * t) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (-7.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (224.0 + -0.6 * t) * (-2.0 * d + 1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (200.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (129.0 + -0.1 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (-95.0 + 0.3 * t) * (-2.0 * d + -1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (-70.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (-53.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (-33.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (26.0 + 0.0 * t) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (32.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (27.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (-24.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -2.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (16.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (13.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (-12.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 0.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 0.0 * omg).cos();
        dlt_eps += (-10.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 2.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (-8.0 + 0.0 * t) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (7.0 + 0.0 * t) * (-2.0 * d + 2.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (9.0 + 0.0 * t) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (7.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (6.0 + 0.0 * t) * (0.0 * d + -1.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 2.0 * m_prime + -2.0 * f + 0.0 * omg).cos();
        dlt_eps += (5.0 + 0.0 * t) * (2.0 * d + 0.0 * m + -1.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (3.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (-3.0 + 0.0 * t) * (0.0 * d + 1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-2.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (3.0 + 0.0 * t) * (0.0 * d + -1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (3.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (-3.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 2.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (-3.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (3.0 + 0.0 * t) * (2.0 * d + 0.0 * m + -2.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (3.0 + 0.0 * t) * (2.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + -1.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (3.0 + 0.0 * t) * (-2.0 * d + -1.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (3.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (3.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 2.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-2.0 * d + 0.0 * m + 2.0 * m_prime + 0.0 * f + 1.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-2.0 * d + 1.0 * m + 0.0 * m_prime + 2.0 * f + 1.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + -2.0 * f + 0.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-1.0 * d + 0.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-2.0 * d + 1.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (1.0 * d + 0.0 * m + 0.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 1.0 * m_prime + 2.0 * f + 0.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 0.0 * m + -2.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (-1.0 * d + -1.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 1.0 * m + 1.0 * m_prime + 0.0 * f + 0.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + -1.0 * m + 1.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (2.0 * d + -1.0 * m + -1.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (0.0 * d + 0.0 * m + 3.0 * m_prime + 2.0 * f + 2.0 * omg).cos();
        dlt_eps += (0.0 + 0.0 * t) * (2.0 * d + -1.0 * m + 0.0 * m_prime + 2.0 * f + 2.0 * omg).cos();

        // Konversi dari 0.0001 arcsecond ke derajat
        dlt_eps /= 36000000.0;

        dlt_eps
    }

    /// MeanObliquityOfEcliptic (ε₀).
    pub fn mean_obliquity_of_ecliptic(&self, jd: f64) -> f64 {
        let t = (jd - 2451545.0) / 36525.0;
        let u = t / 100.0;

        (23.0 + 26.0 / 60.0 + 21.448 / 3600.0)
            + (-4680.93 * u - 1.55 * u.powf(2.0) + 1999.25 * u.powf(3.0)
                - 51.38 * u.powf(4.0)
                - 249.67 * u.powf(5.0)
                - 39.05 * u.powf(6.0)
                + 7.12 * u.powf(7.0)
                + 27.87 * u.powf(8.0)
                + 5.79 * u.powf(9.0)
                + 2.45 * u.powf(10.0))
                / 3600.0
    }

    /// ObliquityOfEcliptic (ε) - True Obliquity.
    pub fn obliquity_of_ecliptic(&self, jd: f64) -> f64 {
        let eps0 = self.mean_obliquity_of_ecliptic(jd);
        let dlt_eps = self.nutation_in_obliquity(jd);

        eps0 + dlt_eps
    }
}
