use crate::dart::dart_round;
use crate::{
    DynamicalTime, EclipseEphemerisBody, LunarBesselianResult, LunarEclipseGlobalResult, LunarEclipseGlobalSummary,
    LunarEclipseLocalResult, LunarEclipseLocalSummary, MathFunction, MoonFunction, SunFunction, TimeScale,
};

/// Hisab gerhana Bulan dengan elemen Besselian (port `LunarEclipseService` Dart).
///
/// `Default` menghasilkan nilai siap pakai. `SunFunction` dan `MoonFunction` di dalamnya bercache (cache disimpan
/// per nilai), sehingga method memakai `&mut self`.
///
/// ```
/// use persis_times::LunarEclipseService;
/// let mut svc = LunarEclipseService::default();
/// let g = svc.lunar_eclipse_global(9, 1446).expect("gerhana 14 Maret 2025");
/// assert_eq!(g.jenis, "GERHANA BULAN TOTAL");
/// assert!((g.mx.unwrap() - 2460748.7908).abs() < 1e-3);
/// ```
#[derive(Debug, Default, Clone)]
pub struct LunarEclipseService {
    sn: SunFunction,
    mo: MoonFunction,
}

/// Hasil iterasi tengah gerhana yang identik di Dart `lunarEclipseLocal` & `lunarEclipseGlobal`.
struct LunarEclipseContacts {
    p1: Option<f64>,
    u1: Option<f64>,
    u2: Option<f64>,
    mx: f64,
    u3: Option<f64>,
    u4: Option<f64>,
    p4: Option<f64>,
    dur_p: Option<f64>,
    dur_u: Option<f64>,
    dur_t: Option<f64>,
    mag_pen: f64,
    mag_umb: Option<f64>,
    rad_pen: f64,
    rad_umb: Option<f64>,
    has_umbral: bool,
    has_total: bool,
}

impl LunarEclipseService {
    /// Elemen Besselian gerhana Bulan untuk bulan Hijriah `bln_h`/`thn_h`; `None` bila tidak ada.
    pub fn l_besselian(&mut self, bln_h: i32, thn_h: i32) -> Option<LunarBesselianResult> {
        let mf = MathFunction;
        let sn = &mut self.sn;
        let mo = &mut self.mo;

        let jd_eclipse1 = mo.jde_eclipse_modified(bln_h, thn_h, 2);
        if jd_eclipse1 <= 0.0 {
            return None;
        }

        let jd_eclipse2 = mf.floor(jd_eclipse1) + dart_round((jd_eclipse1 - mf.floor(jd_eclipse1)) * 24.0) / 24.0;

        let t0 = mf.modulo(dart_round(((jd_eclipse2 + 0.5) - mf.floor(jd_eclipse2 + 0.5)) * 24.0), 24.0);

        let d_t = DynamicalTime.delta_t(jd_eclipse2);

        // ---------------- Data Matahari ----------------
        let a_rs_m2 = sn.sun_geocentric_right_ascension(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let a_rs_m1 = sn.sun_geocentric_right_ascension(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let a_rs00 = sn.sun_geocentric_right_ascension(jd_eclipse2, 0.0);
        let a_rs_p1 = sn.sun_geocentric_right_ascension(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let a_rs_p2 = sn.sun_geocentric_right_ascension(jd_eclipse2 + 2.0 / 24.0, 0.0);

        let ds_m2 = sn.sun_geocentric_declination(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let ds_m1 = sn.sun_geocentric_declination(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let ds00 = sn.sun_geocentric_declination(jd_eclipse2, 0.0);
        let ds_p1 = sn.sun_geocentric_declination(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let ds_p2 = sn.sun_geocentric_declination(jd_eclipse2 + 2.0 / 24.0, 0.0);

        let ss_m2 = sn.sun_geocentric_semidiameter(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let ss_m1 = sn.sun_geocentric_semidiameter(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let ss00 = sn.sun_geocentric_semidiameter(jd_eclipse2, 0.0);
        let ss_p1 = sn.sun_geocentric_semidiameter(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let ss_p2 = sn.sun_geocentric_semidiameter(jd_eclipse2 + 2.0 / 24.0, 0.0);

        let hps_m2 = sn.sun_equatorial_horizontal_parallax(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let hps_m1 = sn.sun_equatorial_horizontal_parallax(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let hps00 = sn.sun_equatorial_horizontal_parallax(jd_eclipse2, 0.0);
        let hps_p1 = sn.sun_equatorial_horizontal_parallax(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let hps_p2 = sn.sun_equatorial_horizontal_parallax(jd_eclipse2 + 2.0 / 24.0, 0.0);

        // ---------------- Data Bulan ----------------
        let a_rm_m2 = mo.moon_geocentric_right_ascension(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let a_rm_m1 = mo.moon_geocentric_right_ascension(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let a_rm00 = mo.moon_geocentric_right_ascension(jd_eclipse2, 0.0);
        let a_rm_p1 = mo.moon_geocentric_right_ascension(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let a_rm_p2 = mo.moon_geocentric_right_ascension(jd_eclipse2 + 2.0 / 24.0, 0.0);

        let dm_m2 = mo.moon_geocentric_declination(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let dm_m1 = mo.moon_geocentric_declination(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let dm00 = mo.moon_geocentric_declination(jd_eclipse2, 0.0);
        let dm_p1 = mo.moon_geocentric_declination(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let dm_p2 = mo.moon_geocentric_declination(jd_eclipse2 + 2.0 / 24.0, 0.0);

        let sm_m2 = mo.moon_geocentric_semidiameter(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let sm_m1 = mo.moon_geocentric_semidiameter(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let sm00 = mo.moon_geocentric_semidiameter(jd_eclipse2, 0.0);
        let sm_p1 = mo.moon_geocentric_semidiameter(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let sm_p2 = mo.moon_geocentric_semidiameter(jd_eclipse2 + 2.0 / 24.0, 0.0);

        let mu_m2 = mo.moon_geocentric_greenwich_hour_angle(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let mu_m1 = mo.moon_geocentric_greenwich_hour_angle(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let mu00 = mo.moon_geocentric_greenwich_hour_angle(jd_eclipse2, 0.0);
        let mu_p1 = mo.moon_geocentric_greenwich_hour_angle(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let mu_p2 = mo.moon_geocentric_greenwich_hour_angle(jd_eclipse2 + 2.0 / 24.0, 0.0);

        let hpm_m2 = mo.moon_equatorial_horizontal_parallax(jd_eclipse2 - 2.0 / 24.0, 0.0);
        let hpm_m1 = mo.moon_equatorial_horizontal_parallax(jd_eclipse2 - 1.0 / 24.0, 0.0);
        let hpm00 = mo.moon_equatorial_horizontal_parallax(jd_eclipse2, 0.0);
        let hpm_p1 = mo.moon_equatorial_horizontal_parallax(jd_eclipse2 + 1.0 / 24.0, 0.0);
        let hpm_p2 = mo.moon_equatorial_horizontal_parallax(jd_eclipse2 + 2.0 / 24.0, 0.0);

        // -----Transformasi Equatorial ke Rektangular/Kartesius 3d: (x,y,z)-----
        let a_m2 = mf.modulo(a_rs_m2 + 180.0, 360.0);
        let a_m1 = mf.modulo(a_rs_m1 + 180.0, 360.0);
        let a00 = mf.modulo(a_rs00 + 180.0, 360.0);
        let a_p1 = mf.modulo(a_rs_p1 + 180.0, 360.0);
        let a_p2 = mf.modulo(a_rs_p2 + 180.0, 360.0);

        let d_m2 = -ds_m2;
        let d_m1 = -ds_m1;
        let d00 = -ds00;
        let d_p1 = -ds_p1;
        let d_p2 = -ds_p2;

        let e_m2 = Self::e(a_rm_m2, a_m2, d_m2);
        let e_m1 = Self::e(a_rm_m1, a_m1, d_m1);
        let e00 = Self::e(a_rm00, a00, d00);
        let e_p1 = Self::e(a_rm_p1, a_p1, d_p1);
        let e_p2 = Self::e(a_rm_p2, a_p2, d_p2);

        let f1_m2 = Self::f1(hpm_m2, hps_m2, ss_m2);
        let f1_m1 = Self::f1(hpm_m1, hps_m1, ss_m1);
        let f100 = Self::f1(hpm00, hps00, ss00);
        let f1_p1 = Self::f1(hpm_p1, hps_p1, ss_p1);
        let f1_p2 = Self::f1(hpm_p2, hps_p2, ss_p2);

        let f2_m2 = Self::f2(hpm_m2, hps_m2, ss_m2);
        let f2_m1 = Self::f2(hpm_m1, hps_m1, ss_m1);
        let f200 = Self::f2(hpm00, hps00, ss00);
        let f2_p1 = Self::f2(hpm_p1, hps_p1, ss_p1);
        let f2_p2 = Self::f2(hpm_p2, hps_p2, ss_p2);

        let x_m2 = Self::x(a_rm_m2, a_m2, dm_m2);
        let x_m1 = Self::x(a_rm_m1, a_m1, dm_m1);
        let x00 = Self::x(a_rm00, a00, dm00);
        let x_p1 = Self::x(a_rm_p1, a_p1, dm_p1);
        let x_p2 = Self::x(a_rm_p2, a_p2, dm_p2);

        let y_m2 = Self::y(dm_m2, d_m2, e_m2);
        let y_m1 = Self::y(dm_m1, d_m1, e_m1);
        let y00 = Self::y(dm00, d00, e00);
        let y_p1 = Self::y(dm_p1, d_p1, e_p1);
        let y_p2 = Self::y(dm_p2, d_p2, e_p2);

        Some(LunarBesselianResult {
            jde: jd_eclipse2,
            delta_t: d_t,
            t0,
            x: Self::i5(x_m2, x_m1, x00, x_p1, x_p2),
            y: Self::i5(y_m2, y_m1, y00, y_p1, y_p2),
            d: Self::i5(d_m2, d_m1, d00, d_p1, d_p2),
            f1: Self::i5(f1_m2, f1_m1, f100, f1_p1, f1_p2),
            f2: Self::i5(f2_m2, f2_m1, f200, f2_p1, f2_p2),
            sm: Self::i5(sm_m2, sm_m1, sm00, sm_p1, sm_p2),
            mu: Self::i5(mu_m2, mu_m1, mu00, mu_p1, mu_p2),
            hp: Self::i5(hpm_m2, hpm_m1, hpm00, hpm_p1, hpm_p2),
            dm: Self::i5(dm_m2, dm_m1, dm00, dm_p1, dm_p2),
        })
    }

    // Fungsi bantu l_besselian (closure lokal di TS).

    fn e(a_rm: f64, a: f64, d: f64) -> f64 {
        let mf = MathFunction;
        0.25 * (a_rm - a) * mf.rad(2.0 * d).sin() * mf.rad(a_rm - a).sin()
    }

    fn f1(hpm: f64, hps: f64, ss: f64) -> f64 {
        1.01 * hpm + hps + ss
    }

    fn f2(hpm: f64, hps: f64, ss: f64) -> f64 {
        1.01 * hpm + hps - ss
    }

    fn x(a_rm: f64, a: f64, dm: f64) -> f64 {
        (a_rm - a) * MathFunction.rad(dm).cos()
    }

    fn y(dm: f64, d: f64, e: f64) -> f64 {
        dm - d + e
    }

    fn i5(m2: f64, m1: f64, z0: f64, p1: f64, p2: f64) -> Vec<f64> {
        let mf = MathFunction;
        vec![
            mf.interp5(m2, m1, z0, p1, p2, 0),
            mf.interp5(m2, m1, z0, p1, p2, 1),
            mf.interp5(m2, m1, z0, p1, p2, 2),
            mf.interp5(m2, m1, z0, p1, p2, 3),
            mf.interp5(m2, m1, z0, p1, p2, 4),
        ]
    }

    /// Bagian "ITERASI TENGAH GERHANA" s.d. "MAGNITUDE" yang identik (baris per baris) di Dart
    /// `lunarEclipseLocal` & `lunarEclipseGlobal`; `None` bila tidak ada gerhana.
    fn contacts(bessel: &LunarBesselianResult) -> Option<LunarEclipseContacts> {
        let mf = MathFunction;

        let dt = bessel.delta_t;
        let jd_e2 = bessel.jde;
        let t0 = bessel.t0;

        let x = &bessel.x;
        let y = &bessel.y;
        let f1c = &bessel.f1;
        let f2c = &bessel.f2;
        let smc = &bessel.sm;

        let mut t = 0.0;
        let mut tx = 0.0;

        // TS memakai `number | null` (selalu terisi karena loop berjalan 3 kali).
        let mut x_val = 0.0;
        let mut y_val = 0.0;
        let mut x_der = 0.0;
        let mut y_der = 0.0;
        let mut f1 = 0.0;
        let mut f2 = 0.0;
        let mut sm = 0.0;

        // =====================================
        // ITERASI TENGAH GERHANA
        // =====================================

        for _ in 0..3 {
            t += tx;

            let t2 = t * t;
            let t3 = t2 * t;
            let t4 = t2 * t2;

            x_val = x[0] + x[1] * t + x[2] * t2 + x[3] * t3 + x[4] * t4;
            y_val = y[0] + y[1] * t + y[2] * t2 + y[3] * t3 + y[4] * t4;

            x_der = x[1] + 2.0 * x[2] * t + 3.0 * x[3] * t2 + 4.0 * x[4] * t3;
            y_der = y[1] + 2.0 * y[2] * t + 3.0 * y[3] * t2 + 4.0 * y[4] * t3;

            f1 = f1c[0] + f1c[1] * t + f1c[2] * t2 + f1c[3] * t3 + f1c[4] * t4;
            f2 = f2c[0] + f2c[1] * t + f2c[2] * t2 + f2c[3] * t3 + f2c[4] * t4;
            sm = smc[0] + smc[1] * t + smc[2] * t2 + smc[3] * t3 + smc[4] * t4;

            let n2 = x_der * x_der + y_der * y_der;
            if n2 == 0.0 {
                return None;
            }

            tx = -(x_val * x_der + y_val * y_der) / n2;
        }

        let n = (x_der * x_der + y_der * y_der).sqrt();
        if n == 0.0 {
            return None;
        }

        let d = (x_val * x_val + y_val * y_val).sqrt();

        let l1 = f1 + sm;
        let l2 = f2 + sm;
        let l3 = f2 - sm;

        let test_p = l1 * l1 - d * d;
        if test_p <= 0.0 {
            return None;
        }

        let test_u = l2 * l2 - d * d;
        let test_t = l3 * l3 - d * d;

        let has_umbral = test_u > 0.0;
        let has_total = test_t > 0.0;

        let tm1 = (test_p > 0.0).then(|| test_p.sqrt() / n);
        let tm2 = has_umbral.then(|| test_u.sqrt() / n);
        let tm3 = has_total.then(|| test_t.sqrt() / n);

        // =====================================
        // KONVERSI JD
        // =====================================

        let jd_base = mf.floor(jd_e2 + 0.5) - 0.5;
        let mx = jd_base + (t0 + t) / 24.0 - dt / 86400.0;

        let p1 = tm1.map(|tm| jd_base + (t0 + t - tm) / 24.0 - dt / 86400.0);
        let p4 = tm1.map(|tm| jd_base + (t0 + t + tm) / 24.0 - dt / 86400.0);

        let u1 = tm2.map(|tm| jd_base + (t0 + t - tm) / 24.0 - dt / 86400.0);
        let u4 = tm2.map(|tm| jd_base + (t0 + t + tm) / 24.0 - dt / 86400.0);

        let u2 = tm3.map(|tm| jd_base + (t0 + t - tm) / 24.0 - dt / 86400.0);
        let u3 = tm3.map(|tm| jd_base + (t0 + t + tm) / 24.0 - dt / 86400.0);

        // =====================================
        // DURASI
        // =====================================

        let dur_p = tm1.map(|tm| 2.0 * tm);
        let dur_u = tm2.map(|tm| 2.0 * tm);
        let dur_t = tm3.map(|tm| 2.0 * tm);

        // =====================================
        // MAGNITUDE
        // =====================================

        let mag_pen = (l1 - d) / (2.0 * sm);
        let mag_umb = has_umbral.then(|| (l2 - d) / (2.0 * sm));

        let rad_pen = l1 - sm;
        let rad_umb = has_umbral.then_some(l2 - sm);

        Some(LunarEclipseContacts {
            p1,
            u1,
            u2,
            mx,
            u3,
            u4,
            p4,
            dur_p,
            dur_u,
            dur_t,
            mag_pen,
            mag_umb,
            rad_pen,
            rad_umb,
            has_umbral,
            has_total,
        })
    }

    fn jenis(c: &LunarEclipseContacts) -> String {
        if c.has_total {
            "GERHANA BULAN TOTAL".to_string()
        } else if c.has_umbral {
            "GERHANA BULAN SEBAGIAN".to_string()
        } else {
            "GERHANA BULAN PENUMBRAL".to_string()
        }
    }

    /// Gerhana Bulan untuk lokasi pengamat (kontak, azimut & altitude Bulan toposentrik); `None` bila tidak ada.
    /// `pres` mbar, `temp` °C.
    ///
    /// CATATAN: `tm_zn` tidak dipakai di Dart, dan `ada` selalu `true` walaupun Bulan di bawah ufuk.
    #[allow(clippy::too_many_arguments)]
    pub fn lunar_eclipse_local(
        &mut self,
        bln_h: i32,
        thn_h: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        tm_zn: f64,
    ) -> Option<LunarEclipseLocalResult> {
        let _ = tm_zn;
        let bessel = self.l_besselian(bln_h, thn_h)?;
        if !bessel.is_valid() {
            return None;
        }

        let dt = bessel.delta_t;

        let c = Self::contacts(&bessel)?;

        let jenis = Self::jenis(&c);

        // Dart membuat instance lokal baru (menutupi field kelas).
        let mut mo = MoonFunction::default();
        let mut sn = SunFunction::default();
        let mo = &mut mo;

        // =====================================
        // AZIMUTH & ALTITUDE (pakai pres & temp)
        // =====================================

        let azm_p1 = Self::az(mo, c.p1, dt, g_lon, g_lat, elev);
        let azm_u1 = Self::az(mo, c.u1, dt, g_lon, g_lat, elev);
        let azm_u2 = Self::az(mo, c.u2, dt, g_lon, g_lat, elev);
        let azm_max = Self::az(mo, Some(c.mx), dt, g_lon, g_lat, elev);
        let azm_u3 = Self::az(mo, c.u3, dt, g_lon, g_lat, elev);
        let azm_u4 = Self::az(mo, c.u4, dt, g_lon, g_lat, elev);
        let azm_p4 = Self::az(mo, c.p4, dt, g_lon, g_lat, elev);

        let alt_p1 = Self::alt(mo, c.p1, dt, g_lon, g_lat, elev, pres, temp);
        let alt_u1 = Self::alt(mo, c.u1, dt, g_lon, g_lat, elev, pres, temp);
        let alt_u2 = Self::alt(mo, c.u2, dt, g_lon, g_lat, elev, pres, temp);
        let alt_max = Self::alt(mo, Some(c.mx), dt, g_lon, g_lat, elev, pres, temp);
        let alt_u3 = Self::alt(mo, c.u3, dt, g_lon, g_lat, elev, pres, temp);
        let alt_u4 = Self::alt(mo, c.u4, dt, g_lon, g_lat, elev, pres, temp);
        let alt_p4 = Self::alt(mo, c.p4, dt, g_lon, g_lat, elev, pres, temp);

        // =====================================
        // DATA EPHEMERIS SAAT PUNCAK
        // =====================================

        let (sun_data, moon_data) = Self::ephemeris_at_max(c.mx, &mut sn, mo);

        // =====================================
        // RETURN
        // =====================================

        Some(LunarEclipseLocalResult {
            is_valid: true,
            ada: true,
            p1: c.p1,
            u1: c.u1,
            u2: c.u2,
            mx: Some(c.mx),
            u3: c.u3,
            u4: c.u4,
            p4: c.p4,
            azm_p1,
            azm_u1,
            azm_u2,
            azm_mx: azm_max,
            azm_u3,
            azm_u4,
            azm_p4,
            alt_p1,
            alt_u1,
            alt_u2,
            alt_mx: alt_max,
            alt_u3,
            alt_u4,
            alt_p4,
            durasi_penumbral: c.dur_p,
            durasi_umbral: c.dur_u,
            durasi_total: c.dur_t,
            magnitude_penumbral: Some(c.mag_pen),
            magnitude_umbral: c.mag_umb,
            radius_penumbral: Some(c.rad_pen),
            radius_umbral: c.rad_umb,
            delta_t: Some(dt),
            besselian: Some(bessel),
            sun: sun_data,
            moon: moon_data,
            jenis,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn alt(
        mo: &mut MoonFunction,
        jd: Option<f64>,
        dt: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        pres: f64,
        temp: f64,
    ) -> Option<f64> {
        let jd = jd?;
        Some(mo.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htoc"))
    }

    fn az(mo: &mut MoonFunction, jd: Option<f64>, dt: f64, g_lon: f64, g_lat: f64, elev: f64) -> Option<f64> {
        let jd = jd?;
        Some(mo.moon_topocentric_azimuth(jd, dt, g_lon, g_lat, elev))
    }

    /// Gerhana Bulan global (geosentrik) untuk bulan Hijriah `bln_h`/`thn_h`; `None` bila tidak ada.
    pub fn lunar_eclipse_global(&mut self, bln_h: i32, thn_h: i32) -> Option<LunarEclipseGlobalResult> {
        let bessel = self.l_besselian(bln_h, thn_h)?;
        if !bessel.is_valid() {
            return None;
        }

        let c = Self::contacts(&bessel)?;

        let jenis = Self::jenis(&c);

        // =====================================
        // DATA EPHEMERIS SAAT PUNCAK
        // =====================================

        let (sun_data, moon_data) = Self::ephemeris_at_max(c.mx, &mut self.sn, &mut self.mo);

        // =====================================
        // RETURN
        // =====================================

        Some(LunarEclipseGlobalResult {
            is_valid: true,
            p1: c.p1,
            u1: c.u1,
            u2: c.u2,
            mx: Some(c.mx),
            u3: c.u3,
            u4: c.u4,
            p4: c.p4,
            durasi_penumbral: c.dur_p,
            durasi_umbral: c.dur_u,
            durasi_total: c.dur_t,
            magnitude_penumbral: Some(c.mag_pen),
            magnitude_umbral: c.mag_umb,
            radius_penumbral: Some(c.rad_pen),
            radius_umbral: c.rad_umb,
            besselian: Some(bessel),
            sun: sun_data,
            moon: moon_data,
            jenis,
        })
    }

    // HISAB GERHANA BULAN GLOBAL PER RENTANG TAHUN

    /// Daftar gerhana Bulan global untuk tahun Hijriah `tahun_awal_h..=tahun_akhir_h` (inklusif).
    pub fn lunar_eclipse_global_range_hijri(
        &mut self,
        tahun_awal_h: i32,
        tahun_akhir_h: i32,
    ) -> Vec<LunarEclipseGlobalSummary> {
        let mut hasil = Vec::new();

        for thn in tahun_awal_h..=tahun_akhir_h {
            for bln in 1..=12 {
                let Some(eclipse) = self.lunar_eclipse_global(bln, thn) else {
                    continue;
                };
                if !eclipse.is_valid {
                    continue;
                }

                hasil.push(LunarEclipseGlobalSummary {
                    tahun_hijri: thn,
                    bulan_hijri: bln,
                    p1: eclipse.p1,
                    u1: eclipse.u1,
                    u2: eclipse.u2,
                    mx: eclipse.mx,
                    u3: eclipse.u3,
                    u4: eclipse.u4,
                    p4: eclipse.p4,
                    durasi_penumbral: eclipse.durasi_penumbral,
                    durasi_umbral: eclipse.durasi_umbral,
                    durasi_total: eclipse.durasi_total,
                    besselian: eclipse.besselian,
                    sun: eclipse.sun,
                    moon: eclipse.moon,
                    jenis: eclipse.jenis,
                });
            }
        }

        hasil
    }

    // GERHANA BULAN LOKAL PER RENTANG TAHUN

    /// Daftar gerhana Bulan lokal untuk tahun Hijriah `tahun_awal_h..=tahun_akhir_h` (inklusif). Kontak dikonversi
    /// sesuai `time_scale`; azimut/altitude tidak ikut dikonversi.
    #[allow(clippy::too_many_arguments)]
    pub fn lunar_eclipse_local_range_hijri(
        &mut self,
        tahun_awal_h: i32,
        tahun_akhir_h: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        tm_zn: f64,
        time_scale: TimeScale,
    ) -> Vec<LunarEclipseLocalSummary> {
        let mut hasil = Vec::new();

        for thn in tahun_awal_h..=tahun_akhir_h {
            for bln in 1..=12 {
                let Some(eclipse) = self.lunar_eclipse_local(bln, thn, g_lon, g_lat, elev, pres, temp, tm_zn) else {
                    continue;
                };
                if !eclipse.ada {
                    continue;
                }

                // ============================
                // Tentukan JD sesuai TimeScale
                // ============================
                // CATATAN: nilai kontak dari lunar_eclipse_local sudah dikurangi ΔT (UT), tetapi Dart
                // menganggapnya TD sehingga jdUT mengurangi ΔT sekali lagi. Dipertahankan demi paritas.
                let p1 = Self::convert(eclipse.p1, &eclipse, time_scale);
                let u1 = Self::convert(eclipse.u1, &eclipse, time_scale);
                let u2 = Self::convert(eclipse.u2, &eclipse, time_scale);
                let mx = Self::convert(eclipse.mx, &eclipse, time_scale);
                let u3 = Self::convert(eclipse.u3, &eclipse, time_scale);
                let u4 = Self::convert(eclipse.u4, &eclipse, time_scale);
                let p4 = Self::convert(eclipse.p4, &eclipse, time_scale);

                hasil.push(LunarEclipseLocalSummary {
                    tahun_hijri: thn,
                    bulan_hijri: bln,
                    // Kontak (JD) - sudah dikonversi TimeScale
                    p1,
                    u1,
                    u2,
                    mx,
                    u3,
                    u4,
                    p4,
                    // Altitude (nilai sebenarnya, TIDAK ikut TimeScale)
                    alt_p1: eclipse.alt_p1,
                    alt_u1: eclipse.alt_u1,
                    alt_u2: eclipse.alt_u2,
                    alt_mx: eclipse.alt_mx,
                    alt_u3: eclipse.alt_u3,
                    alt_u4: eclipse.alt_u4,
                    alt_p4: eclipse.alt_p4,
                    // Azimuth (nilai sebenarnya, TIDAK ikut TimeScale)
                    azm_p1: eclipse.azm_p1,
                    azm_u1: eclipse.azm_u1,
                    azm_u2: eclipse.azm_u2,
                    azm_mx: eclipse.azm_mx,
                    azm_u3: eclipse.azm_u3,
                    azm_u4: eclipse.azm_u4,
                    azm_p4: eclipse.azm_p4,
                    // Durasi
                    durasi_penumbral: eclipse.durasi_penumbral,
                    durasi_umbral: eclipse.durasi_umbral,
                    durasi_total: eclipse.durasi_total,
                    // Magnitudo
                    magnitude_penumbral: eclipse.magnitude_penumbral,
                    magnitude_umbral: eclipse.magnitude_umbral,
                    // Radius
                    radius_penumbral: eclipse.radius_penumbral,
                    radius_umbral: eclipse.radius_umbral,
                    // Delta T
                    delta_t: eclipse.delta_t,
                    // Elemen Besselian
                    besselian: eclipse.besselian,
                    // Ephemeris saat puncak
                    sun_data: eclipse.sun,
                    moon_data: eclipse.moon,
                    // Jenis gerhana
                    jenis: eclipse.jenis,
                });
            }
        }
        hasil
    }

    fn convert(jd: Option<f64>, eclipse: &LunarEclipseLocalResult, time_scale: TimeScale) -> Option<f64> {
        let jd = jd?;
        if time_scale == TimeScale::JdUt {
            let dt = eclipse.delta_t.unwrap_or(0.0);
            return Some(jd - dt / 86400.0);
        }
        Some(jd) // sudah TD
    }

    /// `None` bila NaN atau tidak berhingga.
    fn safe(v: f64) -> Option<f64> {
        if v.is_nan() || !v.is_finite() { None } else { Some(v) }
    }

    /// Bagian "DATA EPHEMERIS SAAT PUNCAK" yang identik di Dart `lunarEclipseLocal` & `lunarEclipseGlobal`.
    /// Mengembalikan data Matahari & Bulan (ra dalam jam).
    fn ephemeris_at_max(
        mx: f64,
        sn: &mut SunFunction,
        mo: &mut MoonFunction,
    ) -> (Option<EclipseEphemerisBody>, Option<EclipseEphemerisBody>) {
        if !mx.is_finite() {
            return (None, None);
        }
        let ra_s = Self::safe(sn.sun_geocentric_right_ascension(mx, 0.0));
        let dc_s = Self::safe(sn.sun_geocentric_declination(mx, 0.0));
        let sd_s = Self::safe(sn.sun_geocentric_semidiameter(mx, 0.0));
        let hp_s = Self::safe(sn.sun_equatorial_horizontal_parallax(mx, 0.0));

        let ra_m = Self::safe(mo.moon_geocentric_right_ascension(mx, 0.0));
        let dc_m = Self::safe(mo.moon_geocentric_declination(mx, 0.0));
        let sd_m = Self::safe(mo.moon_geocentric_semidiameter(mx, 0.0));
        let hp_m = Self::safe(mo.moon_equatorial_horizontal_parallax(mx, 0.0));

        let sun_data = EclipseEphemerisBody {
            ra: ra_s.map(|ra| ra / 15.0), // konversi ke jam
            dec: dc_s,
            sd: sd_s,
            hp: hp_s,
        };

        let moon_data = EclipseEphemerisBody {
            ra: ra_m.map(|ra| ra / 15.0), // konversi ke jam
            dec: dc_m,
            sd: sd_m,
            hp: hp_m,
        };

        (Some(sun_data), Some(moon_data))
    }
}
