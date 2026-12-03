use crate::{DynamicalTime, JulianDay, MathFunction, PrayerMethod, SalatStatus, SalatValue, SunFunction};

const JD: JulianDay = JulianDay;
const MF: MathFunction = MathFunction;
const DT: DynamicalTime = DynamicalTime;

/// Port `WaktuSalat` (persis_times/lib/src/core/prayer/waktu_salat.dart).
///
/// Semua waktu dalam jam desimal waktu lokal (`tm_zn`). Iterasi 3 kali dengan ΔT, perata waktu (EoT), dan deklinasi
/// Matahari pada saat perkiraan. `Default` siap dipakai. Menyimpan [`SunFunction`] bercache (cache disimpan per
/// nilai), jadi method memakai `&mut self`.
#[derive(Debug, Default, Clone)]
pub struct WaktuSalat {
    sn: SunFunction,
}

fn normal(t: f64) -> SalatValue {
    SalatValue { time: Some(t), status: SalatStatus::Normal }
}

fn tanpa_waktu(status: SalatStatus) -> SalatValue {
    SalatValue { time: None, status }
}

impl WaktuSalat {
    // ── ZUHUR ──

    /// Waktu Zuhur.
    pub fn zuhur(&mut self, tgl_m: i32, bln_m: i32, thn_m: i32, g_lon: f64, tm_zn: f64) -> SalatValue {
        let mut zhr = 12.0;

        for _ in 1..=3 {
            let jd = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), zhr, tm_zn);
            let jde = jd + DT.delta_t(jd) / 86400.0;
            let eo_t = self.sn.equation_of_time(jde, 0.0);
            let kwd = (g_lon - tm_zn * 15.0) / 15.0;

            zhr = 12.0 - eo_t - kwd;
        }

        normal(zhr)
    }

    // ── ASAR ──

    /// Waktu Asar (bayangan = panjang benda + bayangan saat zawal).
    #[allow(clippy::too_many_arguments)]
    pub fn asar(&mut self, tgl_m: i32, bln_m: i32, thn_m: i32, g_lon: f64, g_lat: f64, tm_zn: f64) -> SalatValue {
        let mut asr = 15.0;

        for _ in 1..=3 {
            let jd = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), asr, tm_zn);
            let jde = jd + DT.delta_t(jd) / 86400.0;
            let eo_t = self.sn.equation_of_time(jde, 0.0);
            let dec = self.sn.sun_geocentric_declination(jde, 0.0);
            let kwd = (g_lon - tm_zn * 15.0) / 15.0;

            let zm = (g_lat - dec).abs();
            let hm = MF.deg((1.0 / (MF.rad(zm).tan() + 1.0)).atan());

            let cost = -MF.rad(g_lat).tan() * MF.rad(dec).tan();

            let costm = cost + MF.rad(hm).sin() / MF.rad(g_lat).cos() / MF.rad(dec).cos();

            // CATATAN: Dart memeriksa `cost` (tanpa suku ketinggian), bukan `costm`;
            // bila |costm| > 1 hasilnya NaN dengan status normal. Dipertahankan demi paritas.
            if cost < -1.0 {
                return tanpa_waktu(SalatStatus::Up);
            }

            if cost > 1.0 {
                return tanpa_waktu(SalatStatus::Down);
            }

            let tm = MF.deg(costm.acos());
            asr = 12.0 - eo_t + tm / 15.0 - kwd;
        }

        normal(asr)
    }

    // ── MAGRIB ──

    /// Waktu Magrib (terbenam Matahari, dengan koreksi semidiameter, refraksi 34,5′, dan kerendahan ufuk).
    #[allow(clippy::too_many_arguments)]
    pub fn magrib(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
    ) -> SalatValue {
        let mut mgr = 18.0;

        for _ in 1..=3 {
            let jd = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), mgr, tm_zn);
            let jde = jd + DT.delta_t(jd) / 86400.0;
            let eo_t = self.sn.equation_of_time(jde, 0.0);
            let dec = self.sn.sun_geocentric_declination(jde, 0.0);
            let sd = self.sn.sun_geocentric_semidiameter(jde, 0.0);
            let kwd = (g_lon - tm_zn * 15.0) / 15.0;

            let dip = (1.76 / 60.0) * elev.sqrt();
            let hm = -(sd + 34.5 / 60.0 + dip);

            let costm =
                -MF.rad(g_lat).tan() * MF.rad(dec).tan() + MF.rad(hm).sin() / MF.rad(g_lat).cos() / MF.rad(dec).cos();

            if costm < -1.0 {
                return tanpa_waktu(SalatStatus::Up);
            }

            if costm > 1.0 {
                return tanpa_waktu(SalatStatus::Down);
            }

            let tm = MF.deg(costm.acos());
            mgr = 12.0 - eo_t + tm / 15.0 - kwd;
        }

        normal(mgr)
    }

    // ── ISYA ──

    /// Waktu Isya. `hm` = ketinggian Matahari saat Isya (`None` = default Dart -18°).
    #[allow(clippy::too_many_arguments)]
    pub fn isya(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        tm_zn: f64,
        hm: Option<f64>,
    ) -> SalatValue {
        let mut isy = 19.0;
        let hm_value = hm.unwrap_or(-18.0);

        for _ in 1..=3 {
            let jd = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), isy, tm_zn);
            let jde = jd + DT.delta_t(jd) / 86400.0;
            let eo_t = self.sn.equation_of_time(jde, 0.0);
            let dec = self.sn.sun_geocentric_declination(jde, 0.0);
            let kwd = (g_lon - tm_zn * 15.0) / 15.0;

            let costm = -MF.rad(g_lat).tan() * MF.rad(dec).tan()
                + MF.rad(hm_value).sin() / MF.rad(g_lat).cos() / MF.rad(dec).cos();

            if costm < -1.0 {
                return tanpa_waktu(SalatStatus::Bright);
            }

            if costm > 1.0 {
                return tanpa_waktu(SalatStatus::Dark);
            }

            let tm = MF.deg(costm.acos());
            isy = 12.0 - eo_t + tm / 15.0 - kwd;
        }

        normal(isy)
    }

    // ── SUBUH ──

    /// Waktu Subuh. `hm` = ketinggian Matahari saat Subuh (`None` = default Dart -20°).
    #[allow(clippy::too_many_arguments)]
    pub fn subuh(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        tm_zn: f64,
        hm: Option<f64>,
    ) -> SalatValue {
        let mut sbh = 4.0;
        let hm_value = hm.unwrap_or(-20.0);

        for _ in 1..=3 {
            let jd = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), sbh, tm_zn);
            let jde = jd + DT.delta_t(jd) / 86400.0;
            let eo_t = self.sn.equation_of_time(jde, 0.0);
            let dec = self.sn.sun_geocentric_declination(jde, 0.0);
            let kwd = (g_lon - tm_zn * 15.0) / 15.0;

            let costm = -MF.rad(g_lat).tan() * MF.rad(dec).tan()
                + MF.rad(hm_value).sin() / MF.rad(g_lat).cos() / MF.rad(dec).cos();

            if costm < -1.0 {
                return tanpa_waktu(SalatStatus::Bright);
            }

            if costm > 1.0 {
                return tanpa_waktu(SalatStatus::Dark);
            }

            let tm = MF.deg(costm.acos());
            sbh = 12.0 - eo_t - tm / 15.0 - kwd;
        }

        normal(sbh)
    }

    // ── SYURUK (terbit Matahari) ──

    /// Waktu terbit Matahari.
    #[allow(clippy::too_many_arguments)]
    pub fn syuruk(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
    ) -> SalatValue {
        let mut syk = 6.0;

        for _ in 1..=3 {
            let jd = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), syk, tm_zn);
            let jde = jd + DT.delta_t(jd) / 86400.0;
            let eo_t = self.sn.equation_of_time(jde, 0.0);
            let dec = self.sn.sun_geocentric_declination(jde, 0.0);
            let sd = self.sn.sun_geocentric_semidiameter(jde, 0.0);
            let kwd = (g_lon - tm_zn * 15.0) / 15.0;

            let dip = (1.76 / 60.0) * elev.sqrt();
            let hm = -(sd + 34.5 / 60.0 + dip);

            let costm =
                -MF.rad(g_lat).tan() * MF.rad(dec).tan() + MF.rad(hm).sin() / MF.rad(g_lat).cos() / MF.rad(dec).cos();

            if costm < -1.0 {
                return tanpa_waktu(SalatStatus::Up);
            }

            if costm > 1.0 {
                return tanpa_waktu(SalatStatus::Down);
            }

            let tm = MF.deg(costm.acos());
            syk = 12.0 - eo_t - tm / 15.0 - kwd;
        }

        normal(syk)
    }

    // ── DUHA (syuruk + 15 menit) ──

    /// Syuruk + 15 menit.
    #[allow(clippy::too_many_arguments)]
    pub fn duha(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
    ) -> SalatValue {
        let w_syk = self.syuruk(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn);

        let Some(t) = w_syk.time.filter(|_| w_syk.is_normal()) else {
            return tanpa_waktu(SalatStatus::Invalid);
        };

        let duh = t + 15.0 / 60.0;

        normal(duh)
    }

    // ── NISFU LAIL (tengah malam Magrib–Subuh) ──

    /// Tengah malam antara Magrib dan Subuh.
    #[allow(clippy::too_many_arguments)]
    pub fn nisfu_lail(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        prayer_method: &PrayerMethod,
    ) -> SalatValue {
        let w_mgb = self.magrib(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn);
        let w_sbh = self.subuh(tgl_m, bln_m, thn_m, g_lon, g_lat, tm_zn, Some(prayer_method.hm_subuh));

        let (Some(mgb), Some(sbh)) = (w_mgb.time, w_sbh.time) else {
            return tanpa_waktu(SalatStatus::Invalid);
        };
        if !w_mgb.is_normal() || !w_sbh.is_normal() {
            return tanpa_waktu(SalatStatus::Invalid);
        }

        // CATATAN: Subuh yang dipakai adalah Subuh tanggal yang sama (pagi hari),
        // bukan Subuh esok hari — sama seperti Dart.
        let intr = MF.modulo(sbh - mgb, 24.0) / 2.0;
        let nisf = mgb + intr;

        normal(nisf)
    }

    /// Ihtiyath: buang detik (floor ke menit) lalu tambah ihtiyath menit.
    ///
    /// CATATAN: seperti Dart, hanya kasus uMin == 60 yang dinormalisasi; menit > 60 (ihtiyath besar) atau negatif
    /// tidak dirapikan, tetapi nilai jam desimal tetap benar.
    pub fn ihtiyath_shalat(&self, jam_des_ws: f64, ihtiyath: i32) -> f64 {
        let u_d_hrs = jam_des_ws;
        let mut u_hrs = jam_des_ws.floor();
        let u_d_min = (u_d_hrs - u_hrs) * 60.0;
        let mut u_min = u_d_min.floor() + f64::from(ihtiyath);

        if u_min == 60.0 {
            u_min = 0.0;
            u_hrs += 1.0;
        }

        u_hrs + u_min / 60.0
    }
}
