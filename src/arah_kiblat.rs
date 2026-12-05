use crate::arah_kiblat_trig::{arah_kiblat_atan, arah_kiblat_cos, arah_kiblat_tan};
use crate::dart::{atoi, parse_float};
use crate::{DynamicalTime, JulianDay, MathFunction, MoonFunction, QiblaEventResult, SunFunction};

const MF: MathFunction = MathFunction;
const JULIAN_DAY: JulianDay = JulianDay;
const DYNAMICAL_TIME: DynamicalTime = DynamicalTime;

/// Jari-jari rata-rata Bumi (IUGG, km), bawaan [`ArahKiblat::jarak_qiblat_spherical_rata_rata`].
pub const R_RATA_RATA_KM: f64 = 6371.0088;

/// Port `ArahKiblat` Dart (`core/qibla/arah_kiblat.dart`). Arah & jarak kiblat (bola, koreksi elipsoid, Vincenty),
/// bayangan kiblat harian, rashdul kiblat (Matahari & Bulan) dan antipoda Ka'bah.
///
/// Menyimpan [`SunFunction`] dan [`MoonFunction`] yang bercache **per nilai**, sehingga method yang memakainya
/// memakai `&mut self`. `ArahKiblat::default()` siap dipakai.
///
/// ```
/// use persis_times::ArahKiblat;
/// let ak = ArahKiblat::default();
/// let az = ak.arah_qiblat_spherical(107.6, -6.9);
/// assert!((az - 295.0).abs() < 1.0);
/// ```
#[derive(Debug, Default, Clone)]
pub struct ArahKiblat {
    sn: SunFunction,
    mn: MoonFunction,
}

/// d + m/60 + s/3600 dihitung kiri-ke-kanan di f64 seperti Java.
fn arah_kiblat_dms(d: f64, m: f64, s: f64) -> f64 {
    d + m / 60.0 + s / 3600.0
}

impl ArahKiblat {
    /// Azimut kiblat (derajat dari utara) dengan trigonometri bola.
    pub fn arah_qiblat_spherical(&self, g_lon: f64, g_lat: f64) -> f64 {
        let g_lat_kabah = arah_kiblat_dms(21.0, 25.0, 21.02);
        let g_lon_kabah = arah_kiblat_dms(39.0, 49.0, 34.27);

        let a = 90.0 - g_lat;
        let b = 90.0 - g_lat_kabah;
        let c = g_lon - g_lon_kabah;

        let s_b = MF.rad(b).sin() * MF.rad(c).sin();
        let c_b = MF.rad(b).cos() * MF.rad(a).sin() - MF.rad(a).cos() * MF.rad(b).sin() * MF.rad(c).cos();
        let b_b = MF.deg(s_b.atan2(c_b));
        MF.modulo(360.0 - b_b, 360.0)
    }

    /// Azimut kiblat dengan koreksi lintang geosentrik (elipsoid WGS84).
    pub fn arah_qibla_with_ellipsoid_correction(&self, g_lon: f64, g_lat: f64) -> f64 {
        let g_lat_kabah = arah_kiblat_dms(21.0, 25.0, 21.02);
        let g_lon_kabah = arah_kiblat_dms(39.0, 49.0, 34.27);

        let e = 0.0066943800229;
        let g_lat_kprime = MF.deg(((1.0 - e) * MF.rad(g_lat_kabah).tan()).atan());
        let g_lat_pprime = MF.deg(((1.0 - e) * MF.rad(g_lat).tan()).atan());

        let a = 90.0 - g_lat_pprime;
        let b = 90.0 - g_lat_kprime;
        let c = g_lon - g_lon_kabah;

        let s_b = MF.rad(b).sin() * MF.rad(c).sin();
        let c_b = MF.rad(b).cos() * MF.rad(a).sin() - MF.rad(a).cos() * MF.rad(b).sin() * MF.rad(c).cos();
        let b_b = MF.deg(s_b.atan2(c_b));
        MF.modulo(360.0 - b_b, 360.0)
    }

    /// Formula invers Vincenty (WGS84). `opt_result`: "PtoQ" (azimut tempat → Ka'bah, default), "QtoP" (Ka'bah →
    /// tempat), "Dist" (jarak meter). Default Dart: opt_result "PtoQ".
    pub fn arah_qibla_vincenty(&self, g_lon: f64, g_lat: f64, opt_result: &str) -> f64 {
        let g_lat_kabah = arah_kiblat_dms(21.0, 25.0, 21.02);
        let g_lon_kabah = arah_kiblat_dms(39.0, 49.0, 34.27);

        let f = 1.0 / 298.257223563;
        let ae: f64 = 6378137.0;
        let be: f64 = 6356752.31424518;

        let u1 = ((1.0 - f) * MF.rad(g_lat_kabah).tan()).atan();
        let u2 = ((1.0 - f) * MF.rad(g_lat).tan()).atan();
        let l0 = MF.rad(g_lon - g_lon_kabah);

        let mut lambda = l0;
        let mut sigma;
        let mut s_alpha;
        let mut c2_alpha;
        let mut c2_sigma_m;
        let mut c_sigma;
        let mut s_sigma;
        let mut iterlimit = 0;

        loop {
            iterlimit += 1;
            let lambda0 = lambda;
            c_sigma = u1.sin() * u2.sin() + u1.cos() * u2.cos() * lambda.cos();
            s_sigma = ((u2.cos() * lambda.sin()).powf(2.0)
                + (u1.cos() * u2.sin() - u1.sin() * u2.cos() * lambda.cos()).powf(2.0))
            .sqrt();
            sigma = s_sigma.atan2(c_sigma);
            s_alpha = (u1.cos() * u2.cos() * lambda.sin()) / s_sigma;
            c2_alpha = 1.0 - s_alpha.powf(2.0);
            c2_sigma_m = c_sigma - (2.0 * u1.sin() * u2.sin()) / c2_alpha;
            let c = (f / 16.0) * c2_alpha * (4.0 + f * (4.0 - 3.0 * c2_alpha));
            lambda = l0
                + (1.0 - c)
                    * f
                    * s_alpha
                    * (sigma + c * s_sigma * (c2_sigma_m + c * c_sigma * (-1.0 + 2.0 * c2_sigma_m.powf(2.0))));
            if !((lambda - lambda0).abs() > 1e-12 && iterlimit < 100) {
                break;
            }
        }

        let alpha1 = (u2.cos() * lambda.sin()).atan2(u1.cos() * u2.sin() - u1.sin() * u2.cos() * lambda.cos());
        let alpha2 = (u1.cos() * lambda.sin()).atan2(-u1.sin() * u2.cos() + u1.cos() * u2.sin() * lambda.cos());

        let up2 = (c2_alpha * (ae.powf(2.0) - be.powf(2.0))) / be.powf(2.0);
        let a = 1.0 + (up2 / 16384.0) * (4096.0 + up2 * (-768.0 + up2 * (320.0 - 175.0 * up2)));
        let b = (up2 / 1024.0) * (256.0 + up2 * (-128.0 + up2 * (74.0 - 47.0 * up2)));

        let d_sigma = b
            * s_sigma
            * (c2_sigma_m
                + 0.25
                    * b
                    * (c_sigma * (-1.0 + 2.0 * c2_sigma_m.powf(2.0))
                        - (1.0 / 6.0)
                            * b
                            * c2_sigma_m
                            * (-3.0 + 4.0 * s_sigma.powf(2.0))
                            * (-3.0 + 4.0 * c2_sigma_m.powf(2.0))));
        let s = be * a * (sigma - d_sigma);

        match opt_result {
            "QtoP" => MF.modulo(MF.deg(alpha1), 360.0),
            "Dist" => s,
            // "PtoQ" dan default
            _ => MF.modulo(180.0 + MF.deg(alpha2), 360.0),
        }
    }

    /// Jarak ke Ka'bah (km) dengan trigonometri bola.
    pub fn jarak_qiblat_spherical(&self, g_lon: f64, g_lat: f64) -> f64 {
        let g_lon_k = arah_kiblat_dms(39.0, 49.0, 34.27);
        let g_lat_k = arah_kiblat_dms(21.0, 25.0, 21.02);

        let d = MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(g_lat_k).sin()
                + MF.rad(g_lat).cos() * MF.rad(g_lat_k).cos() * MF.rad(g_lon_k - g_lon).cos())
            .acos(),
        );

        (6378.137 * d) / 57.2957795
    }

    /// Jarak ke Ka'bah (km) di bola dengan jari-jari `radius_km` (bawaan TypeScript: [`R_RATA_RATA_KM`],
    /// 6.371,0088 km). [`jarak_qiblat_spherical`](Self::jarak_qiblat_spherical) memakai jari-jari ekuator
    /// 6.378,137 km sehingga ±0,1% lebih panjang.
    pub fn jarak_qiblat_spherical_rata_rata(&self, g_lon: f64, g_lat: f64, radius_km: f64) -> f64 {
        (self.jarak_qiblat_spherical(g_lon, g_lat) * radius_km) / 6378.137
    }

    /// Jarak ke Ka'bah (km) dengan koreksi elipsoid (metode Andoyer–Lambert).
    pub fn jarak_qiblat_ellipsoid(&self, g_lon: f64, g_lat: f64) -> f64 {
        #[allow(clippy::approx_constant)] // CATATAN: π terpotong — sama dengan Dart.
        let pi2 = 3.14159265358979;

        let g_lat_k = arah_kiblat_dms(21.0, 25.0, 21.02);
        let g_lon_k = arah_kiblat_dms(39.0, 49.0, 34.27);

        let u = (g_lat_k + g_lat) / 2.0;
        let g = (g_lat_k - g_lat) / 2.0;
        let j = (g_lon_k - g_lon) / 2.0;

        let m = MF.rad(g).sin().powf(2.0) * MF.rad(j).cos().powf(2.0)
            + MF.rad(u).cos().powf(2.0) * MF.rad(j).sin().powf(2.0);

        let n = MF.rad(g).cos().powf(2.0) * MF.rad(j).cos().powf(2.0)
            + MF.rad(u).sin().powf(2.0) * MF.rad(j).sin().powf(2.0);

        let w = (m / n).sqrt().atan();
        let p = (m * n).sqrt() / w;

        let d = MF.deg((2.0 * w * 6378.137) / (180.0 / pi2));

        let e1 = (3.0 * p - 1.0) / (2.0 * n);
        let e2 = (3.0 * p + 1.0) / (2.0 * m);

        let f = 1.0 / 298.25722;

        d * (1.0 + f * e1 * MF.rad(u).sin().powf(2.0) * MF.rad(g).cos().powf(2.0)
            - f * e2 * MF.rad(u).cos().powf(2.0) * MF.rad(g).sin().powf(2.0))
    }

    /// Jam (desimal, waktu lokal) saat bayangan benda tegak searah kiblat. `az_qiblat`: "spherical" (default) |
    /// "ellipsoid" | "vincenty". `opt`: 1 atau 2 (dua solusi). `None` bila tidak terjadi pada hari itu atau `opt`
    /// tidak valid. Default Dart: az_qiblat "spherical", opt 1.
    #[allow(clippy::too_many_arguments)]
    pub fn bayangan_qiblat_harian(
        &mut self,
        g_lon: f64,
        g_lat: f64,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        tm_zn: f64,
        az_qiblat: &str,
        opt: i32,
    ) -> Option<f64> {
        let mut bq = 12.0;

        for _ in 1..=3 {
            let jd = JULIAN_DAY.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), bq, tm_zn);
            let jde = jd + DYNAMICAL_TIME.delta_t(jd) / 86400.0;
            let dm = self.sn.sun_geocentric_declination(jde, 0.0);
            let e = self.sn.equation_of_time(jde, 0.0);

            // Pilih metode azimut kiblat
            let az_q = match az_qiblat.to_lowercase().as_str() {
                "ellipsoid" => self.arah_qibla_with_ellipsoid_correction(g_lon, g_lat),
                "vincenty" => self.arah_qibla_vincenty(g_lon, g_lat, "PtoQ"),
                _ => self.arah_qiblat_spherical(g_lon, g_lat), // spherical
            };

            let b = 90.0 - g_lat;

            // CATATAN Go: atan/cos/tan berargumen ≈ 90° memakai arah_kiblat_atan/cos/tan (reduksi argumen presisi
            // tinggi) agar sama dengan libm Java/V8; lihat arah_kiblat_trig.rs.
            let p = MF.deg(arah_kiblat_atan(1.0 / (arah_kiblat_cos(MF.rad(b)) * MF.rad(az_q).tan())));

            // Guard: argumen acos harus dalam range [-1, 1]
            let cos_arg = MF.rad(dm).tan() * arah_kiblat_tan(MF.rad(b)) * arah_kiblat_cos(MF.rad(p));

            // CATATAN: cos_arg NaN lolos guard ini (perbandingan NaN selalu false) sehingga hasil bisa NaN — sama
            // dengan Dart. Jangan diganti `!(-1.0..=1.0).contains(..)` (NaN akan ikut menjadi None).
            #[allow(clippy::manual_range_contains)]
            if cos_arg < -1.0 || cos_arg > 1.0 {
                return None;
            }

            let ca = MF.deg(cos_arg.acos());

            bq = match opt {
                1 => MF.modulo(-(p - ca) / 15.0 + (12.0 - e) + (tm_zn * 15.0 - g_lon) / 15.0, 24.0),
                2 => MF.modulo(-(p + ca) / 15.0 + (12.0 - e) + (tm_zn * 15.0 - g_lon) / 15.0, 24.0),
                _ => return None,
            };
        }

        Some(MF.modulo(bq, 24.0))
    }

    /// Rashdul kiblat Matahari (Matahari di atas Ka'bah) pada tahun `thn_m`. `opt` 1 = peristiwa pertama dalam
    /// setahun; 2 = peristiwa terakhir (lanjut ke bulan berikutnya setelah ditemukan).
    pub fn rashdul_qiblat(&mut self, thn_m: i32, tm_zn: f64, opt: i32) -> QiblaEventResult {
        let g_lat_k = arah_kiblat_dms(21.0, 25.0, 21.02);
        let g_lon_k = arah_kiblat_dms(39.0, 49.0, 34.27);
        let jd_result = self.arah_kiblat_cari_transit(thn_m, g_lat_k, g_lon_k, 12.0, opt);

        // CATATAN: deklinasi dihitung dengan JD (UT) tanpa ΔT, berbeda dengan pencarian di atas — sama dengan Dart.
        let dm = self.sn.sun_geocentric_declination(jd_result, 0.0);
        let h = 90.0 - (g_lat_k - dm).abs();
        let jam_des = parse_float(&JULIAN_DAY.jdkm(jd_result, tm_zn, "JAM DES"));

        QiblaEventResult { jd: jd_result, jam_des, tinggi: h, deklinasi: dm }
    }

    /// Matahari di titik antipoda Ka'bah (bayangan membelakangi kiblat) pada tahun `thn_m`. `opt` sama dengan
    /// [`ArahKiblat::rashdul_qiblat`].
    pub fn antipoda_kabah(&mut self, thn_m: i32, tm_zn: f64, opt: i32) -> QiblaEventResult {
        let g_lat_k = -arah_kiblat_dms(21.0, 25.0, 21.02);
        let g_lon_k = arah_kiblat_dms(39.0, 49.0, 34.27);
        // Iterasi koreksi waktu transit & cari minimum lokal (event sebenarnya)
        let jd_result = self.arah_kiblat_cari_transit(thn_m, g_lat_k, g_lon_k, 24.0, opt);

        let dm = self.sn.sun_geocentric_declination(jd_result, 0.0);
        let h = -(90.0 - (g_lat_k - dm).abs());
        let jam_des = parse_float(&JULIAN_DAY.jdkm(jd_result, tm_zn, "JAM DES"));

        QiblaEventResult { jd: jd_result, jam_des, tinggi: h, deklinasi: dm }
    }

    /// Loop pencarian bersama rashdul_qiblat (jam_transit 12) dan antipoda_kabah (jam_transit 24) di Java/Dart (dua
    /// salinan kode identik kecuali konstanta 12/24 dan lintang). Urutan operasi dipertahankan.
    fn arah_kiblat_cari_transit(&mut self, thn_m: i32, g_lat_k: f64, g_lon_k: f64, jam_transit: f64, opt: i32) -> f64 {
        let sn = &mut self.sn;
        let tm_zn_k = 3.0;

        let mut trs1 = jam_transit;
        let mut trs2 = jam_transit;
        let mut trs3 = jam_transit;
        let mut jd_result = 0.0;

        let thn = f64::from(thn_m);
        'bulan_loop: for n in 1..=12 {
            let bln = f64::from(n);
            for i in 1..=31 {
                for _z in 1..=3 {
                    let jd01 = JULIAN_DAY.kmjd(f64::from(i), bln, thn, trs1, tm_zn_k);
                    let jde1 = jd01 + DYNAMICAL_TIME.delta_t(jd01) / 86400.0;
                    let eo_t1 = sn.equation_of_time(jde1, 0.0);
                    trs1 = jam_transit - eo_t1 - (g_lon_k - tm_zn_k * 15.0) / 15.0;

                    let jd02 = JULIAN_DAY.kmjd(f64::from(i + 1), bln, thn, trs2, tm_zn_k);
                    let jde2 = jd02 + DYNAMICAL_TIME.delta_t(jd02) / 86400.0;
                    let eo_t2 = sn.equation_of_time(jde2, 0.0);
                    trs2 = jam_transit - eo_t2 - (g_lon_k - tm_zn_k * 15.0) / 15.0;

                    let jd03 = JULIAN_DAY.kmjd(f64::from(i + 2), bln, thn, trs3, tm_zn_k);
                    let jde3 = jd03 + DYNAMICAL_TIME.delta_t(jd03) / 86400.0;
                    let eo_t3 = sn.equation_of_time(jde3, 0.0);
                    trs3 = jam_transit - eo_t3 - (g_lon_k - tm_zn_k * 15.0) / 15.0;
                }

                let jd1 = JULIAN_DAY.kmjd(f64::from(i), bln, thn, trs1, tm_zn_k);
                let jd2 = JULIAN_DAY.kmjd(f64::from(i + 1), bln, thn, trs2, tm_zn_k);
                let jd3 = JULIAN_DAY.kmjd(f64::from(i + 2), bln, thn, trs3, tm_zn_k);

                let d_s01 = sn.sun_geocentric_declination(jd1 + DYNAMICAL_TIME.delta_t(jd1) / 86400.0, 0.0);
                let d_s02 = sn.sun_geocentric_declination(jd2 + DYNAMICAL_TIME.delta_t(jd2) / 86400.0, 0.0);
                let d_s03 = sn.sun_geocentric_declination(jd3 + DYNAMICAL_TIME.delta_t(jd3) / 86400.0, 0.0);

                let dlt1 = (g_lat_k - d_s01).abs();
                let dlt2 = (g_lat_k - d_s02).abs();
                let dlt3 = (g_lat_k - d_s03).abs();

                if dlt1 > dlt2 && dlt2 < dlt3 {
                    jd_result = jd2;

                    if opt == 1 {
                        break 'bulan_loop;
                    } else if opt == 2 {
                        continue 'bulan_loop;
                    }
                }
            }
        }
        jd_result
    }

    /// Rashdul kiblat Bulan sepanjang tahun: hari-hari ketika deklinasi Bulan saat transit di Makkah berselisih
    /// ≤ 0,5° dari lintang Ka'bah.
    ///
    /// Identik dengan Dart: `jdTransit` kurang 0,5 hari, sehingga waktu dan deklinasi diambil 12 jam terlalu awal
    /// (sudut waktu Bulan di Makkah ±180°, kulminasi bawah). Lihat [`rashdul_qiblat_bulan_opsi`](Self::rashdul_qiblat_bulan_opsi).
    pub fn rashdul_qiblat_bulan(&mut self, tahun: i32, tm_zn: f64) -> Vec<QiblaEventResult> {
        self.rashdul_qiblat_bulan_opsi(tahun, tm_zn, false)
    }

    /// Sama dengan [`rashdul_qiblat_bulan`](Self::rashdul_qiblat_bulan), dengan opsi koreksi (opt-in).
    ///
    /// `koreksi = true`: mencari kulminasi atas Bulan di Makkah langsung dari sudut waktu Bulan (iterasi Newton),
    /// satu kejadian per kulminasi dalam tahun itu (UT). `false` = identik dengan Dart (kulminasi bawah).
    pub fn rashdul_qiblat_bulan_opsi(&mut self, tahun: i32, tm_zn: f64, koreksi: bool) -> Vec<QiblaEventResult> {
        if koreksi {
            return self.rashdul_qiblat_bulan_koreksi(tahun, tm_zn);
        }
        let lat_k = arah_kiblat_dms(21.0, 25.0, 21.02);
        let lon_k = arah_kiblat_dms(39.0, 49.0, 34.27);
        let tz_k = 3.0;

        let mut results = Vec::new();

        // CATATAN: selalu 366 hari (tahun non-kabisat ikut 1 Jan tahun berikutnya) — sama dengan Dart.
        for i in 1..=366 {
            let jd = JULIAN_DAY.kmjd(f64::from(i), 1.0, f64::from(tahun), 0.0, tz_k);

            let jde = jd + DYNAMICAL_TIME.delta_t(jd) / 86400.0;

            // HARUS dari JDE (sesuai VB)
            let tgl = atoi(&JULIAN_DAY.jdkm(jde, 0.0, "TGLM")) as i32;
            let bln = atoi(&JULIAN_DAY.jdkm(jde, 0.0, "BLNM")) as i32;
            let thn = atoi(&JULIAN_DAY.jdkm(jde, 0.0, "THNM")) as i32;

            // TRANSIT
            let trs = self.mn.moon_transit_rise_set(tgl, bln, thn, lon_k, lat_k, 10.0, tz_k, "TRANSIT", 3);

            let jd_transit = jd.floor() + 0.5 - 0.5 + (trs - tz_k) / 24.0;

            // PENTING: DeltaT pakai jd (bukan jd_transit)
            let dm = self.mn.moon_geocentric_declination(jd_transit + DYNAMICAL_TIME.delta_t(jd) / 86400.0, 0.0);

            let selisih = (dm - lat_k).abs();

            // FILTER seperti VB
            if selisih <= 0.5 {
                let tinggi = 90.0 - selisih;

                let jam_des = parse_float(&JULIAN_DAY.jdkm(jd_transit, tm_zn, "JAM DES"));

                results.push(QiblaEventResult { jd: jd_transit, jam_des, tinggi, deklinasi: dm });
            }
        }

        results
    }

    /// Kulminasi atas Bulan di Makkah sepanjang `tahun` (UT) yang deklinasinya ≤ 0,5° dari lintang Ka'bah.
    fn rashdul_qiblat_bulan_koreksi(&mut self, tahun: i32, tm_zn: f64) -> Vec<QiblaEventResult> {
        let lat_k = arah_kiblat_dms(21.0, 25.0, 21.02);
        let lon_k = arah_kiblat_dms(39.0, 49.0, 34.27);
        let lha_rate = 347.81; // laju rata-rata sudut waktu Bulan (°/hari)
        let wrap180 = |v: f64| (((v + 180.0) % 360.0) + 360.0) % 360.0 - 180.0;
        let lha = |mn: &mut MoonFunction, jd: f64| {
            wrap180(mn.moon_geocentric_greenwich_hour_angle(jd, DYNAMICAL_TIME.delta_t(jd)) + lon_k)
        };

        let start = JULIAN_DAY.kmjd(1.0, 1.0, f64::from(tahun), 0.0, 0.0);
        let end = JULIAN_DAY.kmjd(1.0, 1.0, f64::from(tahun + 1), 0.0, 0.0);
        let mut results: Vec<QiblaEventResult> = Vec::new();
        // Langkah 1 hari < 1 hari Bulan (24j 50m), jadi tidak ada kulminasi yang terlewat; duplikat dibuang.
        let mut jd0 = start;
        while jd0 < end {
            let mut jd = jd0 - lha(&mut self.mn, jd0) / lha_rate;
            for _ in 0..4 {
                jd -= lha(&mut self.mn, jd) / lha_rate;
            }
            jd0 += 1.0;
            if jd < start || jd >= end || results.iter().any(|e| (e.jd - jd).abs() < 0.5) {
                continue;
            }
            let dm = self.mn.moon_geocentric_declination(jd, DYNAMICAL_TIME.delta_t(jd));
            let selisih = (dm - lat_k).abs();
            if selisih <= 0.5 {
                let jam_des = parse_float(&JULIAN_DAY.jdkm(jd, tm_zn, "JAM DES"));
                results.push(QiblaEventResult { jd, jam_des, tinggi: 90.0 - selisih, deklinasi: dm });
            }
        }
        results.sort_by(|a, b| a.jd.total_cmp(&b.jd));
        results
    }
}
