//! Port `solar_eclipse_service.go`: [`SolarEclipseService`], elemen Besselian dan gerhana Matahari lokal.
// CATATAN (port Rust): variabel lokal dideklarasikan dengan nilai awal seperti Dart walau langsung ditimpa di dalam
// loop, sehingga lint `unused_assignments` dimatikan di modul ini.
#![allow(unused_assignments)]

use std::f64::consts::PI;

use crate::dart::dart_round;
use crate::{
    DynamicalTime, EclipseEphemerisBody, MathFunction, MoonFunction, SolarBesselianResult, SolarEclipseLocalResult,
    SunFunction,
};

pub(crate) const MF: MathFunction = MathFunction;
const DT: DynamicalTime = DynamicalTime;

/// Hisab gerhana Matahari dengan elemen Besselian (port `SolarEclipseService`, persis_times
/// `lib/src/service/solar_eclipse_service.dart`): global (kontak P/U/C, jalur sentral) dan lokal (kontak U1–U4
/// untuk satu lokasi). Waktu hasil berupa JD (TD dan UT).
///
/// Kode sengaja dipertahankan 1:1 dengan Dart (urutan operasi floating-point) agar hasil identik.
/// [`SunFunction`] dan [`MoonFunction`] di dalamnya bercache 1-slot **per nilai**, sehingga method-nya memakai
/// `&mut self`. `SolarEclipseService::default()` siap dipakai.
///
/// ```
/// use persis_times::SolarEclipseService;
/// let mut se = SolarEclipseService::default();
/// // Gerhana Matahari 20 April 2023 (29 Ramadan 1444 H).
/// let g = se.solar_eclipse_global(9, 1444).expect("ada konjungsi gerhana");
/// assert!(g.ada);
/// ```
#[derive(Debug, Default, Clone)]
pub struct SolarEclipseService {
    pub(crate) sn: SunFunction,
    pub(crate) mo: MoonFunction,
}

impl SolarEclipseService {
    /// Elemen Besselian gerhana Matahari untuk bulan Hijriah tertentu; `None` bila tidak ada konjungsi gerhana.
    pub fn s_besselian(&mut self, hijri_month: i32, hijri_year: i32) -> Option<SolarBesselianResult> {
        let jde_solar_eclipse1 = self.mo.jde_eclipse_modified(hijri_month, hijri_year, 1);

        if jde_solar_eclipse1 <= 0.0 {
            return None;
        }

        let jde_solar_eclipse2 = MF.floor(jde_solar_eclipse1)
            + (dart_round((jde_solar_eclipse1 - MF.floor(jde_solar_eclipse1)) * 24.0)) / 24.0;

        let t0 = dart_round(((jde_solar_eclipse2 + 0.5) - (jde_solar_eclipse2 + 0.5).floor()) * 24.0);

        let delta_t = DT.delta_t(jde_solar_eclipse2);

        // === SUN ===
        let ar_sm2 = self.sn.sun_geocentric_right_ascension(jde_solar_eclipse2 - 2.0 / 24.0, 0.0);
        let ar_sm1 = self.sn.sun_geocentric_right_ascension(jde_solar_eclipse2 - 1.0 / 24.0, 0.0);
        let ar_s00 = self.sn.sun_geocentric_right_ascension(jde_solar_eclipse2, 0.0);
        let ar_sp1 = self.sn.sun_geocentric_right_ascension(jde_solar_eclipse2 + 1.0 / 24.0, 0.0);
        let ar_sp2 = self.sn.sun_geocentric_right_ascension(jde_solar_eclipse2 + 2.0 / 24.0, 0.0);

        let d_sm2 = self.sn.sun_geocentric_declination(jde_solar_eclipse2 - 2.0 / 24.0, 0.0);
        let d_sm1 = self.sn.sun_geocentric_declination(jde_solar_eclipse2 - 1.0 / 24.0, 0.0);
        let d_s00 = self.sn.sun_geocentric_declination(jde_solar_eclipse2, 0.0);
        let d_sp1 = self.sn.sun_geocentric_declination(jde_solar_eclipse2 + 1.0 / 24.0, 0.0);
        let d_sp2 = self.sn.sun_geocentric_declination(jde_solar_eclipse2 + 2.0 / 24.0, 0.0);

        let r_sm2 = self.sn.sun_geocentric_distance(jde_solar_eclipse2 - 2.0 / 24.0, 0.0, "AU");
        let r_sm1 = self.sn.sun_geocentric_distance(jde_solar_eclipse2 - 1.0 / 24.0, 0.0, "AU");
        let r_s00 = self.sn.sun_geocentric_distance(jde_solar_eclipse2, 0.0, "AU");
        let r_sp1 = self.sn.sun_geocentric_distance(jde_solar_eclipse2 + 1.0 / 24.0, 0.0, "AU");
        let r_sp2 = self.sn.sun_geocentric_distance(jde_solar_eclipse2 + 2.0 / 24.0, 0.0, "AU");

        // === MOON ===
        let ar_mm2 = self.mo.moon_geocentric_right_ascension(jde_solar_eclipse2 - 2.0 / 24.0, 0.0);
        let ar_mm1 = self.mo.moon_geocentric_right_ascension(jde_solar_eclipse2 - 1.0 / 24.0, 0.0);
        let ar_m00 = self.mo.moon_geocentric_right_ascension(jde_solar_eclipse2, 0.0);
        let ar_mp1 = self.mo.moon_geocentric_right_ascension(jde_solar_eclipse2 + 1.0 / 24.0, 0.0);
        let ar_mp2 = self.mo.moon_geocentric_right_ascension(jde_solar_eclipse2 + 2.0 / 24.0, 0.0);

        let d_mm2 = self.mo.moon_geocentric_declination(jde_solar_eclipse2 - 2.0 / 24.0, 0.0);
        let d_mm1 = self.mo.moon_geocentric_declination(jde_solar_eclipse2 - 1.0 / 24.0, 0.0);
        let d_m00 = self.mo.moon_geocentric_declination(jde_solar_eclipse2, 0.0);
        let d_mp1 = self.mo.moon_geocentric_declination(jde_solar_eclipse2 + 1.0 / 24.0, 0.0);
        let d_mp2 = self.mo.moon_geocentric_declination(jde_solar_eclipse2 + 2.0 / 24.0, 0.0);

        let hp_mm2 = self.mo.moon_equatorial_horizontal_parallax(jde_solar_eclipse2 - 2.0 / 24.0, 0.0);
        let hp_mm1 = self.mo.moon_equatorial_horizontal_parallax(jde_solar_eclipse2 - 1.0 / 24.0, 0.0);
        let hp_m00 = self.mo.moon_equatorial_horizontal_parallax(jde_solar_eclipse2, 0.0);
        let hp_mp1 = self.mo.moon_equatorial_horizontal_parallax(jde_solar_eclipse2 + 1.0 / 24.0, 0.0);
        let hp_mp2 = self.mo.moon_equatorial_horizontal_parallax(jde_solar_eclipse2 + 2.0 / 24.0, 0.0);

        // === bm ===
        // CATATAN (port Rust): `8.794 / 3600.0` dihitung per operasi f64 seperti Dart/Java (0.002442777777777778);
        // Go melipat konstanta secara eksak (0.0024427777777777777, selisih 1 ULP).
        let bm2 = MF.rad(8.794 / 3600.0).sin() / r_sm2 / MF.rad(hp_mm2).sin();
        let bm1 = MF.rad(8.794 / 3600.0).sin() / r_sm1 / MF.rad(hp_mm1).sin();
        let b00 = MF.rad(8.794 / 3600.0).sin() / r_s00 / MF.rad(hp_m00).sin();
        let bp1 = MF.rad(8.794 / 3600.0).sin() / r_sp1 / MF.rad(hp_mp1).sin();
        let bp2 = MF.rad(8.794 / 3600.0).sin() / r_sp2 / MF.rad(hp_mp2).sin();

        // === g1 ===
        let g1m2 = MF.rad(d_sm2).cos() * MF.rad(ar_sm2).cos() - bm2 * MF.rad(d_mm2).cos() * MF.rad(ar_mm2).cos();
        let g1m1 = MF.rad(d_sm1).cos() * MF.rad(ar_sm1).cos() - bm1 * MF.rad(d_mm1).cos() * MF.rad(ar_mm1).cos();
        let g100 = MF.rad(d_s00).cos() * MF.rad(ar_s00).cos() - b00 * MF.rad(d_m00).cos() * MF.rad(ar_m00).cos();
        let g1p1 = MF.rad(d_sp1).cos() * MF.rad(ar_sp1).cos() - bp1 * MF.rad(d_mp1).cos() * MF.rad(ar_mp1).cos();
        let g1p2 = MF.rad(d_sp2).cos() * MF.rad(ar_sp2).cos() - bp2 * MF.rad(d_mp2).cos() * MF.rad(ar_mp2).cos();

        // === g2 ===
        let g2m2 = MF.rad(d_sm2).cos() * MF.rad(ar_sm2).sin() - bm2 * MF.rad(d_mm2).cos() * MF.rad(ar_mm2).sin();
        let g2m1 = MF.rad(d_sm1).cos() * MF.rad(ar_sm1).sin() - bm1 * MF.rad(d_mm1).cos() * MF.rad(ar_mm1).sin();
        let g200 = MF.rad(d_s00).cos() * MF.rad(ar_s00).sin() - b00 * MF.rad(d_m00).cos() * MF.rad(ar_m00).sin();
        let g2p1 = MF.rad(d_sp1).cos() * MF.rad(ar_sp1).sin() - bp1 * MF.rad(d_mp1).cos() * MF.rad(ar_mp1).sin();
        let g2p2 = MF.rad(d_sp2).cos() * MF.rad(ar_sp2).sin() - bp2 * MF.rad(d_mp2).cos() * MF.rad(ar_mp2).sin();

        // === g3 ===
        let g3m2 = MF.rad(d_sm2).sin() - bm2 * MF.rad(d_mm2).sin();
        let g3m1 = MF.rad(d_sm1).sin() - bm1 * MF.rad(d_mm1).sin();
        let g300 = MF.rad(d_s00).sin() - b00 * MF.rad(d_m00).sin();
        let g3p1 = MF.rad(d_sp1).sin() - bp1 * MF.rad(d_mp1).sin();
        let g3p2 = MF.rad(d_sp2).sin() - bp2 * MF.rad(d_mp2).sin();

        // === a ===
        let am2 = MF.modulo(MF.deg(g2m2.atan2(g1m2)), 360.0);
        let am1 = MF.modulo(MF.deg(g2m1.atan2(g1m1)), 360.0);
        let a00 = MF.modulo(MF.deg(g200.atan2(g100)), 360.0);
        let ap1 = MF.modulo(MF.deg(g2p1.atan2(g1p1)), 360.0);
        let ap2 = MF.modulo(MF.deg(g2p2.atan2(g1p2)), 360.0);

        // === d === (lambda TS `dm` → method privat dm)

        let dm2 = self.dm(g3m2, g1m2, g2m2);
        let dm1 = self.dm(g3m1, g1m1, g2m1);
        let d00 = self.dm(g300, g100, g200);
        let dp1 = self.dm(g3p1, g1p1, g2p1);
        let dp2 = self.dm(g3p2, g1p2, g2p2);

        // === gm === (lambda TS `gm` → method privat gm)

        let gm2 = self.gm(g1m2, g2m2, g3m2);
        let gm1 = self.gm(g1m1, g2m1, g3m1);
        let g00 = self.gm(g100, g200, g300);
        let gp1 = self.gm(g1p1, g2p1, g3p1);
        let gp2 = self.gm(g1p2, g2p2, g3p2);

        // === xm === (lambda TS `xm` → method privat xm)

        let xm2 = self.xm(d_mm2, ar_mm2, am2, hp_mm2);
        let xm1 = self.xm(d_mm1, ar_mm1, am1, hp_mm1);
        let x00 = self.xm(d_m00, ar_m00, a00, hp_m00);
        let xp1 = self.xm(d_mp1, ar_mp1, ap1, hp_mp1);
        let xp2 = self.xm(d_mp2, ar_mp2, ap2, hp_mp2);

        // === ym === (lambda TS `ym` → method privat ym)

        let ym2 = self.ym(d_mm2, dm2, ar_mm2, am2, hp_mm2);
        let ym1 = self.ym(d_mm1, dm1, ar_mm1, am1, hp_mm1);
        let y00 = self.ym(d_m00, d00, ar_m00, a00, hp_m00);
        let yp1 = self.ym(d_mp1, dp1, ar_mp1, ap1, hp_mp1);
        let yp2 = self.ym(d_mp2, dp2, ar_mp2, ap2, hp_mp2);

        // === zm === (lambda TS `zm` → method privat zm)

        let zm2 = self.zm(d_mm2, dm2, ar_mm2, am2, hp_mm2);
        let zm1 = self.zm(d_mm1, dm1, ar_mm1, am1, hp_mm1);
        let z00 = self.zm(d_m00, d00, ar_m00, a00, hp_m00);
        let zp1 = self.zm(d_mp1, dp1, ar_mp1, ap1, hp_mp1);
        let zp2 = self.zm(d_mp2, dp2, ar_mp2, ap2, hp_mp2);

        // === sin(f1,f2) ===
        let sinf1m2 = 0.004664026 / (gm2 * r_sm2);
        let sinf1m1 = 0.004664026 / (gm1 * r_sm1);
        let sinf100 = 0.004664026 / (g00 * r_s00);
        let sinf1p1 = 0.004664026 / (gp1 * r_sp1);
        let sinf1p2 = 0.004664026 / (gp2 * r_sp2);

        let sinf2m2 = 0.004640784 / (gm2 * r_sm2);
        let sinf2m1 = 0.004640784 / (gm1 * r_sm1);
        let sinf200 = 0.004640784 / (g00 * r_s00);
        let sinf2p1 = 0.004640784 / (gp1 * r_sp1);
        let sinf2p2 = 0.004640784 / (gp2 * r_sp2);

        // === tan(f1,f2) ===
        let tanf1m2 = sinf1m2.asin().tan();
        let tanf1m1 = sinf1m1.asin().tan();
        let tanf100 = sinf100.asin().tan();
        let tanf1p1 = sinf1p1.asin().tan();
        let tanf1p2 = sinf1p2.asin().tan();

        let tanf2m2 = sinf2m2.asin().tan();
        let tanf2m1 = sinf2m1.asin().tan();
        let tanf200 = sinf200.asin().tan();
        let tanf2p1 = sinf2p1.asin().tan();
        let tanf2p2 = sinf2p2.asin().tan();

        // === C1 & C2 ===
        let c1m2 = zm2 + 0.2724880 / sinf1m2;
        let c1m1 = zm1 + 0.2724880 / sinf1m1;
        let c100 = z00 + 0.2724880 / sinf100;
        let c1p1 = zp1 + 0.2724880 / sinf1p1;
        let c1p2 = zp2 + 0.2724880 / sinf1p2;

        let c2m2 = zm2 - 0.2722810 / sinf2m2;
        let c2m1 = zm1 - 0.2722810 / sinf2m1;
        let c200 = z00 - 0.2722810 / sinf200;
        let c2p1 = zp1 - 0.2722810 / sinf2p1;
        let c2p2 = zp2 - 0.2722810 / sinf2p2;

        // === l1 l2 ===
        let l1m2 = c1m2 * tanf1m2;
        let l1m1 = c1m1 * tanf1m1;
        let l100 = c100 * tanf100;
        let l1p1 = c1p1 * tanf1p1;
        let l1p2 = c1p2 * tanf1p2;

        let l2m2 = c2m2 * tanf2m2;
        let l2m1 = c2m1 * tanf2m1;
        let l200 = c200 * tanf200;
        let l2p1 = c2p1 * tanf2p1;
        let l2p2 = c2p2 * tanf2p2;

        // === GAST → mu ===
        let gastm2 = self.sn.greenwich_apparent_siderial_time(jde_solar_eclipse2 - 2.0 / 24.0, 0.0);
        let gastm1 = self.sn.greenwich_apparent_siderial_time(jde_solar_eclipse2 - 1.0 / 24.0, 0.0);
        let gast00 = self.sn.greenwich_apparent_siderial_time(jde_solar_eclipse2, 0.0);
        let gastp1 = self.sn.greenwich_apparent_siderial_time(jde_solar_eclipse2 + 1.0 / 24.0, 0.0);
        let gastp2 = self.sn.greenwich_apparent_siderial_time(jde_solar_eclipse2 + 2.0 / 24.0, 0.0);

        let mum2 = MF.modulo(gastm2 - am2, 360.0);
        let mum1 = MF.modulo(gastm1 - am1, 360.0);
        let mu00 = MF.modulo(gast00 - a00, 360.0);
        let mup1 = MF.modulo(gastp1 - ap1, 360.0);
        let mup2 = MF.modulo(gastp2 - ap2, 360.0);

        // ---------------- Hasil Interpolasi ----------------

        Some(SolarBesselianResult {
            jde: Some(jde_solar_eclipse2),
            delta_t: Some(delta_t),
            t0: Some(t0),

            x: Some(vec![
                MF.interp5(xm2, xm1, x00, xp1, xp2, 0),
                MF.interp5(xm2, xm1, x00, xp1, xp2, 1),
                MF.interp5(xm2, xm1, x00, xp1, xp2, 2),
                MF.interp5(xm2, xm1, x00, xp1, xp2, 3),
                MF.interp5(xm2, xm1, x00, xp1, xp2, 4),
            ]),

            y: Some(vec![
                MF.interp5(ym2, ym1, y00, yp1, yp2, 0),
                MF.interp5(ym2, ym1, y00, yp1, yp2, 1),
                MF.interp5(ym2, ym1, y00, yp1, yp2, 2),
                MF.interp5(ym2, ym1, y00, yp1, yp2, 3),
                MF.interp5(ym2, ym1, y00, yp1, yp2, 4),
            ]),

            d: Some(vec![
                MF.interp5(dm2, dm1, d00, dp1, dp2, 0),
                MF.interp5(dm2, dm1, d00, dp1, dp2, 1),
                MF.interp5(dm2, dm1, d00, dp1, dp2, 2),
                MF.interp5(dm2, dm1, d00, dp1, dp2, 3),
                MF.interp5(dm2, dm1, d00, dp1, dp2, 4),
            ]),

            mu: Some(vec![
                MF.interp5_angle(mum2, mum1, mu00, mup1, mup2, 0),
                MF.interp5_angle(mum2, mum1, mu00, mup1, mup2, 1),
                MF.interp5_angle(mum2, mum1, mu00, mup1, mup2, 2),
                MF.interp5_angle(mum2, mum1, mu00, mup1, mup2, 3),
                MF.interp5_angle(mum2, mum1, mu00, mup1, mup2, 4),
            ]),

            l1: Some(vec![
                MF.interp5(l1m2, l1m1, l100, l1p1, l1p2, 0),
                MF.interp5(l1m2, l1m1, l100, l1p1, l1p2, 1),
                MF.interp5(l1m2, l1m1, l100, l1p1, l1p2, 2),
                MF.interp5(l1m2, l1m1, l100, l1p1, l1p2, 3),
                MF.interp5(l1m2, l1m1, l100, l1p1, l1p2, 4),
            ]),

            l2: Some(vec![
                MF.interp5(l2m2, l2m1, l200, l2p1, l2p2, 0),
                MF.interp5(l2m2, l2m1, l200, l2p1, l2p2, 1),
                MF.interp5(l2m2, l2m1, l200, l2p1, l2p2, 2),
                MF.interp5(l2m2, l2m1, l200, l2p1, l2p2, 3),
                MF.interp5(l2m2, l2m1, l200, l2p1, l2p2, 4),
            ]),

            tanf1: Some(tanf100),
            tanf2: Some(tanf200),
        })
    }

    // Lambda lokal TS di sBesselian (dm, gm, xm, ym, zm) → method tak-ekspor (rumus & urutan operasi sama).

    fn dm(&self, g3: f64, g1: f64, g2: f64) -> f64 {
        MF.deg((g3 / (g1 * g1 + g2 * g2).sqrt()).atan())
    }

    fn gm(&self, g1: f64, g2: f64, g3: f64) -> f64 {
        (g1 * g1 + g2 * g2 + g3 * g3).sqrt()
    }

    fn xm(&self, d_m: f64, a_m: f64, a: f64, hp: f64) -> f64 {
        (MF.rad(d_m).cos() * MF.rad(a_m - a).sin()) / MF.rad(hp).sin()
    }

    fn ym(&self, d_m: f64, d: f64, a_m: f64, a: f64, hp: f64) -> f64 {
        (MF.rad(d_m).sin() * MF.rad(d).cos() - MF.rad(d_m).cos() * MF.rad(d).sin() * MF.rad(a_m - a).cos())
            / MF.rad(hp).sin()
    }

    fn zm(&self, d_m: f64, d: f64, a_m: f64, a: f64, hp: f64) -> f64 {
        (MF.rad(d_m).sin() * MF.rad(d).sin() + MF.rad(d_m).cos() * MF.rad(d).cos() * MF.rad(a_m - a).cos())
            / MF.rad(hp).sin()
    }

    /// Gerhana Matahari lokal (kontak U1–U4) untuk satu lokasi; `None` bila tidak ada konjungsi gerhana bulan itu.
    /// `tm_zn` tidak dipakai di Dart.
    #[allow(clippy::too_many_arguments)]
    pub fn solar_eclipse_local(
        &mut self,
        bln_h: i32,
        thn_h: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        tm_zn: f64,
    ) -> Option<SolarEclipseLocalResult> {
        let _ = tm_zn;
        // CATATAN: parameter tmZn tidak dipakai di Dart.
        // 🔴 CEK DULU APAKAH ADA GERHANA
        let bessel = self.s_besselian(bln_h, thn_h)?;

        if !bessel.is_valid() {
            return None;
        }

        // ===================== Variabel =====================
        let mut t_mx = 0.0;
        let mut pi = 0.0;
        let mut s_big = 0.0;
        let mut c_big = 0.0;
        let mut x_mx = 0.0;
        let mut y_mx = 0.0;
        let mut d_mx = 0.0;
        let mut mu_mx = 0.0;
        let mut l1_mx = 0.0;
        let mut l2_mx = 0.0;
        let mut xp_mx = 0.0;
        let mut yp_mx = 0.0;
        let mut h_mx = 0.0;
        let mut p_mx = 0.0;
        let mut q_mx = 0.0;
        let mut r_mx = 0.0;
        let mut pr_mx = 0.0;
        let mut qp_mx = 0.0;
        let mut u_mx = 0.0;
        let mut v_mx = 0.0;
        let mut a_mx = 0.0;
        let mut b_mx = 0.0;
        let mut n_mx = 0.0;
        let mut pp_mx = 0.0;
        let mut aa_mx = 0.0;

        // ===================== Data Besselian =====================
        let x = bessel.x.as_deref().unwrap_or_default();
        let y = bessel.y.as_deref().unwrap_or_default();
        let d = bessel.d.as_deref().unwrap_or_default();
        let mu = bessel.mu.as_deref().unwrap_or_default();
        let l1 = bessel.l1.as_deref().unwrap_or_default();
        let l2 = bessel.l2.as_deref().unwrap_or_default();
        let tanf1 = bessel.tanf1.unwrap_or_default();
        let tanf2 = bessel.tanf2.unwrap_or_default();
        let delta_t = bessel.delta_t.unwrap_or_default();
        let t0 = bessel.t0.unwrap_or_default();
        let jde2 = bessel.jde.unwrap_or_default();

        t_mx += pp_mx;
        // ===================== Iterasi 5 kali =====================
        for _ in 1..=5 {
            pi = (0.99664719 * MF.rad(g_lat).tan()).atan();

            s_big = 0.99664719 * pi.sin() + (elev / 6378140.0) * MF.rad(g_lat).sin();
            c_big = pi.cos() + (elev / 6378140.0) * MF.rad(g_lat).cos();

            x_mx =
                x[0] + x[1] * t_mx + x[2] * t_mx * t_mx + x[3] * t_mx * t_mx * t_mx + x[4] * t_mx * t_mx * t_mx * t_mx;
            y_mx =
                y[0] + y[1] * t_mx + y[2] * t_mx * t_mx + y[3] * t_mx * t_mx * t_mx + y[4] * t_mx * t_mx * t_mx * t_mx;
            d_mx =
                d[0] + d[1] * t_mx + d[2] * t_mx * t_mx + d[3] * t_mx * t_mx * t_mx + d[4] * t_mx * t_mx * t_mx * t_mx;

            mu_mx = mu[0]
                + mu[1] * t_mx
                + mu[2] * t_mx * t_mx
                + mu[3] * t_mx * t_mx * t_mx
                + mu[4] * t_mx * t_mx * t_mx * t_mx;

            l1_mx = l1[0]
                + l1[1] * t_mx
                + l1[2] * t_mx * t_mx
                + l1[3] * t_mx * t_mx * t_mx
                + l1[4] * t_mx * t_mx * t_mx * t_mx;
            l2_mx = l2[0]
                + l2[1] * t_mx
                + l2[2] * t_mx * t_mx
                + l2[3] * t_mx * t_mx * t_mx
                + l2[4] * t_mx * t_mx * t_mx * t_mx;

            xp_mx = x[1] + 2.0 * x[2] * t_mx + 3.0 * x[3] * t_mx * t_mx + 4.0 * x[4] * t_mx * t_mx * t_mx;
            yp_mx = y[1] + 2.0 * y[2] * t_mx + 3.0 * y[3] * t_mx * t_mx + 4.0 * y[4] * t_mx * t_mx * t_mx;

            h_mx = MF.rad(mu_mx + g_lon - 0.00417807 * delta_t);

            p_mx = c_big * h_mx.sin();
            q_mx = s_big * MF.rad(d_mx).cos() - c_big * h_mx.cos() * MF.rad(d_mx).sin();
            r_mx = s_big * MF.rad(d_mx).sin() + c_big * h_mx.cos() * MF.rad(d_mx).cos();

            pr_mx = 0.01745329 * mu[1] * c_big * h_mx.cos();
            qp_mx = 0.01745329 * (mu[1] * p_mx * MF.rad(d_mx).sin() - r_mx * d[1]);

            u_mx = x_mx - p_mx;
            v_mx = y_mx - q_mx;

            a_mx = xp_mx - pr_mx;
            b_mx = yp_mx - qp_mx;

            n_mx = a_mx * a_mx + b_mx * b_mx;

            pp_mx = -(u_mx * a_mx + v_mx * b_mx) / n_mx;
            t_mx += pp_mx;
        }

        // ===================== Waktu maksimum gerhana =====================
        aa_mx = t0 + t_mx - delta_t / 3600.0;
        let jd_solar_mx = MF.floor(jde2 + 0.5) - 0.5 + (aa_mx / 24.0);

        // ===================== Magnitude & Obskurasi =====================
        let mm = (u_mx * u_mx + v_mx * v_mx).sqrt();
        let l1p = l1_mx - r_mx * tanf1;
        let l2p = l2_mx - r_mx * tanf2;

        let mag = (l1p - mm) / (l1p + l2p);

        if mag <= 0.0 {
            return Some(SolarEclipseLocalResult {
                ada: false,
                keterangan: "Tidak terjadi gerhana".into(),
                besselian: Some(bessel),
                jenis: "TIDAK TERJADI GERHANA".into(),
                ..Default::default()
            });
        }

        let nn = n_mx.sqrt();
        let zz = (a_mx * v_mx - u_mx * b_mx) / (nn * l1p);
        let tau = (l1p / nn) * (1.0 - zz * zz).sqrt();

        let rp_mx = 2.0 * mm / (l1p + l2p);
        let sp_mx = (l1p - l2p) / (l1p + l2p);

        let yy = (sp_mx * sp_mx + rp_mx * rp_mx - 1.0) / (2.0 * rp_mx * sp_mx);
        let zp = (rp_mx * rp_mx - sp_mx * sp_mx + 1.0) / (2.0 * rp_mx);

        let bb: f64;
        if yy < -1.0 {
            bb = PI;
        } else if yy > 1.0 {
            bb = 0.0;
        } else {
            bb = yy.acos();
        }

        let cc: f64;
        if zp < -1.0 {
            cc = PI;
        } else if zp > 1.0 {
            cc = 0.0;
        } else {
            cc = zp.acos();
        }

        let obs = ((sp_mx * sp_mx * (bb - (2.0 * bb).sin() / 2.0) + (cc - (2.0 * cc).sin() / 2.0)) / PI) * 100.0;

        // ===================== Jenis Gerhana =====================
        let j_se: &str;

        if mag > 0.0 && mm > l2p.abs() {
            j_se = "GERHANA MATAHARI SEBAGIAN";
        } else if mag > 0.0 && mm < l2p.abs() && l2p < 0.0 {
            j_se = "GERHANA MATAHARI TOTAL";
        } else if mag > 0.0 && mm < l2p.abs() && l2p > 0.0 {
            j_se = "GERHANA MATAHARI CINCIN";
        } else {
            j_se = "TIDAK TERJADI GERHANA";
        }

        let mut mag3 = sp_mx;
        if j_se == "GERHANA MATAHARI SEBAGIAN" {
            mag3 = mag;
        }

        // // Hisab Kontak U2 dan U3
        // final double qq = (aMx * vMx - uMx * bMx) / (nn * l2p);
        // final double t2 = ((l2p / nn) * Math.sqrt(1 - qq * qq)).abs();
        // final double aU2 = aaMx - t2;
        // final double aU3 = aaMx + t2;
        // final double jdSolarU2 = Math.floor(jde2 + 0.5) - 0.5 + (aU2 / 24.0);
        // final double jdSolarU3 = Math.floor(jde2 + 0.5) - 0.5 + (aU3 / 24.0);

        // =====================
        // Hisab Kontak U2 dan U3
        // =====================

        let mut jd_solar_u2: Option<f64> = None;
        let mut jd_solar_u3: Option<f64> = None;

        if mm < l2p.abs() {
            let qq = (a_mx * v_mx - u_mx * b_mx) / (nn * l2p);

            let inside = 1.0 - qq * qq;

            if inside >= 0.0 {
                let t2 = ((l2p / nn) * inside.sqrt()).abs();

                let a_u2 = aa_mx - t2;
                let a_u3 = aa_mx + t2;

                jd_solar_u2 = Some((jde2 + 0.5).floor() - 0.5 + (a_u2 / 24.0));

                jd_solar_u3 = Some((jde2 + 0.5).floor() - 0.5 + (a_u3 / 24.0));
            }
        }

        // =======================
        // Hisab Kontak U1
        // =======================

        let t = 0.0;
        let mut t_u1: f64;

        let mut x_u1 = 0.0;
        let mut y_u1 = 0.0;
        let mut d_u1 = 0.0;
        let mut mu_u1 = 0.0;
        let mut l1_u1 = 0.0;
        let mut xp_u1 = 0.0;
        let mut yp_u1 = 0.0;
        let mut h_u1 = 0.0;
        let mut p_u1 = 0.0;
        let mut q_u1 = 0.0;
        let mut r_u1 = 0.0;
        let mut pr_u1 = 0.0;
        let mut qp_u1 = 0.0;
        let mut u_u1 = 0.0;
        let mut v_u1 = 0.0;
        let mut a_u1 = 0.0;
        let mut b_u1 = 0.0;
        let mut n_u1 = 0.0;
        let mut nn_u1 = 0.0;
        let mut l1p_u1 = 0.0;
        let mut mm_u1 = 0.0;
        let mut pp_u1 = 0.0;

        // CATATAN: iterasi U1/U4 dimulai dari t = 0 ± tau (bukan tMx ± tau) — dipertahankan sesuai Dart.
        t_u1 = t - tau;

        for _ in 0..5 {
            // CATATAN (port Java): `pi` lokal loop TS diganti nama `piL` (Java melarang shadowing variabel lokal `pi`).
            let pi_l = (0.99664719 * MF.rad(g_lat).tan()).atan();
            let s = 0.99664719 * pi_l.sin() + (elev / 6378140.0) * MF.rad(g_lat).sin();
            let c = pi_l.cos() + (elev / 6378140.0) * MF.rad(g_lat).cos();

            x_u1 =
                x[0] + x[1] * t_u1 + x[2] * t_u1 * t_u1 + x[3] * t_u1 * t_u1 * t_u1 + x[4] * t_u1 * t_u1 * t_u1 * t_u1;

            y_u1 =
                y[0] + y[1] * t_u1 + y[2] * t_u1 * t_u1 + y[3] * t_u1 * t_u1 * t_u1 + y[4] * t_u1 * t_u1 * t_u1 * t_u1;

            d_u1 =
                d[0] + d[1] * t_u1 + d[2] * t_u1 * t_u1 + d[3] * t_u1 * t_u1 * t_u1 + d[4] * t_u1 * t_u1 * t_u1 * t_u1;

            mu_u1 = mu[0]
                + mu[1] * t_u1
                + mu[2] * t_u1 * t_u1
                + mu[3] * t_u1 * t_u1 * t_u1
                + mu[4] * t_u1 * t_u1 * t_u1 * t_u1;

            l1_u1 = l1[0]
                + l1[1] * t_u1
                + l1[2] * t_u1 * t_u1
                + l1[3] * t_u1 * t_u1 * t_u1
                + l1[4] * t_u1 * t_u1 * t_u1 * t_u1;

            // l2U1 =
            //     l2[0] +
            //     l2[1] * tU1 +
            //     l2[2] * tU1 * tU1 +
            //     l2[3] * tU1 * tU1 * tU1 +
            //     l2[4] * tU1 * tU1 * tU1 * tU1;

            xp_u1 = x[1] + 2.0 * x[2] * t_u1 + 3.0 * x[3] * t_u1 * t_u1 + 4.0 * x[4] * t_u1 * t_u1 * t_u1;

            yp_u1 = y[1] + 2.0 * y[2] * t_u1 + 3.0 * y[3] * t_u1 * t_u1 + 4.0 * y[4] * t_u1 * t_u1 * t_u1;

            h_u1 = MF.rad(mu_u1 + g_lon - 0.00417807 * delta_t);
            p_u1 = c * h_u1.sin();
            q_u1 = s * MF.rad(d_u1).cos() - c * h_u1.cos() * MF.rad(d_u1).sin();
            r_u1 = s * MF.rad(d_u1).sin() + c * h_u1.cos() * MF.rad(d_u1).cos();

            pr_u1 = 0.01745329 * mu[1] * c * h_u1.cos();
            qp_u1 = 0.01745329 * (mu[1] * p_u1 * MF.rad(d_u1).sin() - r_u1 * d[1]);

            u_u1 = x_u1 - p_u1;
            v_u1 = y_u1 - q_u1;
            a_u1 = xp_u1 - pr_u1;
            b_u1 = yp_u1 - qp_u1;

            n_u1 = a_u1 * a_u1 + b_u1 * b_u1;
            nn_u1 = n_u1.sqrt();

            l1p_u1 = l1_u1 - r_u1 * tanf1;
            mm_u1 = (a_u1 * v_u1 - u_u1 * b_u1) / (nn_u1 * l1p_u1);
            pp_u1 = -(u_u1 * a_u1 + v_u1 * b_u1) / n_u1 - (l1p_u1 / nn_u1) * (1.0 - mm_u1 * mm_u1).sqrt();

            t_u1 += pp_u1;
        }

        // CATATAN: koreksi ppU1 terakhir sudah ditambahkan ke tU1 di dalam loop, lalu ditambahkan lagi di sini
        // CATATAN: (dihitung dua kali) — dipertahankan sesuai Dart. Sama untuk U4.
        let aa_u1 = t_u1 + pp_u1 - delta_t / 3600.0;
        //jdSolarU1 = jde2.floorToDouble() + 0.5 + ((t0 + aaU1) / 24.0);
        let jd_solar_u1 = (jde2 + 0.5).floor() - 0.5 + ((t0 + aa_u1) / 24.0);

        // =======================
        // Hisab Kontak U4
        // =======================
        let mut t_u4: f64;

        let mut x_u4 = 0.0;
        let mut y_u4 = 0.0;
        let mut d_u4 = 0.0;
        let mut mu_u4 = 0.0;
        let mut l1_u4 = 0.0;
        let mut xp_u4 = 0.0;
        let mut yp_u4 = 0.0;
        let mut h_u4 = 0.0;
        let mut p_u4 = 0.0;
        let mut q_u4 = 0.0;
        let mut r_u4 = 0.0;
        let mut pr_u4 = 0.0;
        let mut qp_u4 = 0.0;
        let mut u_u4 = 0.0;
        let mut v_u4 = 0.0;
        let mut a_u4 = 0.0;
        let mut b_u4 = 0.0;
        let mut n_u4 = 0.0;
        let mut nn_u4 = 0.0;
        let mut l1p_u4 = 0.0;
        let mut mm_u4 = 0.0;
        let mut pp_u4 = 0.0;

        t_u4 = t + tau;

        for _ in 0..5 {
            // CATATAN (port Java): `pi` lokal loop TS diganti nama `piL` (Java melarang shadowing variabel lokal `pi`).
            let pi_l = (0.99664719 * MF.rad(g_lat).tan()).atan();
            let s = 0.99664719 * pi_l.sin() + (elev / 6378140.0) * MF.rad(g_lat).sin();
            let c = pi_l.cos() + (elev / 6378140.0) * MF.rad(g_lat).cos();

            x_u4 =
                x[0] + x[1] * t_u4 + x[2] * t_u4 * t_u4 + x[3] * t_u4 * t_u4 * t_u4 + x[4] * t_u4 * t_u4 * t_u4 * t_u4;

            y_u4 =
                y[0] + y[1] * t_u4 + y[2] * t_u4 * t_u4 + y[3] * t_u4 * t_u4 * t_u4 + y[4] * t_u4 * t_u4 * t_u4 * t_u4;

            d_u4 =
                d[0] + d[1] * t_u4 + d[2] * t_u4 * t_u4 + d[3] * t_u4 * t_u4 * t_u4 + d[4] * t_u4 * t_u4 * t_u4 * t_u4;

            mu_u4 = mu[0]
                + mu[1] * t_u4
                + mu[2] * t_u4 * t_u4
                + mu[3] * t_u4 * t_u4 * t_u4
                + mu[4] * t_u4 * t_u4 * t_u4 * t_u4;

            l1_u4 = l1[0]
                + l1[1] * t_u4
                + l1[2] * t_u4 * t_u4
                + l1[3] * t_u4 * t_u4 * t_u4
                + l1[4] * t_u4 * t_u4 * t_u4 * t_u4;

            // l2U4 =
            //     l2[0] +
            //     l2[1] * tU4 +
            //     l2[2] * tU4 * tU4 +
            //     l2[3] * tU4 * tU4 * tU4 +
            //     l2[4] * tU4 * tU4 * tU4 * tU4;

            xp_u4 = x[1] + 2.0 * x[2] * t_u4 + 3.0 * x[3] * t_u4 * t_u4 + 4.0 * x[4] * t_u4 * t_u4 * t_u4;

            yp_u4 = y[1] + 2.0 * y[2] * t_u4 + 3.0 * y[3] * t_u4 * t_u4 + 4.0 * y[4] * t_u4 * t_u4 * t_u4;

            h_u4 = MF.rad(mu_u4 + g_lon - 0.00417807 * delta_t);
            p_u4 = c * h_u4.sin();
            q_u4 = s * MF.rad(d_u4).cos() - c * h_u4.cos() * MF.rad(d_u4).sin();
            r_u4 = s * MF.rad(d_u4).sin() + c * h_u4.cos() * MF.rad(d_u4).cos();

            pr_u4 = 0.01745329 * mu[1] * c * h_u4.cos();
            qp_u4 = 0.01745329 * (mu[1] * p_u4 * MF.rad(d_u4).sin() - r_u4 * d[1]);

            u_u4 = x_u4 - p_u4;
            v_u4 = y_u4 - q_u4;
            a_u4 = xp_u4 - pr_u4;
            b_u4 = yp_u4 - qp_u4;

            n_u4 = a_u4 * a_u4 + b_u4 * b_u4;
            nn_u4 = n_u4.sqrt();
            l1p_u4 = l1_u4 - r_u4 * tanf1;
            mm_u4 = (a_u4 * v_u4 - u_u4 * b_u4) / (nn_u4 * l1p_u4);

            pp_u4 = -(u_u4 * a_u4 + v_u4 * b_u4) / n_u4 + (l1p_u4 / nn_u4) * (1.0 - mm_u4 * mm_u4).sqrt();

            t_u4 += pp_u4;
        }

        let aa_u4 = t_u4 + pp_u4 - delta_t / 3600.0;
        let jd_solar_u4 = (jde2 + 0.5).floor() - 0.5 + ((t0 + aa_u4) / 24.0);

        let dur_g = (jd_solar_u4 - jd_solar_u1) * 24.0;

        let mut dur_t: Option<f64> = None;
        if let (Some(jd_solar_u2), Some(jd_solar_u3)) = (jd_solar_u2, jd_solar_u3) {
            dur_t = Some((jd_solar_u3 - jd_solar_u2) * 24.0);
        }

        //double durT = (jdSolarU3 - jdSolarU2) * 24.0;

        // Hisab Azimuth tiap kontak
        let azm_u1 = self.sn.sun_topocentric_azimuth(jd_solar_u1, 0.0, g_lon, g_lat, elev);

        let mut azm_u2: Option<f64> = None;
        if let Some(jd_solar_u2) = jd_solar_u2 {
            azm_u2 = Some(self.sn.sun_topocentric_azimuth(jd_solar_u2, 0.0, g_lon, g_lat, elev));
        }

        let azm_mx = self.sn.sun_topocentric_azimuth(jd_solar_mx, 0.0, g_lon, g_lat, elev);

        let mut azm_u3: Option<f64> = None;
        if let Some(jd_solar_u3) = jd_solar_u3 {
            azm_u3 = Some(self.sn.sun_topocentric_azimuth(jd_solar_u3, 0.0, g_lon, g_lat, elev));
        }

        let azm_u4 = self.sn.sun_topocentric_azimuth(jd_solar_u4, 0.0, g_lon, g_lat, elev);

        // Hisab Altitude tiap kontak
        let alt_u1 = self.sn.sun_topocentric_altitude(jd_solar_u1, 0.0, g_lon, g_lat, elev, pres, temp, "htc");

        let mut alt_u2: Option<f64> = None;
        if let Some(jd_solar_u2) = jd_solar_u2 {
            alt_u2 = Some(self.sn.sun_topocentric_altitude(jd_solar_u2, 0.0, g_lon, g_lat, elev, pres, temp, "htc"));
        }

        let alt_mx = self.sn.sun_topocentric_altitude(jd_solar_mx, 0.0, g_lon, g_lat, elev, pres, temp, "htc");

        let mut alt_u3: Option<f64> = None;
        if let Some(jd_solar_u3) = jd_solar_u3 {
            alt_u3 = Some(self.sn.sun_topocentric_altitude(jd_solar_u3, 0.0, g_lon, g_lat, elev, pres, temp, "htc"));
        }

        let alt_u4 = self.sn.sun_topocentric_altitude(jd_solar_u4, 0.0, g_lon, g_lat, elev, pres, temp, "htc");

        // ================== Data matahari saat maximum=====================
        let ra_s = self.sn.sun_geocentric_right_ascension(jd_solar_mx, 0.0);
        let dc_s = self.sn.sun_geocentric_declination(jd_solar_mx, 0.0);
        let sd_s = self.sn.sun_geocentric_semidiameter(jd_solar_mx, 0.0);
        let hp_s = self.sn.sun_equatorial_horizontal_parallax(jd_solar_mx, 0.0);

        // ================== Data bulan saat maximum=====================
        let ra_m = self.mo.moon_geocentric_right_ascension(jd_solar_mx, 0.0);
        let dc_m = self.mo.moon_geocentric_declination(jd_solar_mx, 0.0);
        let sd_m = self.mo.moon_geocentric_semidiameter(jd_solar_mx, 0.0);
        let hp_m = self.mo.moon_equatorial_horizontal_parallax(jd_solar_mx, 0.0);

        // Hitung deltaT dalam hari untuk konversi TD -> UT
        let mut delta_t_days_base = 0.0;
        if let Some(dt) = bessel.delta_t {
            delta_t_days_base = dt;
        }
        let delta_t_days = delta_t_days_base / 86400.0;

        let mut u2_td: Option<f64> = None;
        let mut u3_td: Option<f64> = None;
        if let Some(jd_solar_u2) = jd_solar_u2 {
            u2_td = Some(jd_solar_u2 + delta_t_days);
        }
        if let Some(jd_solar_u3) = jd_solar_u3 {
            u3_td = Some(jd_solar_u3 + delta_t_days);
        }

        Some(SolarEclipseLocalResult {
            ada: true,
            keterangan: "Ada gerhana".into(),
            besselian: Some(bessel),

            // === WAKTU TD (UT + deltaT) ===
            u1_td: Some(jd_solar_u1 + delta_t_days), // ✅ UT + deltaT = TD
            u2_td,
            mx_td: Some(jd_solar_mx + delta_t_days),
            u3_td,
            u4_td: Some(jd_solar_u4 + delta_t_days),

            // === WAKTU UT (sudah terkoreksi deltaT) ===
            u1_ut: Some(jd_solar_u1),
            u2_ut: jd_solar_u2,
            mx_ut: Some(jd_solar_mx),
            u3_ut: jd_solar_u3,
            u4_ut: Some(jd_solar_u4),

            // === ALTITUDE & AZIMUTH ===
            alt_u1: Some(alt_u1),
            alt_u2,
            alt_mx: Some(alt_mx),
            alt_u3,
            alt_u4: Some(alt_u4),
            azm_u1: Some(azm_u1),
            azm_u2,
            azm_mx: Some(azm_mx),
            azm_u3,
            azm_u4: Some(azm_u4),

            // === EPHEMERIS (DIPISAH) ===
            sun_ephemeris: Some(EclipseEphemerisBody {
                ra: Some(ra_s / 15.0),
                dec: Some(dc_s),
                sd: Some(sd_s),
                hp: Some(hp_s),
            }),
            moon_ephemeris: Some(EclipseEphemerisBody {
                ra: Some(ra_m / 15.0),
                dec: Some(dc_m),
                sd: Some(sd_m),
                hp: Some(hp_m),
            }),

            // === PARAMETER ===
            magnitude: Some(mag3),
            obscuration: Some(obs),
            jenis: j_se.into(),
            durasi_gerhana: Some(dur_g),
            durasi_totalitas: dur_t,
        })
    }
}
