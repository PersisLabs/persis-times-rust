//! Port `solar_eclipse_service_global.go`: gerhana Matahari global.
// CATATAN (port Rust): variabel lokal dideklarasikan dengan nilai awal seperti Dart walau langsung ditimpa di dalam
// loop, sehingga lint `unused_assignments` dimatikan di modul ini.
#![allow(unused_assignments)]

use crate::dart::js_max;
use crate::solar_eclipse_service::MF;
use crate::solar_eclipse_service_contacts::SolarEclipseGlobalContacts;
use crate::{EclipseEphemerisBodyGlobal, SafeMath, SolarEclipseGlobalResult, SolarEclipseService};

//GERHANA MATAHARI GLOBAL

impl SolarEclipseService {
    /// Gerhana Matahari global (kontak P1–P4, U1–U4, C1–C2, jalur sentral); `None` bila tidak ada konjungsi
    /// gerhana bulan itu.
    pub fn solar_eclipse_global(&mut self, bln_h: i32, thn_h: i32) -> Option<SolarEclipseGlobalResult> {
        // 🔴 CEK DULU APAKAH ADA GERHANA
        let bessel = self.s_besselian(bln_h, thn_h)?;

        if !bessel.is_valid() {
            return None;
        }

        // ===================== Data Besselian =====================
        let t0 = bessel.t0.unwrap_or_default();
        let dt = bessel.delta_t.unwrap_or_default();
        let jde2 = bessel.jde.unwrap_or_default();
        let x = bessel.x.as_deref().unwrap_or_default();
        let y = bessel.y.as_deref().unwrap_or_default();
        let d = bessel.d.as_deref().unwrap_or_default();
        let mu = bessel.mu.as_deref().unwrap_or_default();
        let l1 = bessel.l1.as_deref().unwrap_or_default();
        let l2 = bessel.l2.as_deref().unwrap_or_default();
        let tanf1 = bessel.tanf1.unwrap_or_default();
        let tanf2 = bessel.tanf2.unwrap_or_default();

        let mut x_mx = 0.0;
        let mut y_mx = 0.0;
        let mut d_mx = 0.0;
        let mut mu_mx = 0.0;
        let mut xp_mx = 0.0;
        let mut yp_mx = 0.0;

        let mut mb_mx: f64;
        let mut ms_mx = 0.0;
        let mut nb_mx: f64;
        let mut ns_mx: f64;

        let mut tu_mx = 0.0;
        let mut t_mx = 0.0;

        t_mx += tu_mx;

        for _ in 1..=7 {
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

            xp_mx = x[1] + 2.0 * x[2] * t_mx + 3.0 * x[3] * t_mx * t_mx + 4.0 * x[4] * t_mx * t_mx * t_mx;

            yp_mx = y[1] + 2.0 * y[2] * t_mx + 3.0 * y[3] * t_mx * t_mx + 4.0 * y[4] * t_mx * t_mx * t_mx;

            mb_mx = MF.modulo(MF.deg(y_mx.atan2(x_mx)), 360.0);
            ms_mx = SafeMath::sqrt(x_mx * x_mx + y_mx * y_mx);

            nb_mx = MF.modulo(MF.deg(yp_mx.atan2(xp_mx)), 360.0);
            ns_mx = SafeMath::sqrt(xp_mx * xp_mx + yp_mx * yp_mx);

            tu_mx = -SafeMath::safe_div(ms_mx * MF.rad(mb_mx - nb_mx).cos(), ns_mx, 0.0);
            t_mx += tu_mx;
        }

        let m_xtd = MF.modulo(t0 + t_mx, 24.0);
        let m_xut = MF.modulo(t0 + t_mx - dt / 3600.0, 24.0);

        // ==========================
        // Tipe, Jenis, Durasi Gerhana
        // ==========================

        // CATATAN: l1/l2 saat puncak dievaluasi pada tuMx (koreksi iterasi terakhir, ≈ 0), bukan tMx — sesuai Dart.
        let l1_mx = l1[0]
            + l1[1] * tu_mx
            + l1[2] * tu_mx * tu_mx
            + l1[3] * tu_mx * tu_mx * tu_mx
            + l1[4] * tu_mx * tu_mx * tu_mx * tu_mx;

        let l2_mx = l2[0]
            + l2[1] * tu_mx
            + l2[2] * tu_mx * tu_mx
            + l2[3] * tu_mx * tu_mx * tu_mx
            + l2[4] * tu_mx * tu_mx * tu_mx * tu_mx;

        let jse: &str; // Java: String jse = null; selalu diisi di semua cabang

        if ms_mx < 0.9972 {
            if l2_mx < 0.0 {
                jse = "Sentral Total";
            } else if l2_mx > 0.0047 {
                jse = "Sentral Cincin";
            } else {
                jse = "Sentral Hybrid";
            }
            // CATATAN: msMx tepat 0.9972 jatuh ke cabang "Tidak ada gerhana"; cabang terakhir di bawah bisa memberi
            // CATATAN: jenis "" namun tetap `ada: true` bila magnitudo > 0 — sesuai Dart.
        } else if ms_mx > 0.9972 {
            if l2_mx < 0.0 && ms_mx < (l2_mx.abs() + 0.9972) {
                jse = "Non Sentral Total";
            } else if l2_mx > 0.0 && ms_mx < (l2_mx.abs() + 0.9972) {
                jse = "Non Sentral Cincin";
            } else if ms_mx < (l2_mx.abs() + 1.5433) {
                jse = "Non Sentral Sebagian";
            } else {
                jse = "";
            }
        } else {
            jse = "Tidak ada gerhana";
        }

        // ==========================
        // Koordinat puncak gerhana
        // ==========================

        let a = 6378137.0;
        let b = 6356752.0;
        let f = (a - b) / a;
        let e2 = (2.0 * f) - (f * f);

        let ba = b / a;
        let ab = a / b;

        // CATATAN: rumus baku memakai cos²(d); Dart memakai cos(d) — dipertahankan.
        let rho0 = SafeMath::sqrt(1.0 - e2 * MF.rad(d_mx).cos());
        let d1_mx = MF.deg(SafeMath::safe_div(MF.rad(d_mx).sin(), MF.rad(d_mx).cos() * ba, 0.0).atan());

        let y1_mx = SafeMath::safe_div(y_mx, rho0, 0.0);
        let m1_mx = SafeMath::sqrt(x_mx * x_mx + y1_mx * y1_mx);
        let y2_mx = SafeMath::safe_div(y1_mx, m1_mx, 0.0);

        let b_big = SafeMath::sqrt(js_max(0.0, 1.0 - x_mx * x_mx - y1_mx * y1_mx));

        let pi1_mx = if ms_mx < 0.9972 {
            MF.deg(SafeMath::asin(y1_mx * MF.rad(d1_mx).cos() + b_big * MF.rad(d1_mx).sin()))
        } else {
            MF.deg(SafeMath::asin(y2_mx * MF.rad(d1_mx).cos()))
        };

        let pi_mx = MF.deg((ab * MF.rad(pi1_mx).tan()).atan()); //Lintang

        let x2_mx = if ms_mx < 0.9972 {
            -y1_mx * MF.rad(d1_mx).sin() + b_big * MF.rad(d1_mx).cos()
        } else {
            -y1_mx * MF.rad(d1_mx).sin()
        };

        let ha_mx = MF.modulo(MF.deg(x_mx.atan2(x2_mx)), 360.0);

        let calc = ha_mx - mu_mx + (0.004178 * dt);
        let ld_mx: f64; //bujur
        if calc > 180.0 {
            ld_mx = calc - 360.0;
        } else if calc < -180.0 {
            ld_mx = calc + 360.0;
        } else {
            ld_mx = calc;
        }

        // ==========================
        let l1p_mx = l1_mx - b_big * tanf1;
        let l2p_mx = l2_mx - b_big * tanf2;

        let pp = MF.rad(mu[1]);

        let aa = yp_mx - pp * x_mx * MF.rad(d_mx).sin();

        let bb = xp_mx + pp * y_mx * MF.rad(d_mx).sin();

        let cc = bb - pp * b_big * MF.rad(d_mx).cos();

        let ns1 = SafeMath::sqrt(cc * cc + aa * aa);

        let dur = SafeMath::safe_div(MF.abs(7200.0 * l2p_mx), ns1, 0.0) / 3600.0;

        // ==========================
        // Azimuth & Altitude puncak gerhana
        // ==========================

        let alt_mx = MF.deg(SafeMath::asin(
            MF.rad(pi_mx).sin() * MF.rad(d_mx).sin() + MF.rad(pi_mx).cos() * MF.rad(d_mx).cos() * MF.rad(ha_mx).cos(),
        ));

        let azm_mx = MF.modulo(
            MF.deg(
                (MF.rad(ha_mx).sin())
                    .atan2(MF.rad(ha_mx).cos() * MF.rad(pi_mx).sin() - MF.rad(d_mx).tan() * MF.rad(pi_mx).cos()),
            ) + 180.0,
            360.0,
        );

        // ==========================
        // Magnitudo gerhana
        // ==========================

        let rho = SafeMath::safe_div(ms_mx, m1_mx, 0.0);

        let ddd = ms_mx - rho;

        let mag1 = SafeMath::safe_div(l1p_mx - l2p_mx, l1p_mx + l2p_mx, 0.0);

        let mag2 = SafeMath::safe_div(l1_mx - ddd, l1_mx + l2_mx, 0.0);

        let mut mag = mag2;
        if ms_mx < 0.9972 {
            mag = mag1;
        }

        if mag <= 0.0 {
            return Some(SolarEclipseGlobalResult {
                ada: false,
                keterangan: None,
                besselian: Some(bessel),
                jenis: jse.into(),
                ..Default::default()
            });
        }
        // ==========================
        // Lebar gerhana
        // ==========================

        let kk = SafeMath::sqrt(b_big * b_big + SafeMath::safe_div(x_mx * cc + y_mx * aa, ns1, 0.0).powf(2.0));

        let wd = MF.abs(SafeMath::safe_div(12756.0 * l2p_mx, kk, 0.0));

        // ==========================
        // Obskurasi (belum)
        // ==========================

        let jd_solar_eclipse_mx_td = MF.floor(jde2 - 0.5) + 0.5 + m_xtd / 24.0;

        let jd_solar_eclipse_mx_ut = MF.floor(jde2 - 0.5) + 0.5 + m_xut / 24.0;

        //Data MATAHARI DAN BULAN SAAT PUNCAK GERHANA
        //(ra: raS / 15, dec: dcS, sd: sdS, hp: hpS),

        let ra_s = self.sn.sun_geocentric_right_ascension(jd_solar_eclipse_mx_td, 0.0);
        let dc_s = self.sn.sun_geocentric_declination(jd_solar_eclipse_mx_td, 0.0);
        let sd_s = self.sn.sun_geocentric_semidiameter(jd_solar_eclipse_mx_td, 0.0);
        let hp_s = self.sn.sun_equatorial_horizontal_parallax(jd_solar_eclipse_mx_td, 0.0);

        let ra_m = self.mo.moon_geocentric_right_ascension(jd_solar_eclipse_mx_td, 0.0);
        let dc_m = self.mo.moon_geocentric_declination(jd_solar_eclipse_mx_td, 0.0);
        let sd_m = self.mo.moon_geocentric_semidiameter(jd_solar_eclipse_mx_td, 0.0);
        let hp_m = self.mo.moon_equatorial_horizontal_parallax(jd_solar_eclipse_mx_td, 0.0);

        let central = ms_mx < 0.9972;

        // CATATAN (port Java): variabel kontak P/U/C (nullable) dan blok hisab tiap kontak dipindah ke kelas
        // GlobalContacts agar method tidak melampaui batas 64 KB bytecode JVM. Urutan operasi tidak berubah.
        let mut g = SolarEclipseGlobalContacts { t0, dt, jde2, x, y, d, mu, l1, l2, e2, ba, ab, ..Default::default() };

        if central {
            //KONTAK P1 & P4
            g.contact_p1_p4();

            //KONTAK P2 & P3
            g.contact_p2_p3();

            //KONTAK U1, U2, U3, U4
            g.contact_u1();
            g.contact_u2();
            g.contact_u3();
            g.contact_u4();

            g.contact_c1();
            g.contact_c2();
        } else {
            // hanya P1 dan P4
            // CATATAN (port Java): blok Dart/TS di cabang ini identik baris per baris dengan blok P1 & P4 di cabang
            // sentral, sehingga memakai method yang sama.
            g.contact_p1_p4();
        }

        //Durasi keseluruhan Gerhana
        //final double dur2 = 0;

        //KESIMPULAN

        let is_partial = jse.to_lowercase().contains("sebagian");

        let mut durasi_totalitas: Option<f64> = None;
        let mut lebar: Option<f64> = None;
        if !is_partial {
            durasi_totalitas = Some(dur);
            lebar = Some(wd);
        }

        Some(SolarEclipseGlobalResult {
            ada: true,
            keterangan: Some("Ada gerhana".into()),
            besselian: Some(bessel.clone()),
            // === WAKTU TD ===
            p1_td: g.jd_solar_eclipse_p1_td,
            u1_td: g.jd_solar_eclipse_u1_td,
            c1_td: g.jd_solar_eclipse_c1_td,
            u2_td: g.jd_solar_eclipse_u2_td,
            p2_td: g.jd_solar_eclipse_p2_td,
            mx_td: Some(jd_solar_eclipse_mx_td),
            p3_td: g.jd_solar_eclipse_p3_td,
            u3_td: g.jd_solar_eclipse_u3_td,
            c2_td: g.jd_solar_eclipse_c2_td,
            u4_td: g.jd_solar_eclipse_u4_td,
            p4_td: g.jd_solar_eclipse_p4_td,

            // === WAKTU UT ===
            p1_ut: g.jd_solar_eclipse_p1_ut,
            u1_ut: g.jd_solar_eclipse_u1_ut,
            c1_ut: g.jd_solar_eclipse_c1_ut,
            u2_ut: g.jd_solar_eclipse_u2_ut,
            p2_ut: g.jd_solar_eclipse_p2_ut,
            mx_ut: Some(jd_solar_eclipse_mx_ut),
            p3_ut: g.jd_solar_eclipse_p3_ut,
            u3_ut: g.jd_solar_eclipse_u3_ut,
            c2_ut: g.jd_solar_eclipse_c2_ut,
            u4_ut: g.jd_solar_eclipse_u4_ut,
            p4_ut: g.jd_solar_eclipse_p4_ut,

            // === LONGITUDE ===
            lon_p1: g.ld_p1,
            lon_u1: g.ld_u1,
            lon_c1: g.ld_c1,
            lon_u2: g.ld_u2,
            lon_p2: g.ld_p2,
            lon_mx: Some(ld_mx),
            lon_p3: g.ld_p3,
            lon_u3: g.ld_u3,
            lon_c2: g.ld_c2,
            lon_u4: g.ld_u4,
            lon_p4: g.ld_p4,

            // === LATITUDE ===
            lat_p1: g.pi_p1,
            lat_u1: g.pi_u1,
            lat_c1: g.pi_c1,
            lat_u2: g.pi_u2,
            lat_p2: g.pi_p2,
            lat_mx: Some(pi_mx),
            lat_p3: g.pi_p3,
            lat_u3: g.pi_u3,
            lat_c2: g.pi_c2,
            lat_u4: g.pi_u4,
            lat_p4: g.pi_p4,

            // === AZIMUTH ===
            azm_p1: g.azm_p1,
            azm_u1: g.azm_u1,
            azm_c1: g.azm_c1,
            azm_u2: g.azm_u2,
            azm_p2: g.azm_p2,
            azm_mx: Some(azm_mx),
            azm_p3: g.azm_p3,
            azm_u3: g.azm_u3,
            azm_c2: g.azm_c2,
            azm_u4: g.azm_u4,
            azm_p4: g.azm_p4,

            // === ALTITUDE ===
            alt_p1: g.alt_p1,
            alt_u1: g.alt_u1,
            alt_c1: g.alt_c1,
            alt_u2: g.alt_u2,
            alt_p2: g.alt_p2,
            alt_mx: Some(alt_mx),
            alt_p3: g.alt_p3,
            alt_u3: g.alt_u3,
            alt_c2: g.alt_c2,
            alt_u4: g.alt_u4,
            alt_p4: g.alt_p4,

            // === PARAMETER GERHANA ===
            magnitude: Some(mag),
            jenis: jse.into(),
            durasi_totalitas,
            lebar,

            // === EPHEMERIS (DIPISAH) ===
            sun_ephemeris: Some(EclipseEphemerisBodyGlobal {
                ra: Some(ra_s / 15.0),
                dec: Some(dc_s),
                sd: Some(sd_s),
                hp: Some(hp_s),
            }),
            moon_ephemeris: Some(EclipseEphemerisBodyGlobal {
                ra: Some(ra_m / 15.0),
                dec: Some(dc_m),
                sd: Some(sd_m),
                hp: Some(hp_m),
            }),
        })
    }
}
