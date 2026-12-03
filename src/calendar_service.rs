use crate::dart::{atoi, parse_float};
use crate::{DynamicalTime, JulianDay, Lokasi, Lokasi2, MathFunction, MoonFunction, SunFunction};

/// Port `CalendarService` (persis_times/lib/src/service/calendar_service.dart).
///
/// `abq_*` mengembalikan JD (pukul 00 lokal → dibulatkan ke atas) awal bulan Hijriah; `service_kalender_hijriah_*`
/// mengonversi tanggal Masehi → string `"<Hari, tgl Bulan tahun> M | <tgl> <Bulan Hijriah> <tahun> H"`.
///
/// `Default` siap dipakai. Menyimpan class bercache (cache disimpan per nilai), jadi method memakai `&mut self`.
#[derive(Debug, Default, Clone)]
pub struct CalendarService {
    // CATATAN Rust: field Ml/Mb/Md Dart/Go tidak pernah dipakai CalendarService, jadi tidak disalin.
    sn: SunFunction,
    mo: MoonFunction,
}

const JUL_DAY: JulianDay = JulianDay;
const DY_TME: DynamicalTime = DynamicalTime;
const MF: MathFunction = MathFunction;

/// Ejaan CalendarService Dart ("Syawwal", beda dari [`NAMA_BULAN_HIJRIAH`](crate::NAMA_BULAN_HIJRIAH) "Syawal").
const CALENDAR_SERVICE_NAMA_BULAN_HIJRIAH: [&str; 12] = [
    "Al-Muharram",
    "Shafar",
    "Rabiul Awwal",
    "Rabiul Akhir",
    "Jumadal Ula",
    "Jumadal Akhirah",
    "Rajab",
    "Syaban",
    "Ramadhan",
    "Syawwal",
    "Zulqadah",
    "Zulhijjah",
];

/// d + m/60 + s/3600 dihitung di f64 kiri-ke-kanan seperti Java.
fn dms(d: f64, m: f64, s: f64) -> f64 {
    d + m / 60.0 + s / 3600.0
}

/// Titik acuan Turki/KHGT (urutan dipakai: berhenti pada titik pertama yang memenuhi).
const LOKASI_TURKI: [Lokasi2; 25] = {
    const fn l(g_lat: f64, g_lon: f64, tm_zn: f64) -> Lokasi2 {
        Lokasi2 { g_lat, g_lon, tm_zn }
    }
    [
        l(65.0, -166.7, -9.0),
        l(54.47, -164.91, -9.0),
        l(60.0, -139.6304, -9.0),
        l(55.9182, -133.8442, -8.0),
        l(50.0, -127.45, -8.0),
        l(47.0, -124.21, -8.0),
        l(34.0, -118.92, -8.0),
        l(33.0, -117.33, -8.0),
        l(20.0, -105.5555, -6.0),
        l(14.0, -91.557, -6.0),
        l(13.0, -87.62, -6.0),
        l(9.0, -83.65, -6.0),
        l(7.25, -80.9333, -5.0),
        l(7.0, -77.692, -5.0),
        l(3.0, -77.674, -5.0),
        l(0.0, -80.1, -5.0),
        l(-3.0, -79.83, -5.0),
        l(-8.0, -79.235, -5.0),
        l(-16.0, -74.0254, -4.0),
        l(-24.0, -70.5235, -4.0),
        l(-32.0, -71.5397, -4.0),
        l(-40.0, -73.726, -4.0),
        l(-44.0, -73.2683, -3.0),
        l(-49.0, -75.6755, -3.0),
        l(-55.9385, -67.2877, -3.0),
    ]
};

/// JD → CJDN (Chronological Julian Day Number, hari kalender tengah malam–tengah malam).
fn jd_to_cjdn(jd: f64) -> f64 {
    (jd + 0.5).floor()
}

/// CJDN → JD (untuk tampilan).
fn cjdn_to_jd(cjdn: f64) -> f64 {
    cjdn - 0.5
}

impl CalendarService {
    /// Nama bulan Hijriah versi CalendarService (Java: field `namaBulanHijriah`). Salinan baru setiap pemanggilan.
    pub fn nama_bulan_hijriah(&self) -> Vec<String> {
        CALENDAR_SERVICE_NAMA_BULAN_HIJRIAH.iter().map(|s| s.to_string()).collect()
    }

    /// Hisab awal bulan Hijriah menurut MABIMS (tinggi ≥ 3°, elongasi ≥ 6,4°) di 6 titik Indonesia.
    pub fn abq_mabims(&mut self, bln_h: i32, thn_h: i32) -> f64 {
        let lokasi = [
            // A. Empat titik paling barat (utara–selatan)
            Lokasi { g_lat: dms(5.0, 54.0, 26.32), g_lon: dms(95.0, 13.0, 1.01), tm_zn: 7.0 }, // 1. Sabang, Banda Aceh
            Lokasi { g_lat: -dms(5.0, 22.0, 28.8), g_lon: dms(102.0, 13.0, 54.86), tm_zn: 7.0 }, // 2. Enggano
            Lokasi { g_lat: dms(4.0, 47.0, 45.14), g_lon: dms(108.0, 1.0, 16.46), tm_zn: 7.0 }, // 3. Natuna
            Lokasi { g_lat: -dms(7.0, 4.0, 26.1), g_lon: dms(106.0, 31.0, 53.71), tm_zn: 7.0 }, // 4. Cibeas, Jawa Barat
            // B. Poros tengah (selatan–utara)
            Lokasi { g_lat: -dms(8.0, 50.0, 59.7), g_lon: dms(115.0, 9.0, 41.73), tm_zn: 8.0 }, // 5. Pecatu, Bali
            Lokasi { g_lat: dms(4.0, 9.0, 9.62), g_lon: dms(117.0, 42.0, 3.47), tm_zn: 8.0 },   // 6. Sebatik, Kaltara
        ];

        // Dart membuat instance lokal baru (membayangi field); hasilnya sama.
        let mut sn = SunFunction::default();
        let mut mo = MoonFunction::default();

        let jd_nm = mo.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtimak");
        let del_t = DY_TME.delta_t(jd_nm);
        let jd_nm2 = mo.geocentric_conjunction(bln_h, thn_h, del_t, "Ijtimak");

        let mut ir_mabims = 2; // default, diganti bila syarat terpenuhi
        let mut jd_gs_base = sn.jd_ghurub_syams(jd_nm2, lokasi[0].g_lat, lokasi[0].g_lon, 10.0, lokasi[0].tm_zn);
        let mut tm_zn_base = lokasi[0].tm_zn;

        for loc in &lokasi {
            let jd_gs = sn.jd_ghurub_syams(jd_nm2, loc.g_lat, loc.g_lon, 10.0, loc.tm_zn);
            let t_hlal00 = mo.moon_topocentric_altitude(jd_gs, del_t, loc.g_lon, loc.g_lat, 10.0, 1010.0, 10.0, "htoc");
            let elong00 = mo.moon_sun_geocentric_elongation(jd_gs, del_t);

            if elong00 >= 6.4 && t_hlal00 >= 3.0 {
                ir_mabims = 1;
                jd_gs_base = jd_gs; // pakai ghurub lokasi yang memenuhi syarat
                tm_zn_base = loc.tm_zn;
                break;
            }
        }

        let jd_abq_mabims =
            MF.floor(jd_gs_base + 0.5 + tm_zn_base / 24.0) - 0.5 + tm_zn_base / 24.0 + f64::from(ir_mabims);

        jd_abq_mabims.ceil()
    }

    /// Hisab awal bulan Hijriah menurut Wujudul Hilal (Yogyakarta).
    pub fn abq_wujudul_hilal(&mut self, bln_h: i32, thn_h: i32) -> f64 {
        let g_lon = dms(110.0, 21.0, 0.0);
        let g_lat = -dms(7.0, 48.0, 0.0);
        let tm_zn = 7.0;
        let elev = 30.0;

        let jd_nm = self.mo.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtimak");
        let del_t = DY_TME.delta_t(jd_nm);
        let jd_nm2 = self.mo.geocentric_conjunction(bln_h, thn_h, del_t, "Ijtimak");

        let jd_gs = self.sn.jd_ghurub_syams(jd_nm2, g_lat, g_lon, elev, tm_zn);
        // CATATAN: ghurub memakai elev 30 m, tetapi tinggi hilal memakai elev 10 m (sesuai Dart).
        let t_hlal00 = self.mo.moon_topocentric_altitude(jd_gs, del_t, g_lon, g_lat, 10.0, 1010.0, 10.0, "htou");

        let mut wh = 2;

        if t_hlal00 > 0.0 && jd_nm2 < jd_gs {
            wh = 1;
        }

        let jd_abq_wh = MF.floor(jd_gs + 0.5 + tm_zn / 24.0) - 0.5 + tm_zn / 24.0 + f64::from(wh);

        jd_abq_wh.ceil()
    }

    /// Hisab awal bulan Hijriah menurut kalender Ummul Qura (Makkah: Bulan terbenam setelah Matahari).
    pub fn abq_ummul_qura(&mut self, bln_h: i32, thn_h: i32) -> f64 {
        let g_lon = dms(39.0, 49.0, 34.27);
        let g_lat = dms(21.0, 25.0, 21.02);
        let tm_zn = 3.0;
        let elev = 304.0;

        let jd_nm = self.mo.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtimak");
        let del_t = DY_TME.delta_t(jd_nm);
        let jd_nm2 = self.mo.geocentric_conjunction(bln_h, thn_h, del_t, "Ijtimak");
        let jd_gs = self.sn.jd_ghurub_syams(jd_nm2, g_lat, g_lon, elev, tm_zn);

        let tgl_m = atoi(&JUL_DAY.jdkm(jd_gs, tm_zn, "TGLM")) as i32; // tanggal LCT
        let bln_m = atoi(&JUL_DAY.jdkm(jd_gs, tm_zn, "BLNM")) as i32; // bulan LCT
        let thn_m = atoi(&JUL_DAY.jdkm(jd_gs, tm_zn, "THNM")) as i32; // tahun LCT

        let moon_set = self.mo.moon_transit_rise_set(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn, "SET", 2);

        let sun_set = parse_float(&JUL_DAY.jdkm(jd_gs, tm_zn, "JAMDES"));

        // CATATAN: bila Bulan tidak terbenam, moonTransitRiseSet = 0 → dianggap "terbenam sebelum Matahari".
        let mut u_q = 2;
        if moon_set > sun_set && jd_nm2 < jd_gs {
            u_q = 1;
        }

        let jd_abq_uq = MF.floor(jd_gs + 0.5 + tm_zn / 24.0) - 0.5 + tm_zn / 24.0 + f64::from(u_q);

        jd_abq_uq.ceil()
    }

    /// Hisab awal bulan Hijriah menurut Turki/KHGT (tinggi ≥ 5°, elongasi ≥ 8° sebelum 00 UT).
    pub fn abq_turki(&mut self, bln_h: i32, thn_h: i32) -> f64 {
        // 1. Ijtimak
        let jd_nm = self.mo.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtimak"); // UT
        let d_t = DY_TME.delta_t(jd_nm);
        let jd_nm2 = self.mo.geocentric_conjunction(bln_h, thn_h, d_t, "Ijtimak"); // UT + ΔT

        // 2. Batas 00 UT hari berikutnya
        let jd0_ut_next_day = (jd_nm2 + 0.5).floor() - 0.5 + 1.0;

        // 3. Loop lokasi
        let mut ir_turki = 2;
        let mut is_before00_ut = false;
        let mut is_after00_ut = false;

        for loc in &LOKASI_TURKI {
            // CATATAN: ghurub dihitung dari jdNM (tanpa ΔT), bukan jdNM2 — sesuai Dart.
            let jd_gs = self.sn.jd_ghurub_syams2(jd_nm, loc.g_lat, loc.g_lon, 0.0, loc.tm_zn);
            let t_hlal = self.mo.moon_geocentric_altitude(jd_gs, d_t, loc.g_lon, loc.g_lat);
            let elong = self.mo.moon_sun_geocentric_elongation(jd_gs, d_t);

            if elong >= 8.0 && t_hlal >= 5.0 {
                if jd_gs < jd0_ut_next_day {
                    // Terpenuhi sebelum 00 UT → langsung keluar
                    is_before00_ut = true;
                    ir_turki = 1;
                    break;
                }
                // Terpenuhi setelah 00 UT → catat, lanjut loop
                is_after00_ut = true;
            }
        }

        // 4. Cadangan: cek fajar New Zealand
        if !is_before00_ut && is_after00_ut {
            let jd_fp = (jd_nm2 + 0.5).floor() - 0.5 + 17.0 / 24.0;

            let lon_nz = dms(174.0, 48.0, 0.0); // 174.8°
            let lat_nz = -dms(41.0, 19.0, 0.0); // -41.317°
            let tz_nz = 12.0;

            let kwd = (lon_nz - tz_nz * 15.0) / 15.0;

            let dek = self.sn.sun_geocentric_declination(jd_fp, 0.0);
            let eqt = self.sn.equation_of_time(jd_fp, 0.0);

            let hm_f = -18.0;

            let h_am = MF.deg(
                ((MF.rad(hm_f).sin() - MF.rad(lat_nz).sin() * MF.rad(dek).sin())
                    / (MF.rad(lat_nz).cos() * MF.rad(dek).cos()))
                .acos(),
            );

            let awf = 12.0 - eqt - h_am / 15.0 - kwd;

            let awf_utc = MF.modulo(awf - 12.0, 24.0);

            let jd_f_utc = (jd_nm2 + 0.5).floor() - 0.5 + awf_utc / 24.0;

            ir_turki = if jd_nm2 < jd_f_utc { 1 } else { 2 };
        }

        // 5. ABQ akhir
        (jd_nm2 + 0.5).floor() + f64::from(ir_turki)
    }

    /// Masehi → Hijriah menurut kriteria MABIMS.
    pub fn service_kalender_hijriah_mabims(&mut self, tgl_m: i32, bln_m: i32, thn_m: i32) -> String {
        self.service_kalender(tgl_m, bln_m, thn_m, Self::abq_mabims)
    }

    /// Masehi → Hijriah menurut Wujudul Hilal.
    pub fn service_kalender_hijriah_wh(&mut self, tgl_m: i32, bln_m: i32, thn_m: i32) -> String {
        self.service_kalender(tgl_m, bln_m, thn_m, Self::abq_wujudul_hilal)
    }

    /// Masehi → Hijriah menurut Ummul Qura.
    pub fn service_kalender_hijriah_uq(&mut self, tgl_m: i32, bln_m: i32, thn_m: i32) -> String {
        self.service_kalender(tgl_m, bln_m, thn_m, Self::abq_ummul_qura)
    }

    /// Masehi → Hijriah menurut Turki/KHGT.
    pub fn service_kalender_hijriah_turki(&mut self, tgl_m: i32, bln_m: i32, thn_m: i32) -> String {
        self.service_kalender(tgl_m, bln_m, thn_m, Self::abq_turki)
    }

    /// Badan bersama keempat `service_kalender_hijriah_*` (di Dart ditulis berulang, identik kecuali fungsi abq*
    /// yang dipakai).
    ///
    /// CATATAN Go: Dart/Java memanggil abq* lewat instance global `ab`; di sini lewat receiver yang sama. Cache
    /// hanya menyimpan hasil terakhir per jde, jadi nilainya sama.
    fn service_kalender(&mut self, tgl_m: i32, bln_m: i32, thn_m: i32, abq: fn(&mut Self, i32, i32) -> f64) -> String {
        let jd = JUL_DAY.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), 0.0, 0.0);
        let jd_target = jd_to_cjdn(jd);

        let thn_h = JUL_DAY.cjdn_ke_hijriah(jd_to_cjdn(jd)).tahun;

        let mut abq_list = Vec::with_capacity(15);

        // Buffer di awal dan akhir agar semua tanggal ter-cover
        abq_list.push(abq(self, 12, thn_h - 1)); // Zulhijjah tahun lalu

        for bln_h in 1..=12 {
            abq_list.push(abq(self, bln_h, thn_h));
        }

        abq_list.push(abq(self, 1, thn_h + 1)); // Muharram tahun depan
        abq_list.push(abq(self, 2, thn_h + 1)); // Safar tahun depan (batas akhir)

        // Loop hari dari tiap ABQ ke ABQ berikutnya
        for i in 0..abq_list.len() - 1 {
            let cjdn_start = jd_to_cjdn(abq_list[i]);
            let cjdn_end = jd_to_cjdn(abq_list[i + 1]);

            // Pemetaan indeks ke bulan/tahun Hijriah
            let bln_h = match i {
                0 => 12,
                13 => 1,
                14 => 2,
                _ => i,
            };
            let thn_hij = match i {
                0 => thn_h - 1,
                13.. => thn_h + 1,
                _ => thn_h,
            };

            let nama_bln_h = CALENDAR_SERVICE_NAMA_BULAN_HIJRIAH[bln_h - 1];

            let mut nomor_urut = 1;
            let mut cjdn = cjdn_start;
            while cjdn < cjdn_end {
                if cjdn == jd_target {
                    return format!(
                        "{} M | {} {} {} H",
                        JUL_DAY.jdkm(cjdn_to_jd(cjdn), 0.0, ""),
                        nomor_urut,
                        nama_bln_h,
                        thn_hij
                    );
                }
                nomor_urut += 1;
                cjdn += 1.0;
            }
        }

        "Tidak ditemukan".to_string()
    }
}
