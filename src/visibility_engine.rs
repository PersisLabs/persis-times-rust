use crate::dart::{atoi, dart_clamp_int, dart_mod, js_min};
use crate::extras_internal::extras_dclamp;
use crate::{
    DynamicalTime, IjtimakGeo, JulianDay, LatBatchArgs, LatRowResult, MathFunction, MoonCalculator, MoonFunction,
    MoonLike, SaaoResult, SunCalculator, SunFunction, SunLike, SunsetTime, SunsetValues, TitikPeta, VisibilityAstro,
    VisibilityComputeParams, VisibilityInfo, VisibilityResult,
};

const MF: MathFunction = MathFunction;
const JDC: JulianDay = JulianDay;
const DT: DynamicalTime = DynamicalTime;

const VISIBILITY_ENGINE_IR_TURKI: &str = "IR Turki/KHGT";
const VISIBILITY_ENGINE_SEDANG: &str = "Akurasi Sedang";

/// Port `extras/visibility-engine.ts` (mesin peta visibilitas hilal aplikasi PERSIS TIMES): ghurub, rumus kriteria
/// (Odeh, Yallop, Maunder, Bruin, SAAO, IR MABIMS, IR Turki/KHGT), bisection batas zona per baris lintang, fajar
/// Selandia Baru, spline & poligon, dan entry point [`VisibilityEngine::compute_visibility`].
///
/// Utilitas tanpa state: semua fungsi asosiatif. Objek Matahari/Bulan ([`SunLike`]/[`MoonLike`]) bercache dan
/// diteruskan sebagai `&mut dyn`; [`VisibilityEngine::compute_visibility`] / [`VisibilityEngine::process_lat_batch`]
/// membuat objeknya sendiri.
///
/// ```
/// use persis_times::VisibilityEngine;
/// let q = VisibilityEngine::q_odeh(10.0, 0.5);
/// assert!(q > 5.65); // zona A
/// let mut astro = VisibilityEngine::astro_untuk_akurasi("Akurasi Sedang");
/// let s = VisibilityEngine::calc_sunset(17, 2, 2026, -6.9, 107.6, &mut *astro.sn).unwrap();
/// assert!((s.jd_sunset - 2461088.97).abs() < 0.05);
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct VisibilityEngine;

impl VisibilityEngine {
    /// Ambang q Odeh: zona A (≥ 5,65), B (≥ 2,00), C (≥ −0,96) (Java: `K_ODEH_THRESHOLDS`).
    pub const ODEH_THRESHOLDS: [f64; 3] = [5.65, 2.0, -0.96];
    /// Ambang q Yallop 4 zona: A > 0,216, B > −0,014, C > −0,160, D > −0,232 (zona E/F tidak dirender; Java:
    /// `K_YALLOP_THRESHOLDS`).
    pub const YALLOP_THRESHOLDS: [f64; 4] = [0.216, -0.014, -0.16, -0.232];
    /// Garis ketinggian hilal (mar'i) yang digambar: 0–5° (Java: `K_ALTITUDE_LINES`).
    pub const ALTITUDE_LINES: [f64; 6] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];

    /// Pilih pasangan objek Matahari/Bulan sesuai akurasi (sama dengan aplikasi): `"Akurasi Sedang"` →
    /// [`SunCalculator`]/[`MoonCalculator`] (Meeus); lainnya → [`SunFunction`]/[`MoonFunction`]
    /// (VSOP87/ELPMPP02). Objek baru setiap pemanggilan.
    pub fn astro_untuk_akurasi(akurasi: &str) -> VisibilityAstro {
        if akurasi == VISIBILITY_ENGINE_SEDANG {
            return VisibilityAstro { sn: Box::new(SunCalculator::default()), mo: Box::new(MoonCalculator::default()) };
        }
        VisibilityAstro { sn: Box::new(SunFunction::default()), mo: Box::new(MoonFunction::default()) }
    }

    // ───────────────────────────────────────────────────────────────────
    // SUNSET — 2 iterasi Meeus
    // ───────────────────────────────────────────────────────────────────

    /// Ghurub (UT) di (lat, lon) pada tanggal Masehi; `None` bila Matahari tidak terbenam.
    pub fn calc_sunset(
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        lat: f64,
        lon: f64,
        sn: &mut dyn SunLike,
    ) -> Option<SunsetTime> {
        let mut j_ss = 0.0;
        let mut dlt_t = 0.0;
        let mut cos_ha_s = 0.0;
        for _ in 0..2 {
            let jd = JDC.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), j_ss, 0.0);
            dlt_t = DT.delta_t(jd);
            let dec_s = sn.sun_geocentric_declination(jd, dlt_t);
            let sd_s = sn.sun_geocentric_semidiameter(jd, dlt_t);
            let eot = sn.equation_of_time(jd, dlt_t);
            let alt_s = -(sd_s + 34.16 / 60.0 - 0.0024);
            cos_ha_s = (MF.rad(alt_s).sin() - MF.rad(lat).sin() * MF.rad(dec_s).sin())
                / (MF.rad(lat).cos() * MF.rad(dec_s).cos());
            if cos_ha_s.abs() < 1.0 {
                j_ss = MF.deg(cos_ha_s.acos()) / 15.0 + 12.0 - eot - lon / 15.0;
            }
        }
        if cos_ha_s.abs() >= 1.0 {
            return None;
        }
        Some(SunsetTime { jd_sunset: JDC.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), j_ss, 0.0), dlt_t })
    }

    /// Nilai saat ghurub; `None` bila tidak ada ghurub atau ghurub sebelum ijtimak geosentris.
    #[allow(clippy::too_many_arguments)]
    pub fn sunset_values(
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        lat: f64,
        lon: f64,
        jd_ijt_geo: f64,
        sn: &mut dyn SunLike,
        mo: &mut dyn MoonLike,
    ) -> Option<SunsetValues> {
        let s = Self::calc_sunset(tgl_m, bln_m, thn_m, lat, lon, sn)?;
        if s.jd_sunset < jd_ijt_geo {
            return None;
        }

        let jd = s.jd_sunset;
        let d_t = s.dlt_t;

        let moon_alt_topo = mo.moon_topocentric_altitude(jd, d_t, lon, lat, 0.0, 1010.0, 10.0, "htc");
        let moon_alt_mari = mo.moon_topocentric_altitude(jd, d_t, lon, lat, 0.0, 1010.0, 10.0, "htoc");
        let sun_alt_topo = sn.sun_topocentric_altitude(jd, d_t, lon, lat, 0.0, 1010.0, 10.0, "htc");

        let moon_alt_geo = mo.moon_geocentric_altitude(jd, d_t, lon, lat);
        let sun_alt_geo = sn.sun_geocentric_altitude(jd, d_t, lon, lat);

        let arcv = moon_alt_topo + sun_alt_topo.abs();
        let arcv_geo = moon_alt_geo - sun_alt_geo;

        let moon_az = mo.moon_topocentric_azimuth(jd, d_t, lon, lat, 0.0);
        let sun_az = sn.sun_topocentric_azimuth(jd, d_t, lon, lat, 0.0);
        let daz = (moon_az - sun_az).abs();

        let elo_geo = mo.moon_sun_geocentric_elongation(jd, d_t);

        let e_t = mo.moon_sun_topocentric_elongation(jd, d_t, lon, lat, 0.0);
        let sd = mo.moon_topocentric_semidiameter(jd, d_t, lon, lat, 0.0);
        let w = sd * (1.0 - MF.rad(e_t).cos()) * 60.0;
        let w_yallop = sd * (1.0 - MF.rad(elo_geo).cos()) * 60.0;

        Some(SunsetValues {
            moon_alt_topo,
            moon_alt_mari,
            moon_alt_geo,
            sun_alt_topo,
            arcv,
            arcv_geo,
            daz,
            elo_geo,
            w,
            w_yallop,
        })
    }

    // ───────────────────────────────────────────────────────────────────
    // RUMUS KRITERIA (fungsi murni)
    // ───────────────────────────────────────────────────────────────────

    /// Odeh (2004): q = ARCV − (−0,1018 W³ + 0,7319 W² − 6,3226 W + 7,1651).
    pub fn q_odeh(arcv: f64, w: f64) -> f64 {
        arcv - (-0.1018 * w.powf(3.0) + 0.7319 * w.powf(2.0) - 6.3226 * w + 7.1651)
    }

    /// Yallop (1997): q = (ARCV − (11,8371 − 6,3226 W' + 0,7319 W'² − 0,1018 W'³)) / 10.
    pub fn q_yallop(arcv_geo: f64, w_yallop: f64) -> f64 {
        (arcv_geo - (11.8371 - 6.3226 * w_yallop + 0.7319 * w_yallop.powf(2.0) - 0.1018 * w_yallop.powf(3.0))) / 10.0
    }

    /// ARCV − (11 − DAZ/9 − DAZ²/100). Positif = memenuhi.
    pub fn maunder(arcv: f64, daz: f64) -> f64 {
        arcv - (11.0 - daz / 9.0 - (daz * daz) / 100.0)
    }

    /// ARCV − (12,4023 − 9,4878 W + 3,9512 W² − 0,5632 W³). Positif = memenuhi.
    pub fn bruin(arcv: f64, w: f64) -> f64 {
        arcv - (12.4023 - 9.4878 * w + 3.9512 * w.powf(2.0) - 0.5632 * w.powf(3.0))
    }

    /// SAAO: v1 = alat optik, v2 = mata telanjang. Positif = memenuhi.
    pub fn saao(moon_alt_topo: f64, daz: f64) -> SaaoResult {
        SaaoResult {
            v1: moon_alt_topo - (6.36 - 0.0928 * daz - 0.0048 * daz * daz),
            v2: moon_alt_topo - (8.257 - 0.0928 * daz - 0.0048 * daz * daz),
        }
    }

    /// IR MABIMS (AND): min(tinggi mar'i − 3°, elongasi geosentris − 6,4°). ≥ 0 = memenuhi.
    pub fn kriteria_mabims(moon_alt_mari: f64, elo_geo: f64) -> f64 {
        js_min(moon_alt_mari - 3.0, elo_geo - 6.4)
    }

    /// IR Turki/KHGT (AND): min(tinggi geosentris − 5°, elongasi geosentris − 8°). ≥ 0 = memenuhi.
    pub fn kriteria_turki(moon_alt_geo: f64, elo_geo: f64) -> f64 {
        js_min(moon_alt_geo - 5.0, elo_geo - 8.0)
    }

    // ───────────────────────────────────────────────────────────────────
    // BISECTION
    // ───────────────────────────────────────────────────────────────────

    /// Bisection generik sepanjang bujur [−180, 180]. `f_val` = −∞ berarti tidak valid (belum ijtimak / tidak ada
    /// ghurub) → dianggap TIDAK visibel. Hasil: 180 = seluruh baris visibel; `None` = tidak ada; selain itu = bujur
    /// batas (visibel di sisi barat). Default Dart: iters 12.
    pub fn bisect(mut f_val: impl FnMut(f64) -> f64, threshold: f64, iters: i32) -> Option<f64> {
        let mut vis = |lon: f64| -> bool {
            let v = f_val(lon);
            v != f64::NEG_INFINITY && v >= threshold
        };

        let west = vis(-180.0);
        let east = vis(180.0);

        if west && east {
            return Some(180.0);
        }
        if !west && !east {
            return None;
        }

        let (mut lon_vis, mut lon_inv) = if west { (-180.0, 180.0) } else { (180.0, -180.0) };
        for _ in 0..iters {
            let m = (lon_vis + lon_inv) / 2.0;
            if vis(m) {
                lon_vis = m;
            } else {
                lon_inv = m;
            }
        }
        let r = (lon_vis + lon_inv) / 2.0;
        #[allow(clippy::manual_range_contains)] // NaN lolos seperti Go/Dart
        if r < -180.0 || r > 180.0 {
            return None;
        }
        Some(r)
    }

    #[allow(clippy::too_many_arguments)]
    fn moon_alt_mari_at(
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        lat: f64,
        lon: f64,
        sn: &mut dyn SunLike,
        mo: &mut dyn MoonLike,
    ) -> Option<f64> {
        let s = Self::calc_sunset(tgl_m, bln_m, thn_m, lat, lon, sn)?;
        Some(mo.moon_topocentric_altitude(s.jd_sunset, s.dlt_t, lon, lat, 0.0, 1010.0, 10.0, "htoc"))
    }

    /// Bisection kurva merah 1: bujur tempat tinggi mar'i Bulan (`htoc`) = 0.
    pub fn bisect_moon_alt0(
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        lat: f64,
        sn: &mut dyn SunLike,
        mo: &mut dyn MoonLike,
    ) -> Option<f64> {
        let mut alt_at = |lon: f64| Self::moon_alt_mari_at(tgl_m, bln_m, thn_m, lat, lon, sn, mo);

        let a_w = alt_at(-180.0);
        let a_e = alt_at(180.0);
        let a_w = a_w?;
        if a_w < 0.0 {
            return Some(-180.0);
        }
        if a_e.is_some_and(|e| e >= 0.0) {
            return None;
        }
        let mut lon_a = -180.0;
        let mut lon_b = 180.0;
        let mut lon_m = 0.0;
        let mut alt = alt_at(0.0);
        for _ in 0..=10 {
            let a = alt?;
            if a >= 0.0 {
                lon_a = lon_m;
            } else {
                lon_b = lon_m;
            }
            lon_m = (lon_a + lon_b) / 2.0;
            alt = alt_at(lon_m);
        }
        visibility_engine_lon_or_none(lon_m)
    }

    /// Bisection kurva merah 2: bujur tempat ijtimak toposentris = ghurub.
    #[allow(clippy::too_many_arguments)]
    pub fn bisect_ijtimak_topo(
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        lat: f64,
        bln_h: i32,
        thn_h: i32,
        sn: &mut dyn SunLike,
        mo: &mut dyn MoonLike,
    ) -> Option<f64> {
        let neg_inf = f64::NEG_INFINITY;
        let mut f_at = |lon: f64| -> f64 {
            match Self::calc_sunset(tgl_m, bln_m, thn_m, lat, lon, sn) {
                None => neg_inf,
                Some(s) => s.jd_sunset - mo.topocentric_conjunction(bln_h, thn_h, s.dlt_t, lon, lat, 0.0, "Ijtima"),
            }
        };

        let f_w = f_at(-180.0);
        let f_e = f_at(180.0);
        if f_w == neg_inf {
            return None;
        }
        if f_w < 0.0 {
            return Some(-180.0);
        }
        if f_e != neg_inf && f_e >= 0.0 {
            return None;
        }
        let mut lon_a = -180.0;
        let mut lon_b = 180.0;
        let mut lon_m = 0.0;
        let mut f_m = f_at(0.0);
        for _ in 0..=10 {
            if f_m == neg_inf {
                return None;
            }
            if f_m >= 0.0 {
                lon_a = lon_m;
            } else {
                lon_b = lon_m;
            }
            lon_m = (lon_a + lon_b) / 2.0;
            f_m = f_at(lon_m);
        }
        visibility_engine_lon_or_none(lon_m)
    }

    /// Bisection garis ketinggian: bujur tempat tinggi mar'i Bulan (`htoc`) = `alt_deg`.
    #[allow(clippy::too_many_arguments)]
    pub fn bisect_alt_line(
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        lat: f64,
        alt_deg: f64,
        sn: &mut dyn SunLike,
        mo: &mut dyn MoonLike,
    ) -> Option<f64> {
        let mut alt_at = |lon: f64| Self::moon_alt_mari_at(tgl_m, bln_m, thn_m, lat, lon, sn, mo);

        let a_w = alt_at(-180.0);
        let a_e = alt_at(180.0);
        let a_w = a_w?;
        if a_w >= alt_deg && a_e.is_none_or(|e| e >= alt_deg) {
            return Some(-180.0);
        }
        if a_w < alt_deg && a_e.is_none_or(|e| e < alt_deg) {
            return None;
        }
        let (mut lon_a, mut lon_b) = if a_w >= alt_deg { (-180.0, 180.0) } else { (180.0, -180.0) };
        let mut lon_m = (lon_a + lon_b) / 2.0;
        let mut alt_m = alt_at(lon_m);
        for _ in 0..=12 {
            let a = alt_m?;
            if a >= alt_deg {
                lon_a = lon_m;
            } else {
                lon_b = lon_m;
            }
            lon_m = (lon_a + lon_b) / 2.0;
            alt_m = alt_at(lon_m);
        }
        visibility_engine_lon_or_none(lon_m)
    }

    /// Kode ghurub terhadap 00:00 UT: 0 = tidak ada ghurub, 1 = jam ghurub UT < 24, 2 = ≥ 24.
    pub fn ghurub00_ut_code(tgl_m: i32, bln_m: i32, thn_m: i32, lat: f64, lon: f64, sn: &mut dyn SunLike) -> i32 {
        let mut j_ss = 0.0;
        let mut cos_ha_s = 0.0;
        for _ in 0..2 {
            let jd = JDC.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), j_ss, 0.0);
            let dlt_t = DT.delta_t(jd);
            let dec_s = sn.sun_geocentric_declination(jd, dlt_t);
            let sd_s = sn.sun_geocentric_semidiameter(jd, dlt_t);
            let eot = sn.equation_of_time(jd, dlt_t);
            let alt_s = -(sd_s + 34.16 / 60.0 - 0.0024);
            cos_ha_s = (MF.rad(alt_s).sin() - MF.rad(lat).sin() * MF.rad(dec_s).sin())
                / (MF.rad(lat).cos() * MF.rad(dec_s).cos());
            if cos_ha_s.abs() < 1.0 {
                j_ss = MF.deg(cos_ha_s.acos()) / 15.0 + 12.0 - eot - lon / 15.0;
            }
        }
        if cos_ha_s.abs() >= 1.0 {
            return 0;
        }
        if j_ss < 24.0 { 1 } else { 2 }
    }

    /// Bisection garis ghurub = 00:00 UT (`Ghurub00UT`).
    pub fn bisect_sunset00_ut(tgl_m: i32, bln_m: i32, thn_m: i32, lat: f64, sn: &mut dyn SunLike) -> Option<f64> {
        let mut lon_a = 185.0;
        let mut lon_b = -185.0;
        let mut lon_m = (lon_a + lon_b) / 2.0;
        let mut code = Self::ghurub00_ut_code(tgl_m, bln_m, thn_m, lat, lon_m, sn);

        for _ in 0..=10 {
            match code {
                1 => {
                    lon_a = lon_m;
                    lon_m = (lon_a + lon_b) / 2.0;
                    code = Self::ghurub00_ut_code(tgl_m, bln_m, thn_m, lat, lon_m, sn);
                }
                2 => {
                    lon_b = lon_m;
                    lon_m = (lon_a + lon_b) / 2.0;
                    code = Self::ghurub00_ut_code(tgl_m, bln_m, thn_m, lat, lon_m, sn);
                }
                _ => return None,
            }
        }
        visibility_engine_lon_or_none(lon_m)
    }

    // ───────────────────────────────────────────────────────────────────
    // PER BARIS LINTANG
    // ───────────────────────────────────────────────────────────────────

    /// Hitung semua batas (zona, kurva merah, garis ketinggian, ghurub 00 UT) untuk daftar lintang.
    pub fn process_lat_batch(args: &LatBatchArgs) -> Vec<LatRowResult> {
        let tgl_m = args.tgl_m;
        let bln_m = args.bln_m;
        let thn_m = args.thn_m;
        let bln_h = args.bln_h;
        let thn_h = args.thn_h;
        let method = args.method.as_str();
        let jd_ijt_geo = args.jd_ijtimak_geo;
        let akurasi = args.akurasi.as_deref().unwrap_or(VISIBILITY_ENGINE_SEDANG);
        let mut astro = Self::astro_untuk_akurasi(akurasi);
        let sn: &mut dyn SunLike = &mut *astro.sn;
        let mo: &mut dyn MoonLike = &mut *astro.mo;
        let neg_inf = f64::NEG_INFINITY;

        let mut out = Vec::new();
        for &lat in &args.lat_list {
            // Kriteria: −∞ bila tidak ada ghurub / belum ijtimak
            let zona = |k: fn(&SunsetValues) -> f64, thr: f64, sn: &mut dyn SunLike, mo: &mut dyn MoonLike| {
                Self::bisect(
                    |lon| match Self::sunset_values(tgl_m, bln_m, thn_m, lat, lon, jd_ijt_geo, sn, mo) {
                        None => neg_inf,
                        Some(val) => k(&val),
                    },
                    thr,
                    12,
                )
            };

            // Kurva merah (semua metode)
            let lon_ma0 = Self::bisect_moon_alt0(tgl_m, bln_m, thn_m, lat, sn, mo);
            let lon_ijt_t = Self::bisect_ijtimak_topo(tgl_m, bln_m, thn_m, lat, bln_h, thn_h, sn, mo);
            let lon_merah = match (lon_ma0, lon_ijt_t) {
                (Some(a), Some(b)) => Some(if a < b { a } else { b }),
                (Some(a), None) => Some(a),
                _ => lon_ijt_t,
            };

            // Garis ketinggian (semua metode)
            let mut alt_lines = Vec::new();
            for deg in Self::ALTITUDE_LINES {
                alt_lines.push(Self::bisect_alt_line(tgl_m, bln_m, thn_m, lat, deg, sn, mo));
            }

            // Garis ghurub = 00:00 UT — hanya IR Turki/KHGT
            let lon_sunset00_ut = if method == VISIBILITY_ENGINE_IR_TURKI {
                Self::bisect_sunset00_ut(tgl_m, bln_m, thn_m, lat, sn)
            } else {
                None
            };

            let mut zones = Vec::new();
            match method {
                "Odeh" => {
                    for thr in Self::ODEH_THRESHOLDS {
                        zones.push(zona(|x| Self::q_odeh(x.arcv, x.w), thr, &mut *sn, &mut *mo));
                    }
                }
                "Yallop" => {
                    for thr in Self::YALLOP_THRESHOLDS {
                        zones.push(zona(|x| Self::q_yallop(x.arcv_geo, x.w_yallop), thr, &mut *sn, &mut *mo));
                    }
                }
                "Maunder" => zones.push(zona(|x| Self::maunder(x.arcv, x.daz), 0.0, &mut *sn, &mut *mo)),
                "SAAO" => {
                    // zona 0 = mata telanjang (DALT2), zona 1 = alat optik (DALT1)
                    zones.push(zona(|x| Self::saao(x.moon_alt_topo, x.daz).v2, 0.0, &mut *sn, &mut *mo));
                    zones.push(zona(|x| Self::saao(x.moon_alt_topo, x.daz).v1, 0.0, &mut *sn, &mut *mo));
                }
                "Bruin" => zones.push(zona(|x| Self::bruin(x.arcv, x.w), 0.0, &mut *sn, &mut *mo)),
                "IR MABIMS" => {
                    zones.push(zona(|x| Self::kriteria_mabims(x.moon_alt_mari, x.elo_geo), 0.0, &mut *sn, &mut *mo))
                }
                VISIBILITY_ENGINE_IR_TURKI => {
                    zones.push(zona(|x| Self::kriteria_turki(x.moon_alt_geo, x.elo_geo), 0.0, &mut *sn, &mut *mo));
                }
                _ => zones.push(None),
            }

            out.push(LatRowResult { lat, zones, merah: lon_merah, alt_lines, sunset00_ut: lon_sunset00_ut });
        }
        out
    }

    // ───────────────────────────────────────────────────────────────────
    // FAJAR SELANDIA BARU (UT)
    // ───────────────────────────────────────────────────────────────────

    /// JD (UT) fajar di Wellington (174°48′ BT, 41°19′ LS, UTC+12) pada hari ijtimak, dengan sudut tinggi Matahari
    /// `hm_f` (mis. −18). Dipakai KHGT: ijtimak harus sebelum fajar NZ.
    pub fn calc_fajar_nz_utc(jd_ijt_geo: f64, hm_f: f64, sn: &mut dyn SunLike) -> f64 {
        let lon_nz = 174.0 + 48.0 / 60.0;
        let lat_nz = -(41.0 + 19.0 / 60.0);
        let tz_nz = 12.0;
        let kwd = (lon_nz - tz_nz * 15.0) / 15.0;

        let jd_midnight = (jd_ijt_geo + 0.5).floor() - 0.5;
        let jdfp = jd_midnight + 17.0 / 24.0;

        let dek = sn.sun_geocentric_declination(jdfp, 0.0);
        let eqt = sn.equation_of_time(jdfp, 0.0);

        let cos_h_am = (MF.rad(hm_f).sin() - MF.rad(lat_nz).sin() * MF.rad(dek).sin())
            / (MF.rad(lat_nz).cos() * MF.rad(dek).cos());

        let ham = MF.deg(extras_dclamp(cos_h_am, -1.0, 1.0).acos());
        let awf = 12.0 - eqt - ham / 15.0 - kwd;

        let mut awf_utc = dart_mod(awf - 12.0, 24.0);
        if awf_utc < 0.0 {
            awf_utc += 24.0;
        }

        let jd_fajar1 = jd_midnight + awf_utc / 24.0;

        // Iterasi 2
        let dek2 = sn.sun_geocentric_declination(jd_fajar1, 0.0);
        let eqt2 = sn.equation_of_time(jd_fajar1, 0.0);

        let cos_h_am2 = (MF.rad(hm_f).sin() - MF.rad(lat_nz).sin() * MF.rad(dek2).sin())
            / (MF.rad(lat_nz).cos() * MF.rad(dek2).cos());
        let ham2 = MF.deg(extras_dclamp(cos_h_am2, -1.0, 1.0).acos());

        let awf2 = 12.0 - eqt2 - ham2 / 15.0 - kwd;
        let mut awf_utc2 = dart_mod(awf2 - 12.0, 24.0);
        if awf_utc2 < 0.0 {
            awf_utc2 += 24.0;
        }

        jd_midnight + awf_utc2 / 24.0
    }

    // ───────────────────────────────────────────────────────────────────
    // GEOMETRI: spline & poligon
    // ───────────────────────────────────────────────────────────────────

    /// Spline Catmull-Rom (hasil bujur di-clamp ke [−180, 180]). Titik = `[lat, lon]`. Kurang dari 4 titik →
    /// dikembalikan apa adanya (salinan). Default Dart: sub 8.
    pub fn smooth_catmull_rom(pts: &[[f64; 2]], sub: i32) -> Vec<[f64; 2]> {
        if pts.len() < 4 {
            return pts.to_vec();
        }
        let mut out = Vec::new();
        let n = pts.len() as i64;
        for i in 0..n - 1 {
            let p0 = pts[dart_clamp_int(i - 1, 0, n - 1) as usize];
            let p1 = pts[i as usize];
            let p2 = pts[(i + 1) as usize];
            let p3 = pts[dart_clamp_int(i + 2, 0, n - 1) as usize];
            for s in 0..sub {
                let t = f64::from(s) / f64::from(sub);
                let t2 = t * t;
                let t3 = t2 * t;
                let lat = 0.5
                    * (2.0 * p1[0]
                        + (-p0[0] + p2[0]) * t
                        + (2.0 * p0[0] - 5.0 * p1[0] + 4.0 * p2[0] - p3[0]) * t2
                        + (-p0[0] + 3.0 * p1[0] - 3.0 * p2[0] + p3[0]) * t3);
                let lon = 0.5
                    * (2.0 * p1[1]
                        + (-p0[1] + p2[1]) * t
                        + (2.0 * p0[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3[1]) * t2
                        + (-p0[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3[1]) * t3);
                out.push([lat, extras_dclamp(lon, -180.0, 180.0)]);
            }
        }
        out.push(pts[pts.len() - 1]);
        out
    }

    /// Poligon tertutup dari tepi (semua baris lintang). `side_lon` = −180 (zona kriteria, diisi ke barat) atau
    /// +180 (zona merah, ke timur). Semua baris menempel di sisi → kosong (zona kosong).
    pub fn build_poly(edge: &[[f64; 2]], side_lon: f64) -> Vec<[f64; 2]> {
        if edge.is_empty() {
            return Vec::new();
        }
        if edge.iter().all(|e| (e[1] - side_lon).abs() < 1e-6) {
            return Vec::new();
        }
        let mut poly = Self::smooth_catmull_rom(edge, 8);
        for e in edge.iter().rev() {
            poly.push([e[0], side_lon]);
        }
        poly.push(poly[0]);
        poly
    }

    /// Jumlah zona per metode (Odeh 3, Yallop 4, SAAO 2, lainnya 1).
    pub fn jumlah_zona(method: &str) -> i32 {
        match method {
            "Odeh" => 3,
            "Yallop" => 4,
            "SAAO" => 2,
            _ => 1,
        }
    }

    // ───────────────────────────────────────────────────────────────────
    // ENTRY POINT
    // ───────────────────────────────────────────────────────────────────

    /// JD ijtimak geosentris (2 iterasi ΔT) — sama dengan `PetaVisibilitasService::pre_hitung`.
    pub fn pre_hitung_ijtimak(bln_h: i32, thn_h: i32) -> IjtimakGeo {
        let mut mo = MoonFunction::default();
        let jd1 = mo.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtima");
        let d_t = DT.delta_t(jd1.floor() + 0.5);
        let jd2 = mo.geocentric_conjunction(bln_h, thn_h, d_t, "Ijtima");
        IjtimakGeo { jd_ijtimak: jd2, delta_t: d_t }
    }

    /// Hitung peta visibilitas hilal global (versi sinkron `computeVisibilityIsolate`). Berat: dengan akurasi selain
    /// `"Akurasi Sedang"` (VSOP87/ELPMPP02) bisa butuh puluhan detik.
    pub fn compute_visibility(params: &VisibilityComputeParams) -> VisibilityResult {
        let bln_h = params.bln_h;
        let thn_h = params.thn_h;
        let tbh_hari = params.tbh_hari;
        let lat_step = params.lat_step.unwrap_or(3.0);
        let method = params.method.as_deref().unwrap_or("Odeh");
        let subuh_angle = params.subuh_angle.unwrap_or(-18.0);
        let akurasi = params.akurasi.as_deref().unwrap_or(VISIBILITY_ENGINE_SEDANG);

        let jd_ijt_geo = Self::pre_hitung_ijtimak(bln_h, thn_h).jd_ijtimak;

        let jd_hitung = jd_ijt_geo + f64::from(tbh_hari);
        let tgl_m = atoi(&JDC.jdkm(jd_hitung, 0.0, "TGL")) as i32;
        let bln_m = atoi(&JDC.jdkm(jd_hitung, 0.0, "BLN")) as i32;
        let thn_m = atoi(&JDC.jdkm(jd_hitung, 0.0, "THN")) as i32;

        let mut all_lats = Vec::new();
        let mut lat = 65.0;
        while lat >= -65.0 {
            all_lats.push(lat);
            lat -= lat_step;
        }

        let mut all_results = Self::process_lat_batch(&LatBatchArgs {
            tgl_m,
            bln_m,
            thn_m,
            bln_h,
            thn_h,
            jd_ijtimak_geo: jd_ijt_geo,
            method: method.to_string(),
            akurasi: Some(akurasi.to_string()),
            lat_list: all_lats,
        });
        all_results.sort_by(|a, b| {
            let d = b.lat - a.lat;
            if d < 0.0 {
                std::cmp::Ordering::Less
            } else if d > 0.0 {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });

        let n_zones = Self::jumlah_zona(method);

        // Zona kriteria: baris tanpa zona → batas = −180 (kosong)
        let mut polygons = Vec::new();
        for zi in 0..n_zones as usize {
            let edge: Vec<[f64; 2]> = all_results
                .iter()
                .map(|row| [row.lat, row.zones.get(zi).copied().flatten().unwrap_or(-180.0)])
                .collect();
            polygons.push(Self::build_poly(&edge, -180.0));
        }

        // Zona merah (indeks terakhir): baris tanpa merah → batas = +180 (kosong)
        {
            let edge: Vec<[f64; 2]> = all_results.iter().map(|row| [row.lat, row.merah.unwrap_or(180.0)]).collect();
            polygons.push(Self::build_poly(&edge, 180.0));
        }

        // Garis ketinggian
        let mut altitude_lines = Vec::new();
        for ai in 0..Self::ALTITUDE_LINES.len() {
            let mut pts = Vec::new();
            for row in &all_results {
                if let Some(&Some(lon)) = row.alt_lines.get(ai) {
                    if lon > -180.0 {
                        pts.push([row.lat, lon]);
                    }
                }
            }
            if pts.len() < 2 {
                altitude_lines.push(Vec::new());
            } else {
                altitude_lines.push(Self::smooth_catmull_rom(&pts, 6));
            }
        }

        let mut sunset00_ut_line = Vec::new();
        let mut first_visible_coord = None;

        if method == VISIBILITY_ENGINE_IR_TURKI {
            let mut pts = Vec::new();
            for row in &all_results {
                if let Some(lon) = row.sunset00_ut {
                    if (-180.0..=180.0).contains(&lon) {
                        pts.push([row.lat, lon]);
                    }
                }
            }
            if pts.len() >= 2 {
                sunset00_ut_line = Self::smooth_catmull_rom(&pts, 6);
            }

            let mut max_lon: Option<f64> = None;
            let mut max_lat: Option<f64> = None;
            for row in &all_results {
                let lon = row.zones.first().copied().flatten();
                if let Some(l) = lon {
                    if l > -180.0 && l < 180.0 && max_lon.is_none_or(|m| l > m) {
                        max_lon = Some(l);
                        max_lat = Some(row.lat);
                    }
                }
            }
            if let (Some(lon), Some(lat)) = (max_lon, max_lat) {
                first_visible_coord = Some(TitikPeta { lat, lon });
            }
        }

        let mut jd_fajar_nz = None;
        let mut ijtimak_sebelum_fajar_nz = None;
        if method == VISIBILITY_ENGINE_IR_TURKI {
            let mut sn_nz: Box<dyn SunLike> = if akurasi == VISIBILITY_ENGINE_SEDANG {
                Box::new(SunCalculator::default())
            } else {
                Box::new(SunFunction::default())
            };
            let f = Self::calc_fajar_nz_utc(jd_ijt_geo, subuh_angle, &mut *sn_nz);
            jd_fajar_nz = Some(f);
            ijtimak_sebelum_fajar_nz = Some(jd_ijt_geo < f);
        }

        VisibilityResult {
            polygons,
            altitude_lines,
            sunset00_ut_line,
            first_visible_coord,
            info: VisibilityInfo { jd_ijtimak: jd_ijt_geo, tgl_m, bln_m, thn_m, jd_fajar_nz, ijtimak_sebelum_fajar_nz },
        }
    }
}

#[allow(clippy::manual_range_contains)] // NaN lolos seperti Go/Dart
fn visibility_engine_lon_or_none(lon_m: f64) -> Option<f64> {
    if lon_m < -180.0 || lon_m > 180.0 {
        return None;
    }
    Some(lon_m)
}
