//! Port `solar_eclipse_service_contacts.go`: wadah variabel kontak P/U/C gerhana Matahari global dan blok hisab
//! tiap kontak dari [`SolarEclipseService::solar_eclipse_global`](crate::SolarEclipseService::solar_eclipse_global).
// CATATAN (port Java): dipecah dari method global karena batas 64 KB bytecode per method JVM; isi tiap method = blok
// Dart/TS yang sama, baris per baris.
// CATATAN (port Rust): variabel lokal dideklarasikan dengan nilai awal 0.0 seperti Dart walau langsung ditimpa di
// dalam loop, sehingga lint `unused_assignments` dimatikan di modul ini.
#![allow(unused_assignments)]

use crate::{MathFunction, SafeMath};

const MF: MathFunction = MathFunction;

/// Port kelas dalam Java `GlobalContacts`. Field `None` = belum dihitung (Double null di Java).
#[derive(Debug, Default)]
pub(crate) struct SolarEclipseGlobalContacts<'a> {
    pub(crate) t0: f64,
    pub(crate) dt: f64,
    pub(crate) jde2: f64,
    pub(crate) x: &'a [f64],
    pub(crate) y: &'a [f64],
    pub(crate) d: &'a [f64],
    pub(crate) mu: &'a [f64],
    pub(crate) l1: &'a [f64],
    pub(crate) l2: &'a [f64],
    pub(crate) e2: f64,
    pub(crate) ba: f64,
    pub(crate) ab: f64,

    pub(crate) jd_solar_eclipse_p1_td: Option<f64>,
    pub(crate) jd_solar_eclipse_p2_td: Option<f64>,
    pub(crate) jd_solar_eclipse_p3_td: Option<f64>,
    pub(crate) jd_solar_eclipse_p4_td: Option<f64>,
    pub(crate) jd_solar_eclipse_p1_ut: Option<f64>,
    pub(crate) jd_solar_eclipse_p2_ut: Option<f64>,
    pub(crate) jd_solar_eclipse_p3_ut: Option<f64>,
    pub(crate) jd_solar_eclipse_p4_ut: Option<f64>,
    pub(crate) ld_p1: Option<f64>,
    pub(crate) ld_p2: Option<f64>,
    pub(crate) ld_p3: Option<f64>,
    pub(crate) ld_p4: Option<f64>,
    pub(crate) pi_p1: Option<f64>,
    pub(crate) pi_p2: Option<f64>,
    pub(crate) pi_p3: Option<f64>,
    pub(crate) pi_p4: Option<f64>,
    pub(crate) alt_p1: Option<f64>,
    pub(crate) alt_p2: Option<f64>,
    pub(crate) alt_p3: Option<f64>,
    pub(crate) alt_p4: Option<f64>,
    pub(crate) azm_p1: Option<f64>,
    pub(crate) azm_p2: Option<f64>,
    pub(crate) azm_p3: Option<f64>,
    pub(crate) azm_p4: Option<f64>,
    pub(crate) jd_solar_eclipse_u1_td: Option<f64>,
    pub(crate) jd_solar_eclipse_u2_td: Option<f64>,
    pub(crate) jd_solar_eclipse_u3_td: Option<f64>,
    pub(crate) jd_solar_eclipse_u4_td: Option<f64>,
    pub(crate) jd_solar_eclipse_u1_ut: Option<f64>,
    pub(crate) jd_solar_eclipse_u2_ut: Option<f64>,
    pub(crate) jd_solar_eclipse_u3_ut: Option<f64>,
    pub(crate) jd_solar_eclipse_u4_ut: Option<f64>,
    pub(crate) alt_u1: Option<f64>,
    pub(crate) alt_u2: Option<f64>,
    pub(crate) alt_u3: Option<f64>,
    pub(crate) alt_u4: Option<f64>,
    pub(crate) azm_u1: Option<f64>,
    pub(crate) azm_u2: Option<f64>,
    pub(crate) azm_u3: Option<f64>,
    pub(crate) azm_u4: Option<f64>,
    pub(crate) pi_u1: Option<f64>,
    pub(crate) pi_u2: Option<f64>,
    pub(crate) pi_u3: Option<f64>,
    pub(crate) pi_u4: Option<f64>,
    pub(crate) ld_u1: Option<f64>,
    pub(crate) ld_u2: Option<f64>,
    pub(crate) ld_u3: Option<f64>,
    pub(crate) ld_u4: Option<f64>,
    pub(crate) jd_solar_eclipse_c1_td: Option<f64>,
    pub(crate) jd_solar_eclipse_c2_td: Option<f64>,
    pub(crate) jd_solar_eclipse_c1_ut: Option<f64>,
    pub(crate) jd_solar_eclipse_c2_ut: Option<f64>,
    pub(crate) alt_c1: Option<f64>,
    pub(crate) alt_c2: Option<f64>,
    pub(crate) azm_c1: Option<f64>,
    pub(crate) azm_c2: Option<f64>,
    pub(crate) pi_c1: Option<f64>,
    pub(crate) pi_c2: Option<f64>,
    pub(crate) ld_c1: Option<f64>,
    pub(crate) ld_c2: Option<f64>,
}

impl SolarEclipseGlobalContacts<'_> {
    pub(crate) fn contact_p1_p4(&mut self) {
        //KONTAK P1 & P4
        //Penumbral First External Contact (P1)

        let mut x_p1 = 0.0;
        let mut y_p1 = 0.0;
        let mut d_p1 = 0.0;
        let mut mu_p1 = 0.0;
        let mut xp_p1 = 0.0;
        let mut yp_p1 = 0.0;
        let mut l1_p1 = 0.0;
        let mut om_p1 = 0.0;
        let mut ms_p1 = 0.0;
        let mut y1_p1 = 0.0;
        let mut m1_p1 = 0.0;
        let mut ro_p1 = 0.0;
        let mut n2_p1 = 0.0;
        let mut ns_p1 = 0.0;
        let mut ps_p1 = 0.0;

        let mut tu_p1 = 0.0;
        let mut t_p1 = 0.0;

        t_p1 += tu_p1;

        for _ in 1..=5 {
            x_p1 = self.x[0]
                + self.x[1] * t_p1
                + self.x[2] * t_p1 * t_p1
                + self.x[3] * t_p1 * t_p1 * t_p1
                + self.x[4] * t_p1 * t_p1 * t_p1 * t_p1;

            y_p1 = self.y[0]
                + self.y[1] * t_p1
                + self.y[2] * t_p1 * t_p1
                + self.y[3] * t_p1 * t_p1 * t_p1
                + self.y[4] * t_p1 * t_p1 * t_p1 * t_p1;

            d_p1 = self.d[0]
                + self.d[1] * t_p1
                + self.d[2] * t_p1 * t_p1
                + self.d[3] * t_p1 * t_p1 * t_p1
                + self.d[4] * t_p1 * t_p1 * t_p1 * t_p1;

            mu_p1 = self.mu[0]
                + self.mu[1] * t_p1
                + self.mu[2] * t_p1 * t_p1
                + self.mu[3] * t_p1 * t_p1 * t_p1
                + self.mu[4] * t_p1 * t_p1 * t_p1 * t_p1;

            xp_p1 = self.x[1]
                + 2.0 * self.x[2] * t_p1
                + 3.0 * self.x[3] * t_p1 * t_p1
                + 4.0 * self.x[4] * t_p1 * t_p1 * t_p1;

            yp_p1 = self.y[1]
                + 2.0 * self.y[2] * t_p1
                + 3.0 * self.y[3] * t_p1 * t_p1
                + 4.0 * self.y[4] * t_p1 * t_p1 * t_p1;

            l1_p1 = self.l1[0]
                + self.l1[1] * t_p1
                + self.l1[2] * t_p1 * t_p1
                + self.l1[3] * t_p1 * t_p1 * t_p1
                + self.l1[4] * t_p1 * t_p1 * t_p1 * t_p1;

            om_p1 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_p1).cos() * MF.rad(d_p1).cos()), 0.0);

            ms_p1 = SafeMath::sqrt(x_p1 * x_p1 + y_p1 * y_p1);

            y1_p1 = y_p1 * om_p1;
            m1_p1 = SafeMath::sqrt(x_p1 * x_p1 + y1_p1 * y1_p1);
            ro_p1 = SafeMath::safe_div(ms_p1, m1_p1, 0.0);

            n2_p1 = xp_p1 * xp_p1 + yp_p1 * yp_p1;
            ns_p1 = SafeMath::sqrt(n2_p1);

            ps_p1 = SafeMath::asin(SafeMath::safe_div(x_p1 * yp_p1 - xp_p1 * y_p1, ns_p1 * (l1_p1 + ro_p1), 0.0));

            tu_p1 = SafeMath::safe_div(l1_p1 + ro_p1, ns_p1, 0.0) * -ps_p1.cos()
                - SafeMath::safe_div(x_p1 * xp_p1 + y_p1 * yp_p1, ns_p1 * ns_p1, 0.0);

            t_p1 += tu_p1;
        }

        let p1_td = MF.modulo(self.t0 + t_p1, 24.0);
        let p1_ut = MF.modulo(p1_td - self.dt / 3600.0, 24.0);

        // Koordinat saat kontak P1
        let d1_p1 = MF.deg(SafeMath::safe_div(MF.rad(d_p1).sin(), MF.rad(d_p1).cos() * self.ba, 0.0).atan());

        let rh_p1 = SafeMath::sqrt(
            MF.rad(d_p1).sin() * MF.rad(d_p1).sin() + (MF.rad(d_p1).cos() * self.ba) * (MF.rad(d_p1).cos() * self.ba),
        );

        let y_ip1 = SafeMath::safe_div(y_p1, rh_p1, 0.0);
        let m_ip1 = SafeMath::sqrt(x_p1 * x_p1 + y_ip1 * y_ip1);

        let x1_p1 = SafeMath::safe_div(x_p1, m_ip1, 0.0);
        let y2_p1 = SafeMath::safe_div(y_ip1, m_ip1, 0.0);

        let pi1_p1 = MF.deg(SafeMath::asin(y2_p1 * MF.rad(d1_p1).cos()));

        let pi_p1 = MF.deg((self.ab * MF.rad(pi1_p1).tan()).atan());
        self.pi_p1 = Some(pi_p1);

        let x2_p1 = -y2_p1 * MF.rad(d_p1).sin();

        let ha_p1 = MF.modulo(MF.deg(x1_p1.atan2(x2_p1)), 360.0);

        let ca_p1 = ha_p1 - mu_p1 + (0.004178 * self.dt);

        // ldP1; // CATATAN: pernyataan tanpa efek di Dart/TS (bukan statement valid di Java).

        if ca_p1 > 180.0 {
            self.ld_p1 = Some(ca_p1 - 360.0);
        } else if ca_p1 < -180.0 {
            self.ld_p1 = Some(ca_p1 + 360.0);
        } else {
            self.ld_p1 = Some(ca_p1);
        }

        // Azimuth dan Altitude
        self.alt_p1 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_p1).sin() * MF.rad(d_p1).sin() + MF.rad(pi_p1).cos() * MF.rad(d_p1).cos() * MF.rad(ha_p1).cos(),
        )));

        self.azm_p1 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_p1).sin())
                        .atan2(MF.rad(ha_p1).cos() * MF.rad(pi_p1).sin() - MF.rad(d_p1).tan() * MF.rad(pi_p1).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak P1

        self.jd_solar_eclipse_p1_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + p1_td / 24.0);
        self.jd_solar_eclipse_p1_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + p1_ut / 24.0);

        // Penumbral Last External Contact (P4)

        let mut x_p4 = 0.0;
        let mut y_p4 = 0.0;
        let mut d_p4 = 0.0;
        let mut mu_p4 = 0.0;
        let mut xp_p4 = 0.0;
        let mut yp_p4 = 0.0;
        let mut l1_p4 = 0.0;
        let mut om_p4 = 0.0;
        let mut ms_p4 = 0.0;
        let mut y1_p4 = 0.0;
        let mut m1_p4 = 0.0;
        let mut ro_p4 = 0.0;
        let mut n2_p4 = 0.0;
        let mut ns_p4 = 0.0;
        let mut ps_p4 = 0.0;

        let mut tu_p4 = 0.0;
        let mut t_p4 = 0.0;

        t_p4 += tu_p4;

        for _ in 1..=5 {
            x_p4 = self.x[0]
                + self.x[1] * t_p4
                + self.x[2] * t_p4 * t_p4
                + self.x[3] * t_p4 * t_p4 * t_p4
                + self.x[4] * t_p4 * t_p4 * t_p4 * t_p4;

            y_p4 = self.y[0]
                + self.y[1] * t_p4
                + self.y[2] * t_p4 * t_p4
                + self.y[3] * t_p4 * t_p4 * t_p4
                + self.y[4] * t_p4 * t_p4 * t_p4 * t_p4;

            d_p4 = self.d[0]
                + self.d[1] * t_p4
                + self.d[2] * t_p4 * t_p4
                + self.d[3] * t_p4 * t_p4 * t_p4
                + self.d[4] * t_p4 * t_p4 * t_p4 * t_p4;

            mu_p4 = self.mu[0]
                + self.mu[1] * t_p4
                + self.mu[2] * t_p4 * t_p4
                + self.mu[3] * t_p4 * t_p4 * t_p4
                + self.mu[4] * t_p4 * t_p4 * t_p4 * t_p4;

            xp_p4 = self.x[1]
                + 2.0 * self.x[2] * t_p4
                + 3.0 * self.x[3] * t_p4 * t_p4
                + 4.0 * self.x[4] * t_p4 * t_p4 * t_p4;

            yp_p4 = self.y[1]
                + 2.0 * self.y[2] * t_p4
                + 3.0 * self.y[3] * t_p4 * t_p4
                + 4.0 * self.y[4] * t_p4 * t_p4 * t_p4;

            l1_p4 = self.l1[0]
                + self.l1[1] * t_p4
                + self.l1[2] * t_p4 * t_p4
                + self.l1[3] * t_p4 * t_p4 * t_p4
                + self.l1[4] * t_p4 * t_p4 * t_p4 * t_p4;

            om_p4 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_p4).cos() * MF.rad(d_p4).cos()), 0.0);

            ms_p4 = SafeMath::sqrt(x_p4 * x_p4 + y_p4 * y_p4);

            y1_p4 = y_p4 * om_p4;

            m1_p4 = SafeMath::sqrt(x_p4 * x_p4 + y1_p4 * y1_p4);

            ro_p4 = SafeMath::safe_div(ms_p4, m1_p4, 0.0);

            n2_p4 = xp_p4 * xp_p4 + yp_p4 * yp_p4;

            ns_p4 = SafeMath::sqrt(n2_p4);

            ps_p4 = SafeMath::asin(SafeMath::safe_div(x_p4 * yp_p4 - xp_p4 * y_p4, ns_p4 * (l1_p4 + ro_p4), 0.0));

            tu_p4 = SafeMath::safe_div(l1_p4 + ro_p4, ns_p4, 0.0) * ps_p4.cos()
                - SafeMath::safe_div(x_p4 * xp_p4 + y_p4 * yp_p4, ns_p4 * ns_p4, 0.0);

            t_p4 += tu_p4;
        }

        let p4_td = MF.modulo(self.t0 + t_p4, 24.0);
        let p4_ut = MF.modulo(p4_td - self.dt / 3600.0, 24.0);

        // Koordinat saat kontak P4

        let d1_p4 = MF.deg(SafeMath::safe_div(MF.rad(d_p4).sin(), MF.rad(d_p4).cos() * self.ba, 0.0).atan());

        let rh_p4 = SafeMath::sqrt(
            MF.rad(d_p4).sin() * MF.rad(d_p4).sin() + (MF.rad(d_p4).cos() * self.ba) * (MF.rad(d_p4).cos() * self.ba),
        );

        let y_ip4 = SafeMath::safe_div(y_p4, rh_p4, 0.0);

        let m_ip4 = SafeMath::sqrt(x_p4 * x_p4 + y_ip4 * y_ip4);

        let x1_p4 = SafeMath::safe_div(x_p4, m_ip4, 0.0);
        let y2_p4 = SafeMath::safe_div(y_ip4, m_ip4, 0.0);

        let pi1_p4 = MF.deg(SafeMath::asin(y2_p4 * MF.rad(d1_p4).cos()));

        let pi_p4 = MF.deg((self.ab * MF.rad(pi1_p4).tan()).atan());
        self.pi_p4 = Some(pi_p4);

        let x2_p4 = -y2_p4 * MF.rad(d_p4).sin();

        let ha_p4 = MF.modulo(MF.deg(x1_p4.atan2(x2_p4)), 360.0);

        let ca_p4 = ha_p4 - mu_p4 + (0.004178 * self.dt);

        // ldP4; // CATATAN: pernyataan tanpa efek di Dart/TS (bukan statement valid di Java).

        if ca_p4 > 180.0 {
            self.ld_p4 = Some(ca_p4 - 360.0);
        } else if ca_p4 < -180.0 {
            self.ld_p4 = Some(ca_p4 + 360.0);
        } else {
            self.ld_p4 = Some(ca_p4);
        }

        // Azimuth dan Altitude saat kontak P4

        self.alt_p4 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_p4).sin() * MF.rad(d_p4).sin() + MF.rad(pi_p4).cos() * MF.rad(d_p4).cos() * MF.rad(ha_p4).cos(),
        )));

        self.azm_p4 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_p4).sin())
                        .atan2(MF.rad(ha_p4).cos() * MF.rad(pi_p4).sin() - MF.rad(d_p4).tan() * MF.rad(pi_p4).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak P4

        self.jd_solar_eclipse_p4_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + p4_td / 24.0);
        self.jd_solar_eclipse_p4_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + p4_ut / 24.0);
    }

    pub(crate) fn contact_p2_p3(&mut self) {
        //KONTAK P2 & P3
        // ===============================
        // Penumbral First Internal Contact (P2)
        // ===============================

        let mut x_p2 = 0.0;
        let mut y_p2 = 0.0;
        let mut d_p2 = 0.0;
        let mut mu_p2 = 0.0;
        let mut xp_p2 = 0.0;
        let mut yp_p2 = 0.0;
        let mut l1_p2 = 0.0;
        let mut om_p2 = 0.0;
        let mut ms_p2 = 0.0;
        let mut y1_p2 = 0.0;
        let mut m1_p2 = 0.0;
        let mut ro_p2 = 0.0;
        let mut n2_p2 = 0.0;
        let mut ns_p2 = 0.0;
        let mut ps_p2 = 0.0;

        let mut tu_p2 = 0.0;
        let mut t_p2 = 0.0;

        t_p2 += tu_p2;

        for _ in 1..=5 {
            x_p2 = self.x[0]
                + self.x[1] * t_p2
                + self.x[2] * t_p2 * t_p2
                + self.x[3] * t_p2 * t_p2 * t_p2
                + self.x[4] * t_p2 * t_p2 * t_p2 * t_p2;

            y_p2 = self.y[0]
                + self.y[1] * t_p2
                + self.y[2] * t_p2 * t_p2
                + self.y[3] * t_p2 * t_p2 * t_p2
                + self.y[4] * t_p2 * t_p2 * t_p2 * t_p2;

            d_p2 = self.d[0]
                + self.d[1] * t_p2
                + self.d[2] * t_p2 * t_p2
                + self.d[3] * t_p2 * t_p2 * t_p2
                + self.d[4] * t_p2 * t_p2 * t_p2 * t_p2;

            mu_p2 = self.mu[0]
                + self.mu[1] * t_p2
                + self.mu[2] * t_p2 * t_p2
                + self.mu[3] * t_p2 * t_p2 * t_p2
                + self.mu[4] * t_p2 * t_p2 * t_p2 * t_p2;

            xp_p2 = self.x[1]
                + 2.0 * self.x[2] * t_p2
                + 3.0 * self.x[3] * t_p2 * t_p2
                + 4.0 * self.x[4] * t_p2 * t_p2 * t_p2;

            yp_p2 = self.y[1]
                + 2.0 * self.y[2] * t_p2
                + 3.0 * self.y[3] * t_p2 * t_p2
                + 4.0 * self.y[4] * t_p2 * t_p2 * t_p2;

            l1_p2 = self.l1[0]
                + self.l1[1] * t_p2
                + self.l1[2] * t_p2 * t_p2
                + self.l1[3] * t_p2 * t_p2 * t_p2
                + self.l1[4] * t_p2 * t_p2 * t_p2 * t_p2;

            om_p2 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_p2).cos() * MF.rad(d_p2).cos()), 0.0);

            ms_p2 = SafeMath::sqrt(x_p2 * x_p2 + y_p2 * y_p2);

            y1_p2 = y_p2 * om_p2;

            m1_p2 = SafeMath::sqrt(x_p2 * x_p2 + y1_p2 * y1_p2);

            ro_p2 = SafeMath::safe_div(ms_p2, m1_p2, 0.0);

            n2_p2 = xp_p2 * xp_p2 + yp_p2 * yp_p2;

            ns_p2 = SafeMath::sqrt(n2_p2);

            ps_p2 = SafeMath::asin(SafeMath::safe_div(x_p2 * yp_p2 - xp_p2 * y_p2, ns_p2 * (l1_p2 - ro_p2), 0.0));

            tu_p2 = (SafeMath::safe_div(ro_p2 - l1_p2, ns_p2, 0.0)) * -ps_p2.cos()
                - SafeMath::safe_div(x_p2 * xp_p2 + y_p2 * yp_p2, ns_p2 * ns_p2, 0.0);

            t_p2 += tu_p2;
        }

        let p2_td = MF.modulo(self.t0 + t_p2, 24.0);

        let p2_ut = MF.modulo(p2_td - self.dt / 3600.0, 24.0);

        // Koordinat saat kontak P2

        let d1_p2 = MF.deg(SafeMath::safe_div(MF.rad(d_p2).sin(), MF.rad(d_p2).cos() * self.ba, 0.0).atan());

        let rh_p2 = SafeMath::sqrt(
            MF.rad(d_p2).sin() * MF.rad(d_p2).sin() + (MF.rad(d_p2).cos() * self.ba) * (MF.rad(d_p2).cos() * self.ba),
        );

        let y_ip2 = SafeMath::safe_div(y_p2, rh_p2, 0.0);

        let m_ip2 = SafeMath::sqrt(x_p2 * x_p2 + y_ip2 * y_ip2);

        let x1_p2 = SafeMath::safe_div(x_p2, m_ip2, 0.0);

        let y2_p2 = SafeMath::safe_div(y_ip2, m_ip2, 0.0);

        let pi1_p2 = MF.deg(SafeMath::asin(y2_p2 * MF.rad(d1_p2).cos()));

        let pi_p2 = MF.deg((self.ab * MF.rad(pi1_p2).tan()).atan());
        self.pi_p2 = Some(pi_p2);

        let x2_p2 = -y2_p2 * MF.rad(d_p2).sin();

        let ha_p2 = MF.modulo(MF.deg(x1_p2.atan2(x2_p2)), 360.0);

        let ca_p2 = ha_p2 - mu_p2 + (0.004178 * self.dt);

        if ca_p2 > 180.0 {
            self.ld_p2 = Some(ca_p2 - 360.0);
        } else if ca_p2 < -180.0 {
            self.ld_p2 = Some(ca_p2 + 360.0);
        } else {
            self.ld_p2 = Some(ca_p2);
        }

        // Azimuth dan Altitude saat kontak P2

        self.alt_p2 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_p2).sin() * MF.rad(d_p2).sin() + MF.rad(pi_p2).cos() * MF.rad(d_p2).cos() * MF.rad(ha_p2).cos(),
        )));

        self.azm_p2 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_p2).sin())
                        .atan2(MF.rad(ha_p2).cos() * MF.rad(pi_p2).sin() - MF.rad(d_p2).tan() * MF.rad(pi_p2).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak P2

        self.jd_solar_eclipse_p2_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + p2_td / 24.0);

        self.jd_solar_eclipse_p2_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + p2_ut / 24.0);

        // ===============================
        // Penumbral Last Internal Contact (P3)
        // ===============================

        let mut x_p3 = 0.0;
        let mut y_p3 = 0.0;
        let mut d_p3 = 0.0;
        let mut mu_p3 = 0.0;
        let mut xp_p3 = 0.0;
        let mut yp_p3 = 0.0;
        let mut l1_p3 = 0.0;
        let mut om_p3 = 0.0;
        let mut ms_p3 = 0.0;
        let mut y1_p3 = 0.0;
        let mut m1_p3 = 0.0;
        let mut ro_p3 = 0.0;
        let mut n2_p3 = 0.0;
        let mut ns_p3 = 0.0;
        let mut ps_p3 = 0.0;

        let mut tu_p3 = 0.0;
        let mut t_p3 = 0.0;

        t_p3 += tu_p3;

        for _ in 1..=5 {
            x_p3 = self.x[0]
                + self.x[1] * t_p3
                + self.x[2] * t_p3 * t_p3
                + self.x[3] * t_p3 * t_p3 * t_p3
                + self.x[4] * t_p3 * t_p3 * t_p3 * t_p3;

            y_p3 = self.y[0]
                + self.y[1] * t_p3
                + self.y[2] * t_p3 * t_p3
                + self.y[3] * t_p3 * t_p3 * t_p3
                + self.y[4] * t_p3 * t_p3 * t_p3 * t_p3;

            d_p3 = self.d[0]
                + self.d[1] * t_p3
                + self.d[2] * t_p3 * t_p3
                + self.d[3] * t_p3 * t_p3 * t_p3
                + self.d[4] * t_p3 * t_p3 * t_p3 * t_p3;

            mu_p3 = self.mu[0]
                + self.mu[1] * t_p3
                + self.mu[2] * t_p3 * t_p3
                + self.mu[3] * t_p3 * t_p3 * t_p3
                + self.mu[4] * t_p3 * t_p3 * t_p3 * t_p3;

            xp_p3 = self.x[1]
                + 2.0 * self.x[2] * t_p3
                + 3.0 * self.x[3] * t_p3 * t_p3
                + 4.0 * self.x[4] * t_p3 * t_p3 * t_p3;

            yp_p3 = self.y[1]
                + 2.0 * self.y[2] * t_p3
                + 3.0 * self.y[3] * t_p3 * t_p3
                + 4.0 * self.y[4] * t_p3 * t_p3 * t_p3;

            l1_p3 = self.l1[0]
                + self.l1[1] * t_p3
                + self.l1[2] * t_p3 * t_p3
                + self.l1[3] * t_p3 * t_p3 * t_p3
                + self.l1[4] * t_p3 * t_p3 * t_p3 * t_p3;

            om_p3 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_p3).cos() * MF.rad(d_p3).cos()), 0.0);

            ms_p3 = SafeMath::sqrt(x_p3 * x_p3 + y_p3 * y_p3);

            y1_p3 = y_p3 * om_p3;
            m1_p3 = SafeMath::sqrt(x_p3 * x_p3 + y1_p3 * y1_p3);

            ro_p3 = SafeMath::safe_div(ms_p3, m1_p3, 0.0);

            n2_p3 = xp_p3 * xp_p3 + yp_p3 * yp_p3;
            ns_p3 = SafeMath::sqrt(n2_p3);

            ps_p3 = SafeMath::asin(SafeMath::safe_div(x_p3 * yp_p3 - xp_p3 * y_p3, ns_p3 * (l1_p3 - ro_p3), 0.0));

            tu_p3 = SafeMath::safe_div(ro_p3 - l1_p3, ns_p3, 0.0) * ps_p3.cos()
                - SafeMath::safe_div(x_p3 * xp_p3 + y_p3 * yp_p3, ns_p3 * ns_p3, 0.0);

            t_p3 += tu_p3;
        }

        // ===============================
        // Waktu P3
        // ===============================

        let p3_td = MF.modulo(self.t0 + t_p3, 24.0);
        let p3_ut = MF.modulo(p3_td - self.dt / 3600.0, 24.0);

        // ===============================
        // Koordinat saat kontak P3
        // ===============================

        let d1_p3 = MF.deg(SafeMath::safe_div(MF.rad(d_p3).sin(), MF.rad(d_p3).cos() * self.ba, 0.0).atan());

        let rh_p3 = SafeMath::sqrt(
            MF.rad(d_p3).sin() * MF.rad(d_p3).sin() + (MF.rad(d_p3).cos() * self.ba) * (MF.rad(d_p3).cos() * self.ba),
        );

        let y_ip3 = SafeMath::safe_div(y_p3, rh_p3, 0.0);

        let m_ip3 = SafeMath::sqrt(x_p3 * x_p3 + y_ip3 * y_ip3);

        let x1_p3 = SafeMath::safe_div(x_p3, m_ip3, 0.0);
        let y2_p3 = SafeMath::safe_div(y_ip3, m_ip3, 0.0);

        let pi1_p3 = MF.deg(SafeMath::asin(y2_p3 * MF.rad(d1_p3).cos()));

        let pi_p3 = MF.deg((self.ab * MF.rad(pi1_p3).tan()).atan());
        self.pi_p3 = Some(pi_p3);

        let x2_p3 = -y2_p3 * MF.rad(d_p3).sin();

        let ha_p3 = MF.modulo(MF.deg(x1_p3.atan2(x2_p3)), 360.0);

        let ca_p3 = ha_p3 - mu_p3 + (0.004178 * self.dt);

        if ca_p3 > 180.0 {
            self.ld_p3 = Some(ca_p3 - 360.0);
        } else if ca_p3 < -180.0 {
            self.ld_p3 = Some(ca_p3 + 360.0);
        } else {
            self.ld_p3 = Some(ca_p3);
        }

        // ===============================
        // Azimuth & Altitude P3
        // ===============================

        self.alt_p3 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_p3).sin() * MF.rad(d_p3).sin() + MF.rad(pi_p3).cos() * MF.rad(d_p3).cos() * MF.rad(ha_p3).cos(),
        )));

        self.azm_p3 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_p3).sin())
                        .atan2(MF.rad(ha_p3).cos() * MF.rad(pi_p3).sin() - MF.rad(d_p3).tan() * MF.rad(pi_p3).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak P3

        self.jd_solar_eclipse_p3_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + p3_td / 24.0);

        self.jd_solar_eclipse_p3_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + p3_ut / 24.0);
    }

    pub(crate) fn contact_u1(&mut self) {
        //KONTAK U1, U2, U3, U4

        // ===============================
        // U1
        // ===============================

        let mut x_u1 = 0.0;
        let mut y_u1 = 0.0;
        let mut d_u1 = 0.0;
        let mut mu_u1 = 0.0;
        let mut xp_u1 = 0.0;
        let mut yp_u1 = 0.0;
        let mut l2_u1 = 0.0;
        let mut om_u1 = 0.0;
        let mut ms_u1 = 0.0;
        let mut y1_u1 = 0.0;
        let mut m1_u1 = 0.0;
        let mut ro_u1 = 0.0;
        let mut n2_u1 = 0.0;
        let mut ns_u1 = 0.0;
        let mut ps_u1 = 0.0;

        let mut tu_u1 = 0.0;
        let mut t_u1 = 0.0;

        t_u1 += tu_u1;

        for _ in 1..=5 {
            x_u1 = self.x[0]
                + self.x[1] * t_u1
                + self.x[2] * t_u1 * t_u1
                + self.x[3] * t_u1 * t_u1 * t_u1
                + self.x[4] * t_u1 * t_u1 * t_u1 * t_u1;
            y_u1 = self.y[0]
                + self.y[1] * t_u1
                + self.y[2] * t_u1 * t_u1
                + self.y[3] * t_u1 * t_u1 * t_u1
                + self.y[4] * t_u1 * t_u1 * t_u1 * t_u1;
            d_u1 = self.d[0]
                + self.d[1] * t_u1
                + self.d[2] * t_u1 * t_u1
                + self.d[3] * t_u1 * t_u1 * t_u1
                + self.d[4] * t_u1 * t_u1 * t_u1 * t_u1;
            mu_u1 = self.mu[0]
                + self.mu[1] * t_u1
                + self.mu[2] * t_u1 * t_u1
                + self.mu[3] * t_u1 * t_u1 * t_u1
                + self.mu[4] * t_u1 * t_u1 * t_u1 * t_u1;

            xp_u1 = self.x[1]
                + 2.0 * self.x[2] * t_u1
                + 3.0 * self.x[3] * t_u1 * t_u1
                + 4.0 * self.x[4] * t_u1 * t_u1 * t_u1;

            yp_u1 = self.y[1]
                + 2.0 * self.y[2] * t_u1
                + 3.0 * self.y[3] * t_u1 * t_u1
                + 4.0 * self.y[4] * t_u1 * t_u1 * t_u1;

            l2_u1 = self.l2[0]
                + self.l2[1] * t_u1
                + self.l2[2] * t_u1 * t_u1
                + self.l2[3] * t_u1 * t_u1 * t_u1
                + self.l2[4] * t_u1 * t_u1 * t_u1 * t_u1;

            om_u1 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_u1).cos() * MF.rad(d_u1).cos()), 0.0);
            ms_u1 = SafeMath::sqrt(x_u1 * x_u1 + y_u1 * y_u1);

            y1_u1 = y_u1 * om_u1;
            m1_u1 = SafeMath::sqrt(x_u1 * x_u1 + y1_u1 * y1_u1);
            ro_u1 = SafeMath::safe_div(ms_u1, m1_u1, 0.0);

            n2_u1 = xp_u1 * xp_u1 + yp_u1 * yp_u1;
            ns_u1 = SafeMath::sqrt(n2_u1);

            if l2_u1 < 0.0 {
                ps_u1 = SafeMath::asin(SafeMath::safe_div(x_u1 * yp_u1 - xp_u1 * y_u1, ns_u1 * (l2_u1 - ro_u1), 0.0));
                tu_u1 = SafeMath::safe_div(ro_u1 - l2_u1, ns_u1, 0.0) * -ps_u1.cos()
                    - SafeMath::safe_div(x_u1 * xp_u1 + y_u1 * yp_u1, ns_u1 * ns_u1, 0.0);
            } else {
                ps_u1 = SafeMath::asin(SafeMath::safe_div(x_u1 * yp_u1 - xp_u1 * y_u1, ns_u1 * (l2_u1 + ro_u1), 0.0));
                tu_u1 = SafeMath::safe_div(ro_u1 + l2_u1, ns_u1, 0.0) * -ps_u1.cos()
                    - SafeMath::safe_div(x_u1 * xp_u1 + y_u1 * yp_u1, ns_u1 * ns_u1, 0.0);
            }

            t_u1 += tu_u1;
        }

        // ===============================
        // Waktu U1
        // ===============================

        let u1_td = MF.modulo(self.t0 + t_u1, 24.0);
        let u1_ut = MF.modulo(u1_td - self.dt / 3600.0, 24.0);

        // ===============================
        // Koordinat saat kontak U1
        // ===============================

        let d1_u1 = MF.deg(SafeMath::safe_div(MF.rad(d_u1).sin(), MF.rad(d_u1).cos() * self.ba, 0.0).atan());

        let rh_u1 = SafeMath::sqrt(
            MF.rad(d_u1).sin() * MF.rad(d_u1).sin() + (MF.rad(d_u1).cos() * self.ba) * (MF.rad(d_u1).cos() * self.ba),
        );

        let y_iu1 = SafeMath::safe_div(y_u1, rh_u1, 0.0);
        let m_iu1 = SafeMath::sqrt(x_u1 * x_u1 + y_iu1 * y_iu1);

        let x1_u1 = SafeMath::safe_div(x_u1, m_iu1, 0.0);
        let y2_u1 = SafeMath::safe_div(y_iu1, m_iu1, 0.0);

        let pi1_u1 = MF.deg(SafeMath::asin(y2_u1 * MF.rad(d1_u1).cos()));

        let pi_u1 = MF.deg((self.ab * MF.rad(pi1_u1).tan()).atan());
        self.pi_u1 = Some(pi_u1);

        let x2_u1 = -y2_u1 * MF.rad(d_u1).sin();

        let ha_u1 = MF.modulo(MF.deg(x1_u1.atan2(x2_u1)), 360.0);

        let ca_u1 = ha_u1 - mu_u1 + (0.004178 * self.dt);

        if ca_u1 > 180.0 {
            self.ld_u1 = Some(ca_u1 - 360.0);
        } else if ca_u1 < -180.0 {
            self.ld_u1 = Some(ca_u1 + 360.0);
        } else {
            self.ld_u1 = Some(ca_u1);
        }

        // ===============================
        // Azimuth & Altitude U1
        // ===============================

        self.alt_u1 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_u1).sin() * MF.rad(d_u1).sin() + MF.rad(pi_u1).cos() * MF.rad(d_u1).cos() * MF.rad(ha_u1).cos(),
        )));

        self.azm_u1 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_u1).sin())
                        .atan2(MF.rad(ha_u1).cos() * MF.rad(pi_u1).sin() - MF.rad(d_u1).tan() * MF.rad(pi_u1).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak U1

        self.jd_solar_eclipse_u1_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + u1_td / 24.0);

        self.jd_solar_eclipse_u1_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + u1_ut / 24.0);
    }

    pub(crate) fn contact_u2(&mut self) {
        // ===============================
        // U2
        // ===============================

        let mut x_u2 = 0.0;
        let mut y_u2 = 0.0;
        let mut d_u2 = 0.0;
        let mut mu_u2 = 0.0;
        let mut xp_u2 = 0.0;
        let mut yp_u2 = 0.0;
        let mut l2_u2 = 0.0;
        let mut om_u2 = 0.0;
        let mut ms_u2 = 0.0;
        let mut y1_u2 = 0.0;
        let mut m1_u2 = 0.0;
        let mut ro_u2 = 0.0;
        let mut n2_u2 = 0.0;
        let mut ns_u2 = 0.0;
        let mut ps_u2 = 0.0;

        let mut tu_u2 = 0.0;
        let mut t_u2 = 0.0;

        t_u2 += tu_u2;

        for _ in 1..=5 {
            x_u2 = self.x[0]
                + self.x[1] * t_u2
                + self.x[2] * t_u2 * t_u2
                + self.x[3] * t_u2 * t_u2 * t_u2
                + self.x[4] * t_u2 * t_u2 * t_u2 * t_u2;

            y_u2 = self.y[0]
                + self.y[1] * t_u2
                + self.y[2] * t_u2 * t_u2
                + self.y[3] * t_u2 * t_u2 * t_u2
                + self.y[4] * t_u2 * t_u2 * t_u2 * t_u2;

            d_u2 = self.d[0]
                + self.d[1] * t_u2
                + self.d[2] * t_u2 * t_u2
                + self.d[3] * t_u2 * t_u2 * t_u2
                + self.d[4] * t_u2 * t_u2 * t_u2 * t_u2;

            mu_u2 = self.mu[0]
                + self.mu[1] * t_u2
                + self.mu[2] * t_u2 * t_u2
                + self.mu[3] * t_u2 * t_u2 * t_u2
                + self.mu[4] * t_u2 * t_u2 * t_u2 * t_u2;

            xp_u2 = self.x[1]
                + 2.0 * self.x[2] * t_u2
                + 3.0 * self.x[3] * t_u2 * t_u2
                + 4.0 * self.x[4] * t_u2 * t_u2 * t_u2;

            yp_u2 = self.y[1]
                + 2.0 * self.y[2] * t_u2
                + 3.0 * self.y[3] * t_u2 * t_u2
                + 4.0 * self.y[4] * t_u2 * t_u2 * t_u2;

            l2_u2 = self.l2[0]
                + self.l2[1] * t_u2
                + self.l2[2] * t_u2 * t_u2
                + self.l2[3] * t_u2 * t_u2 * t_u2
                + self.l2[4] * t_u2 * t_u2 * t_u2 * t_u2;

            om_u2 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_u2).cos() * MF.rad(d_u2).cos()), 0.0);

            ms_u2 = SafeMath::sqrt(x_u2 * x_u2 + y_u2 * y_u2);

            y1_u2 = y_u2 * om_u2;
            m1_u2 = SafeMath::sqrt(x_u2 * x_u2 + y1_u2 * y1_u2);
            ro_u2 = SafeMath::safe_div(ms_u2, m1_u2, 0.0);

            n2_u2 = xp_u2 * xp_u2 + yp_u2 * yp_u2;
            ns_u2 = SafeMath::sqrt(n2_u2);

            if l2_u2 < 0.0 {
                ps_u2 = SafeMath::asin(SafeMath::safe_div(x_u2 * yp_u2 - xp_u2 * y_u2, ns_u2 * (l2_u2 + ro_u2), 0.0));
            } else {
                ps_u2 = SafeMath::asin(SafeMath::safe_div(x_u2 * yp_u2 - xp_u2 * y_u2, ns_u2 * (l2_u2 - ro_u2), 0.0));
            }

            if l2_u2 < 0.0 {
                tu_u2 = SafeMath::safe_div(ro_u2 + l2_u2, ns_u2, 0.0) * -ps_u2.cos()
                    - SafeMath::safe_div(x_u2 * xp_u2 + y_u2 * yp_u2, ns_u2 * ns_u2, 0.0);
            } else {
                tu_u2 = SafeMath::safe_div(ro_u2 - l2_u2, ns_u2, 0.0) * -ps_u2.cos()
                    - SafeMath::safe_div(x_u2 * xp_u2 + y_u2 * yp_u2, ns_u2 * ns_u2, 0.0);
            }

            t_u2 += tu_u2;
        }

        let u2_td = MF.modulo(self.t0 + t_u2, 24.0);
        let u2_ut = MF.modulo(u2_td - self.dt / 3600.0, 24.0);

        // Koordinat saat kontak U2

        let d1_u2 = MF.deg(SafeMath::safe_div(MF.rad(d_u2).sin(), MF.rad(d_u2).cos() * self.ba, 0.0).atan());

        let rh_u2 = SafeMath::sqrt(
            MF.rad(d_u2).sin() * MF.rad(d_u2).sin() + (MF.rad(d_u2).cos() * self.ba) * (MF.rad(d_u2).cos() * self.ba),
        );

        let y_iu2 = SafeMath::safe_div(y_u2, rh_u2, 0.0);
        let m_iu2 = SafeMath::sqrt(x_u2 * x_u2 + y_iu2 * y_iu2);

        let x1_u2 = SafeMath::safe_div(x_u2, m_iu2, 0.0);
        let y2_u2 = SafeMath::safe_div(y_iu2, m_iu2, 0.0);

        let pi1_u2 = MF.deg(SafeMath::asin(y2_u2 * MF.rad(d1_u2).cos()));

        let pi_u2 = MF.deg((self.ab * MF.rad(pi1_u2).tan()).atan());
        self.pi_u2 = Some(pi_u2);

        let x2_u2 = -y2_u2 * MF.rad(d_u2).sin();

        let ha_u2 = MF.modulo(MF.deg(x1_u2.atan2(x2_u2)), 360.0);

        let ca_u2 = ha_u2 - mu_u2 + (0.004178 * self.dt);

        if ca_u2 > 180.0 {
            self.ld_u2 = Some(ca_u2 - 360.0);
        } else if ca_u2 < -180.0 {
            self.ld_u2 = Some(ca_u2 + 360.0);
        } else {
            self.ld_u2 = Some(ca_u2);
        }

        // Azimuth dan Altitude saat kontak U2

        self.alt_u2 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_u2).sin() * MF.rad(d_u2).sin() + MF.rad(pi_u2).cos() * MF.rad(d_u2).cos() * MF.rad(ha_u2).cos(),
        )));

        self.azm_u2 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_u2).sin())
                        .atan2(MF.rad(ha_u2).cos() * MF.rad(pi_u2).sin() - MF.rad(d_u2).tan() * MF.rad(pi_u2).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak U2

        self.jd_solar_eclipse_u2_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + u2_td / 24.0);

        self.jd_solar_eclipse_u2_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + u2_ut / 24.0);
    }

    pub(crate) fn contact_u3(&mut self) {
        // ===============================
        // U3
        // ===============================

        let mut x_u3 = 0.0;
        let mut y_u3 = 0.0;
        let mut d_u3 = 0.0;
        let mut mu_u3 = 0.0;
        let mut xp_u3 = 0.0;
        let mut yp_u3 = 0.0;
        let mut l2_u3 = 0.0;
        let mut om_u3 = 0.0;
        let mut ms_u3 = 0.0;
        let mut y1_u3 = 0.0;
        let mut m1_u3 = 0.0;
        let mut ro_u3 = 0.0;
        let mut n2_u3 = 0.0;
        let mut ns_u3 = 0.0;
        let mut ps_u3 = 0.0;

        let mut tu_u3 = 0.0;
        let mut t_u3 = 0.0;

        t_u3 += tu_u3;

        for _ in 1..=5 {
            x_u3 = self.x[0]
                + self.x[1] * t_u3
                + self.x[2] * t_u3 * t_u3
                + self.x[3] * t_u3 * t_u3 * t_u3
                + self.x[4] * t_u3 * t_u3 * t_u3 * t_u3;

            y_u3 = self.y[0]
                + self.y[1] * t_u3
                + self.y[2] * t_u3 * t_u3
                + self.y[3] * t_u3 * t_u3 * t_u3
                + self.y[4] * t_u3 * t_u3 * t_u3 * t_u3;

            d_u3 = self.d[0]
                + self.d[1] * t_u3
                + self.d[2] * t_u3 * t_u3
                + self.d[3] * t_u3 * t_u3 * t_u3
                + self.d[4] * t_u3 * t_u3 * t_u3 * t_u3;

            mu_u3 = self.mu[0]
                + self.mu[1] * t_u3
                + self.mu[2] * t_u3 * t_u3
                + self.mu[3] * t_u3 * t_u3 * t_u3
                + self.mu[4] * t_u3 * t_u3 * t_u3 * t_u3;

            xp_u3 = self.x[1]
                + 2.0 * self.x[2] * t_u3
                + 3.0 * self.x[3] * t_u3 * t_u3
                + 4.0 * self.x[4] * t_u3 * t_u3 * t_u3;

            yp_u3 = self.y[1]
                + 2.0 * self.y[2] * t_u3
                + 3.0 * self.y[3] * t_u3 * t_u3
                + 4.0 * self.y[4] * t_u3 * t_u3 * t_u3;

            l2_u3 = self.l2[0]
                + self.l2[1] * t_u3
                + self.l2[2] * t_u3 * t_u3
                + self.l2[3] * t_u3 * t_u3 * t_u3
                + self.l2[4] * t_u3 * t_u3 * t_u3 * t_u3;

            om_u3 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_u3).cos() * MF.rad(d_u3).cos()), 0.0);

            ms_u3 = SafeMath::sqrt(x_u3 * x_u3 + y_u3 * y_u3);

            y1_u3 = y_u3 * om_u3;
            m1_u3 = SafeMath::sqrt(x_u3 * x_u3 + y1_u3 * y1_u3);
            ro_u3 = SafeMath::safe_div(ms_u3, m1_u3, 0.0);

            n2_u3 = xp_u3 * xp_u3 + yp_u3 * yp_u3;
            ns_u3 = SafeMath::sqrt(n2_u3);

            if l2_u3 < 0.0 {
                ps_u3 = SafeMath::asin(SafeMath::safe_div(x_u3 * yp_u3 - xp_u3 * y_u3, ns_u3 * (l2_u3 + ro_u3), 0.0));
            } else {
                ps_u3 = SafeMath::asin(SafeMath::safe_div(x_u3 * yp_u3 - xp_u3 * y_u3, ns_u3 * (l2_u3 - ro_u3), 0.0));
            }

            if l2_u3 < 0.0 {
                tu_u3 = SafeMath::safe_div(ro_u3 + l2_u3, ns_u3, 0.0) * ps_u3.cos()
                    - SafeMath::safe_div(x_u3 * xp_u3 + y_u3 * yp_u3, ns_u3 * ns_u3, 0.0);
            } else {
                tu_u3 = SafeMath::safe_div(ro_u3 - l2_u3, ns_u3, 0.0) * ps_u3.cos()
                    - SafeMath::safe_div(x_u3 * xp_u3 + y_u3 * yp_u3, ns_u3 * ns_u3, 0.0);
            }

            t_u3 += tu_u3;
        }

        let u3_td = MF.modulo(self.t0 + t_u3, 24.0);
        let u3_ut = MF.modulo(u3_td - self.dt / 3600.0, 24.0);

        // Koordinat saat kontak U3

        let d1_u3 = MF.deg(SafeMath::safe_div(MF.rad(d_u3).sin(), MF.rad(d_u3).cos() * self.ba, 0.0).atan());

        let rh_u3 = SafeMath::sqrt(
            MF.rad(d_u3).sin() * MF.rad(d_u3).sin() + (MF.rad(d_u3).cos() * self.ba) * (MF.rad(d_u3).cos() * self.ba),
        );

        let y_iu3 = SafeMath::safe_div(y_u3, rh_u3, 0.0);
        let m_iu3 = SafeMath::sqrt(x_u3 * x_u3 + y_iu3 * y_iu3);

        let x1_u3 = SafeMath::safe_div(x_u3, m_iu3, 0.0);
        let y2_u3 = SafeMath::safe_div(y_iu3, m_iu3, 0.0);

        let pi1_u3 = MF.deg(SafeMath::asin(y2_u3 * MF.rad(d1_u3).cos()));

        let pi_u3 = MF.deg((self.ab * MF.rad(pi1_u3).tan()).atan());
        self.pi_u3 = Some(pi_u3);

        let x2_u3 = -y2_u3 * MF.rad(d_u3).sin();

        let ha_u3 = MF.modulo(MF.deg(x1_u3.atan2(x2_u3)), 360.0);

        let ca_u3 = ha_u3 - mu_u3 + (0.004178 * self.dt);

        if ca_u3 > 180.0 {
            self.ld_u3 = Some(ca_u3 - 360.0);
        } else if ca_u3 < -180.0 {
            self.ld_u3 = Some(ca_u3 + 360.0);
        } else {
            self.ld_u3 = Some(ca_u3);
        }

        // Azimuth dan Altitude saat kontak U3

        self.alt_u3 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_u3).sin() * MF.rad(d_u3).sin() + MF.rad(pi_u3).cos() * MF.rad(d_u3).cos() * MF.rad(ha_u3).cos(),
        )));

        self.azm_u3 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_u3).sin())
                        .atan2(MF.rad(ha_u3).cos() * MF.rad(pi_u3).sin() - MF.rad(d_u3).tan() * MF.rad(pi_u3).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak U3

        self.jd_solar_eclipse_u3_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + u3_td / 24.0);

        self.jd_solar_eclipse_u3_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + u3_ut / 24.0);
    }

    pub(crate) fn contact_u4(&mut self) {
        // ===============================
        // U4
        // ===============================

        let mut x_u4 = 0.0;
        let mut y_u4 = 0.0;
        let mut d_u4 = 0.0;
        let mut mu_u4 = 0.0;
        let mut xp_u4 = 0.0;
        let mut yp_u4 = 0.0;
        let mut l2_u4 = 0.0;
        let mut om_u4 = 0.0;
        let mut ms_u4 = 0.0;
        let mut y1_u4 = 0.0;
        let mut m1_u4 = 0.0;
        let mut ro_u4 = 0.0;
        let mut n2_u4 = 0.0;
        let mut ns_u4 = 0.0;
        let mut ps_u4 = 0.0;

        let mut tu_u4 = 0.0;
        let mut t_u4 = 0.0;

        t_u4 += tu_u4;

        for _ in 1..=5 {
            x_u4 = self.x[0]
                + self.x[1] * t_u4
                + self.x[2] * t_u4 * t_u4
                + self.x[3] * t_u4 * t_u4 * t_u4
                + self.x[4] * t_u4 * t_u4 * t_u4 * t_u4;

            y_u4 = self.y[0]
                + self.y[1] * t_u4
                + self.y[2] * t_u4 * t_u4
                + self.y[3] * t_u4 * t_u4 * t_u4
                + self.y[4] * t_u4 * t_u4 * t_u4 * t_u4;

            d_u4 = self.d[0]
                + self.d[1] * t_u4
                + self.d[2] * t_u4 * t_u4
                + self.d[3] * t_u4 * t_u4 * t_u4
                + self.d[4] * t_u4 * t_u4 * t_u4 * t_u4;

            mu_u4 = self.mu[0]
                + self.mu[1] * t_u4
                + self.mu[2] * t_u4 * t_u4
                + self.mu[3] * t_u4 * t_u4 * t_u4
                + self.mu[4] * t_u4 * t_u4 * t_u4 * t_u4;

            xp_u4 = self.x[1]
                + 2.0 * self.x[2] * t_u4
                + 3.0 * self.x[3] * t_u4 * t_u4
                + 4.0 * self.x[4] * t_u4 * t_u4 * t_u4;

            yp_u4 = self.y[1]
                + 2.0 * self.y[2] * t_u4
                + 3.0 * self.y[3] * t_u4 * t_u4
                + 4.0 * self.y[4] * t_u4 * t_u4 * t_u4;

            l2_u4 = self.l2[0]
                + self.l2[1] * t_u4
                + self.l2[2] * t_u4 * t_u4
                + self.l2[3] * t_u4 * t_u4 * t_u4
                + self.l2[4] * t_u4 * t_u4 * t_u4 * t_u4;

            om_u4 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_u4).cos() * MF.rad(d_u4).cos()), 0.0);

            ms_u4 = SafeMath::sqrt(x_u4 * x_u4 + y_u4 * y_u4);

            y1_u4 = y_u4 * om_u4;
            m1_u4 = SafeMath::sqrt(x_u4 * x_u4 + y1_u4 * y1_u4);
            ro_u4 = SafeMath::safe_div(ms_u4, m1_u4, 0.0);

            n2_u4 = xp_u4 * xp_u4 + yp_u4 * yp_u4;
            ns_u4 = SafeMath::sqrt(n2_u4);

            if l2_u4 < 0.0 {
                ps_u4 = SafeMath::asin(SafeMath::safe_div(x_u4 * yp_u4 - xp_u4 * y_u4, ns_u4 * (l2_u4 - ro_u4), 0.0));
            } else {
                ps_u4 = SafeMath::asin(SafeMath::safe_div(x_u4 * yp_u4 - xp_u4 * y_u4, ns_u4 * (l2_u4 + ro_u4), 0.0));
            }

            if l2_u4 < 0.0 {
                tu_u4 = SafeMath::safe_div(ro_u4 - l2_u4, ns_u4, 0.0) * ps_u4.cos()
                    - SafeMath::safe_div(x_u4 * xp_u4 + y_u4 * yp_u4, ns_u4 * ns_u4, 0.0);
            } else {
                tu_u4 = SafeMath::safe_div(ro_u4 + l2_u4, ns_u4, 0.0) * ps_u4.cos()
                    - SafeMath::safe_div(x_u4 * xp_u4 + y_u4 * yp_u4, ns_u4 * ns_u4, 0.0);
            }

            t_u4 += tu_u4;
        }

        let u4_td = MF.modulo(self.t0 + t_u4, 24.0);
        let u4_ut = MF.modulo(u4_td - self.dt / 3600.0, 24.0);

        // Koordinat saat kontak U4

        let d1_u4 = MF.deg(SafeMath::safe_div(MF.rad(d_u4).sin(), MF.rad(d_u4).cos() * self.ba, 0.0).atan());

        let rh_u4 = SafeMath::sqrt(
            MF.rad(d_u4).sin() * MF.rad(d_u4).sin() + (MF.rad(d_u4).cos() * self.ba) * (MF.rad(d_u4).cos() * self.ba),
        );

        let y_iu4 = SafeMath::safe_div(y_u4, rh_u4, 0.0);
        let m_iu4 = SafeMath::sqrt(x_u4 * x_u4 + y_iu4 * y_iu4);

        let x1_u4 = SafeMath::safe_div(x_u4, m_iu4, 0.0);
        let y2_u4 = SafeMath::safe_div(y_iu4, m_iu4, 0.0);

        let pi1_u4 = MF.deg(SafeMath::asin(y2_u4 * MF.rad(d1_u4).cos()));

        let pi_u4 = MF.deg((self.ab * MF.rad(pi1_u4).tan()).atan());
        self.pi_u4 = Some(pi_u4);

        let x2_u4 = -y2_u4 * MF.rad(d_u4).sin();

        let ha_u4 = MF.modulo(MF.deg(x1_u4.atan2(x2_u4)), 360.0);

        let ca_u4 = ha_u4 - mu_u4 + (0.004178 * self.dt);

        if ca_u4 > 180.0 {
            self.ld_u4 = Some(ca_u4 - 360.0);
        } else if ca_u4 < -180.0 {
            self.ld_u4 = Some(ca_u4 + 360.0);
        } else {
            self.ld_u4 = Some(ca_u4);
        }

        // Azimuth dan Altitude saat kontak U4

        self.alt_u4 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_u4).sin() * MF.rad(d_u4).sin() + MF.rad(pi_u4).cos() * MF.rad(d_u4).cos() * MF.rad(ha_u4).cos(),
        )));

        self.azm_u4 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_u4).sin())
                        .atan2(MF.rad(ha_u4).cos() * MF.rad(pi_u4).sin() - MF.rad(d_u4).tan() * MF.rad(pi_u4).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak U4

        self.jd_solar_eclipse_u4_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + u4_td / 24.0);

        self.jd_solar_eclipse_u4_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + u4_ut / 24.0);
    }

    pub(crate) fn contact_c1(&mut self) {
        // ===============================
        // C1
        // ===============================

        let mut x_c1 = 0.0;
        let mut y_c1 = 0.0;
        let mut d_c1 = 0.0;
        let mut mu_c1 = 0.0;
        let mut xp_c1 = 0.0;
        let mut yp_c1 = 0.0;
        let mut om_c1 = 0.0;
        let mut u_c1 = 0.0;
        let mut v_c1 = 0.0;
        let mut a_c1 = 0.0;
        let mut b_c1 = 0.0;
        let mut n2_c1 = 0.0;
        let mut ns_c1 = 0.0;
        let mut ps_c1 = 0.0;
        let mut tu_c1 = 0.0;
        let mut t_c1 = 0.0;

        t_c1 += tu_c1;

        for _ in 1..=5 {
            x_c1 = self.x[0]
                + self.x[1] * t_c1
                + self.x[2] * t_c1 * t_c1
                + self.x[3] * t_c1 * t_c1 * t_c1
                + self.x[4] * t_c1 * t_c1 * t_c1 * t_c1;

            y_c1 = self.y[0]
                + self.y[1] * t_c1
                + self.y[2] * t_c1 * t_c1
                + self.y[3] * t_c1 * t_c1 * t_c1
                + self.y[4] * t_c1 * t_c1 * t_c1 * t_c1;

            d_c1 = self.d[0]
                + self.d[1] * t_c1
                + self.d[2] * t_c1 * t_c1
                + self.d[3] * t_c1 * t_c1 * t_c1
                + self.d[4] * t_c1 * t_c1 * t_c1 * t_c1;

            mu_c1 = self.mu[0]
                + self.mu[1] * t_c1
                + self.mu[2] * t_c1 * t_c1
                + self.mu[3] * t_c1 * t_c1 * t_c1
                + self.mu[4] * t_c1 * t_c1 * t_c1 * t_c1;

            xp_c1 = self.x[1]
                + 2.0 * self.x[2] * t_c1
                + 3.0 * self.x[3] * t_c1 * t_c1
                + 4.0 * self.x[4] * t_c1 * t_c1 * t_c1;

            yp_c1 = self.y[1]
                + 2.0 * self.y[2] * t_c1
                + 3.0 * self.y[3] * t_c1 * t_c1
                + 4.0 * self.y[4] * t_c1 * t_c1 * t_c1;

            om_c1 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_c1).cos() * MF.rad(d_c1).cos()), 0.0);

            u_c1 = x_c1;
            v_c1 = y_c1 * om_c1;
            a_c1 = xp_c1;
            b_c1 = yp_c1 * om_c1;

            n2_c1 = a_c1 * a_c1 + b_c1 * b_c1;
            ns_c1 = SafeMath::sqrt(n2_c1);

            ps_c1 = SafeMath::safe_div(a_c1 * v_c1 - u_c1 * b_c1, ns_c1, 0.0);

            tu_c1 = -SafeMath::safe_div(u_c1 * a_c1 + v_c1 * b_c1, n2_c1, 0.0)
                - SafeMath::safe_div(SafeMath::sqrt(1.0 - ps_c1 * ps_c1), ns_c1, 0.0);

            t_c1 += tu_c1;
        }

        let c1_td = MF.modulo(self.t0 + t_c1, 24.0);
        let c1_ut = MF.modulo(c1_td - self.dt / 3600.0, 24.0);

        // Koordinat saat kontak C1

        let d1_c1 = MF.deg(SafeMath::safe_div(MF.rad(d_c1).sin(), MF.rad(d_c1).cos() * self.ba, 0.0).atan());

        let rh_c1 = SafeMath::sqrt(
            MF.rad(d_c1).sin() * MF.rad(d_c1).sin() + (MF.rad(d_c1).cos() * self.ba) * (MF.rad(d_c1).cos() * self.ba),
        );

        let y_ic1 = SafeMath::safe_div(y_c1, rh_c1, 0.0);
        let m_ic1 = SafeMath::sqrt(x_c1 * x_c1 + y_ic1 * y_ic1);

        let x1_c1 = SafeMath::safe_div(x_c1, m_ic1, 0.0);
        let y2_c1 = SafeMath::safe_div(y_ic1, m_ic1, 0.0);

        let pi1_c1 = MF.deg(SafeMath::asin(y2_c1 * MF.rad(d1_c1).cos()));

        let pi_c1 = MF.deg((self.ab * MF.rad(pi1_c1).tan()).atan());
        self.pi_c1 = Some(pi_c1);

        let x2_c1 = -y2_c1 * MF.rad(d_c1).sin();

        let ha_c1 = MF.modulo(MF.deg(x1_c1.atan2(x2_c1)), 360.0);

        let ca_c1 = ha_c1 - mu_c1 + (0.004178 * self.dt);

        if ca_c1 > 180.0 {
            self.ld_c1 = Some(ca_c1 - 360.0);
        } else if ca_c1 < -180.0 {
            self.ld_c1 = Some(ca_c1 + 360.0);
        } else {
            self.ld_c1 = Some(ca_c1);
        }

        // Azimuth dan Altitude saat kontak C1

        self.alt_c1 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_c1).sin() * MF.rad(d_c1).sin() + MF.rad(pi_c1).cos() * MF.rad(d_c1).cos() * MF.rad(ha_c1).cos(),
        )));

        self.azm_c1 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_c1).sin())
                        .atan2(MF.rad(ha_c1).cos() * MF.rad(pi_c1).sin() - MF.rad(d_c1).tan() * MF.rad(pi_c1).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak C1

        self.jd_solar_eclipse_c1_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + c1_td / 24.0);

        self.jd_solar_eclipse_c1_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + c1_ut / 24.0);
    }

    pub(crate) fn contact_c2(&mut self) {
        // ===============================
        // C2
        // ===============================

        let mut x_c2 = 0.0;
        let mut y_c2 = 0.0;
        let mut d_c2 = 0.0;
        let mut mu_c2 = 0.0;
        let mut xp_c2 = 0.0;
        let mut yp_c2 = 0.0;
        let mut om_c2 = 0.0;
        let mut u_c2 = 0.0;
        let mut v_c2 = 0.0;
        let mut a_c2 = 0.0;
        let mut b_c2 = 0.0;
        let mut n2_c2 = 0.0;
        let mut ns_c2 = 0.0;
        let mut ps_c2 = 0.0;
        let mut tu_c2 = 0.0;
        let mut t_c2 = 0.0;

        t_c2 += tu_c2;

        for _ in 1..=5 {
            x_c2 = self.x[0]
                + self.x[1] * t_c2
                + self.x[2] * t_c2 * t_c2
                + self.x[3] * t_c2 * t_c2 * t_c2
                + self.x[4] * t_c2 * t_c2 * t_c2 * t_c2;

            y_c2 = self.y[0]
                + self.y[1] * t_c2
                + self.y[2] * t_c2 * t_c2
                + self.y[3] * t_c2 * t_c2 * t_c2
                + self.y[4] * t_c2 * t_c2 * t_c2 * t_c2;

            d_c2 = self.d[0]
                + self.d[1] * t_c2
                + self.d[2] * t_c2 * t_c2
                + self.d[3] * t_c2 * t_c2 * t_c2
                + self.d[4] * t_c2 * t_c2 * t_c2 * t_c2;

            mu_c2 = self.mu[0]
                + self.mu[1] * t_c2
                + self.mu[2] * t_c2 * t_c2
                + self.mu[3] * t_c2 * t_c2 * t_c2
                + self.mu[4] * t_c2 * t_c2 * t_c2 * t_c2;

            xp_c2 = self.x[1]
                + 2.0 * self.x[2] * t_c2
                + 3.0 * self.x[3] * t_c2 * t_c2
                + 4.0 * self.x[4] * t_c2 * t_c2 * t_c2;

            yp_c2 = self.y[1]
                + 2.0 * self.y[2] * t_c2
                + 3.0 * self.y[3] * t_c2 * t_c2
                + 4.0 * self.y[4] * t_c2 * t_c2 * t_c2;

            om_c2 =
                SafeMath::safe_div(1.0, SafeMath::sqrt(1.0 - self.e2 * MF.rad(d_c2).cos() * MF.rad(d_c2).cos()), 0.0);

            u_c2 = x_c2;
            v_c2 = y_c2 * om_c2;
            a_c2 = xp_c2;
            b_c2 = yp_c2 * om_c2;

            n2_c2 = a_c2 * a_c2 + b_c2 * b_c2;
            ns_c2 = SafeMath::sqrt(n2_c2);

            ps_c2 = SafeMath::safe_div(a_c2 * v_c2 - u_c2 * b_c2, ns_c2, 0.0);

            tu_c2 = SafeMath::safe_div(-(u_c2 * a_c2 + v_c2 * b_c2), n2_c2, 0.0)
                + SafeMath::sqrt(1.0 - ps_c2 * ps_c2) / ns_c2;

            t_c2 += tu_c2;
        }

        let c2_td = MF.modulo(self.t0 + t_c2, 24.0);
        let c2_ut = MF.modulo(c2_td - self.dt / 3600.0, 24.0);

        // Koordinat saat kontak C2

        let d1_c2 = MF.deg(SafeMath::safe_div(MF.rad(d_c2).sin(), MF.rad(d_c2).cos() * self.ba, 0.0).atan());

        let rh_c2 = SafeMath::sqrt(
            MF.rad(d_c2).sin() * MF.rad(d_c2).sin() + (MF.rad(d_c2).cos() * self.ba) * (MF.rad(d_c2).cos() * self.ba),
        );

        let y_ic2 = SafeMath::safe_div(y_c2, rh_c2, 0.0);

        let m_ic2 = SafeMath::sqrt(x_c2 * x_c2 + y_ic2 * y_ic2);

        let x1_c2 = SafeMath::safe_div(x_c2, m_ic2, 0.0);
        let y2_c2 = SafeMath::safe_div(y_ic2, m_ic2, 0.0);

        let pi1_c2 = MF.deg(SafeMath::asin(y2_c2 * MF.rad(d1_c2).cos()));

        let pi_c2 = MF.deg((self.ab * MF.rad(pi1_c2).tan()).atan());
        self.pi_c2 = Some(pi_c2);

        let x2_c2 = -y2_c2 * MF.rad(d_c2).sin();

        let ha_c2 = MF.modulo(MF.deg(x1_c2.atan2(x2_c2)), 360.0);

        let ca_c2 = ha_c2 - mu_c2 + (0.004178 * self.dt);

        if ca_c2 > 180.0 {
            self.ld_c2 = Some(ca_c2 - 360.0);
        } else if ca_c2 < -180.0 {
            self.ld_c2 = Some(ca_c2 + 360.0);
        } else {
            self.ld_c2 = Some(ca_c2);
        }

        // Azimuth dan Altitude saat kontak C2

        self.alt_c2 = Some(MF.deg(SafeMath::asin(
            MF.rad(pi_c2).sin() * MF.rad(d_c2).sin() + MF.rad(pi_c2).cos() * MF.rad(d_c2).cos() * MF.rad(ha_c2).cos(),
        )));

        self.azm_c2 = Some(
            MF.modulo(
                MF.deg(
                    (MF.rad(ha_c2).sin())
                        .atan2(MF.rad(ha_c2).cos() * MF.rad(pi_c2).sin() - MF.rad(d_c2).tan() * MF.rad(pi_c2).cos()),
                ) + 180.0,
                360.0,
            ),
        );

        //Waktu Kontak C2

        self.jd_solar_eclipse_c2_td = Some(MF.floor(self.jde2 - 0.5) + 0.5 + c2_td / 24.0);

        self.jd_solar_eclipse_c2_ut = Some(MF.floor(self.jde2 - 0.5) + 0.5 + c2_ut / 24.0);
    }
}
