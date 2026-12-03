use std::fmt;

use crate::dart::{clean_opt, dart_index, dart_str, dart_to_int, dart_trunc, js_str};
use crate::{MathFunction, TanggalHijriah};

const NM_HR_M: [&str; 7] = ["Senin", "Selasa", "Rabu", "Kamis", "Jum'at", "Sabtu", "Ahad"];
const NM_BLN_M: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];
const NM_HR_H: [&str; 7] = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Ahad"];
const NM_PS_H: [&str; 5] = ["Legi", "Pahing", "Pon", "Wage", "Kliwon"];

/// Nama bulan Hijriah (ejaan kanonik library), indeks 0 = Al-Muharram.
pub const NAMA_BULAN_HIJRIAH: [&str; 12] = [
    "Al-Muharram",
    "Shafar",
    "Rabiul Awwal",
    "Rabiul Akhir",
    "Jumadal Ula",
    "Jumadal Akhirah",
    "Rajab",
    "Syaban",
    "Ramadhan",
    "Syawal",
    "Zulqadah",
    "Zulhijjah",
];

/// Hasil [`JulianDay::jdkh`] / [`JulianDay::cjdnkh`] (API paritas Dart): angka untuk TGLH/BLNH/THNH, selain itu
/// teks. Untuk kode baru pakai [`JulianDay::jd_ke_hijriah`] yang mengembalikan [`TanggalHijriah`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum NilaiKalender {
    Angka(i32),
    Teks(String),
}

impl fmt::Display for NilaiKalender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NilaiKalender::Angka(n) => write!(f, "{n}"),
            NilaiKalender::Teks(s) => f.write_str(s),
        }
    }
}

/// Konversi kalender Masehi/Hijriah ↔ Julian Day (port `JulianDay` Dart).
///
/// ```
/// use persis_times::JulianDay;
/// let jd = JulianDay;
/// let x = jd.kmjd(2.0, 12.0, 2026.0, 19.5, 7.0);
/// assert_eq!(jd.jdkm(x, 7.0, ""), "Rabu, 2 Desember 2026");
/// assert_eq!(jd.jd_ke_hijriah(x, 7.0).format(), "Rabu, 21 Jumadal Akhirah 1448");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct JulianDay;

impl JulianDay {
    /// Kalender Masehi → Julian Day. `jam_des` = jam desimal lokal, `time_zone` = zona waktu (jam).
    /// Default Dart: `jam_des` 0, `time_zone` 0.
    pub fn kmjd(&self, tgl_m: f64, bln_m: f64, thn_m: f64, jam_des: f64, time_zone: f64) -> f64 {
        let dd = tgl_m + (jam_des - time_zone) / 24.0;
        let (mm, yy) = if bln_m > 2.0 { (bln_m, thn_m) } else { (bln_m + 12.0, thn_m - 1.0) };
        let bb = if thn_m + bln_m / 100.0 + tgl_m / 10000.0 >= 1582.1015 {
            let aa = (yy / 100.0).floor();
            2.0 - aa + (aa / 4.0).floor()
        } else {
            0.0
        };
        (365.25 * (yy + 4716.0)).floor() + (30.6001 * (mm + 1.0)).floor() + dd + bb - 1524.5
    }

    /// Julian Day → kalender Masehi.
    ///
    /// `opt_result`: "TGLM", "BLNM", "THNM", "NMBLNM", "NMHRM", "THNMHYNS", "THNMAYNS", "JAMDES", "FRACDAY";
    /// default (mis. "") `"Hari, tgl Bulan tahun"`. Default Dart: `tm_zn` 0, `opt_result` "".
    pub fn jdkm(&self, jd: f64, tm_zn: f64, opt_result: &str) -> String {
        let cjd = jd + 0.5 + tm_zn / 24.0;
        let cjdn = cjd.floor();
        let frac_d = cjd - cjdn;

        let alpha = ((cjdn - 1867216.25) / 36524.25).floor();
        let beta = 1.0 + alpha - (alpha / 4.0).floor();
        let gc = if cjdn >= 2299161.0 { beta } else { 0.0 };

        let a = cjdn + gc;
        let b = a + 1524.0;
        let c = ((b - 122.1) / 365.25).floor();
        let d = (365.25 * c).floor();
        let e = ((b - d) / 30.6001).floor();

        let tgl_m = b - d - (30.6001 * e).floor();
        let bln_m = if e < 14.0 { e - 1.0 } else { e - 13.0 };
        let thn_m = if bln_m > 2.0 { c - 4716.0 } else { c - 4715.0 };

        let jam_des = frac_d * 24.0;

        let no_hr_m = cjdn - 7.0 * (cjdn / 7.0).floor();
        let nm_hr = NM_HR_M[dart_index(no_hr_m)];
        let nm_bln = NM_BLN_M[dart_index(bln_m) - 1];

        let tgl = js_str(dart_trunc(tgl_m));
        let thn = js_str(dart_trunc(thn_m));

        match clean_opt(opt_result).as_str() {
            "TGLM" | "TGL" => tgl,
            "BLNM" | "BLN" => js_str(dart_trunc(bln_m)),
            "THNM" | "THN" => thn,
            "NMBLNM" | "BULAN" => nm_bln.to_string(),
            "NMHRM" | "HARI" | "HR" => nm_hr.to_string(),
            "THNMHYNS" => {
                if thn_m > 0.0 {
                    format!("{nm_hr}, {tgl} {nm_bln} {thn} M")
                } else {
                    format!("{nm_hr}, {tgl} {nm_bln} {} SM", js_str(dart_trunc(thn_m.abs()) + 1.0))
                }
            }
            "THNMAYNS" => {
                if thn_m > 0.0 {
                    format!("{nm_hr}, {tgl} {nm_bln} +{thn}")
                } else {
                    format!("{nm_hr}, {tgl} {nm_bln} {thn}")
                }
            }
            "JAMDES" | "JAMDESIMAL" | "JAMD" => dart_str(jam_des),
            "FRACDAY" | "PECAHANHARI" => dart_str(frac_d),
            _ => format!("{nm_hr}, {tgl} {nm_bln} {thn}"),
        }
    }

    /// JD + ΔT (detik). Default Dart: `delta_t` 0.
    pub fn jde(&self, jd: f64, delta_t: f64) -> f64 {
        jd + delta_t / 86400.0
    }

    pub fn jc(&self, jd: f64) -> f64 {
        (jd - 2451545.0) / 36525.0
    }

    pub fn jce(&self, jde: f64) -> f64 {
        (jde - 2451545.0) / 36525.0
    }

    pub fn jm(&self, jc: f64) -> f64 {
        jc / 10.0
    }

    pub fn jme(&self, jce: f64) -> f64 {
        jce / 10.0
    }

    /// Julian Day → kalender Hijriah (aritmetik/urfi), API paritas Dart. Untuk kode baru pakai
    /// [`jd_ke_hijriah`](Self::jd_ke_hijriah).
    ///
    /// `opt_result`: "" (string lengkap), "HRH"/"NHRH", "TGLH", "BLNH", "NMBLNH", "THNH".
    pub fn jdkh(&self, jd: f64, time_zone: f64, h_cal_e: f64, h_cal_l: f64, opt_result: &str) -> NilaiKalender {
        let h = self.hijriah_dari_jd(jd, time_zone, h_cal_e, h_cal_l);
        match clean_opt(opt_result).as_str() {
            "NHRH" | "HRH" => NilaiKalender::Teks(h.nama_hari),
            "TGLH" | "TGL" => NilaiKalender::Angka(h.tanggal),
            "BLNH" | "BLN" => NilaiKalender::Angka(h.bulan),
            "NMBLNH" => NilaiKalender::Teks(h.nama_bulan),
            "THNH" | "THN" => NilaiKalender::Angka(h.tahun),
            _ => NilaiKalender::Teks(h.format()),
        }
    }

    /// Julian Day → tanggal Hijriah aritmetik (urfi), dengan epoch Jumat 16 Juli 622 M dan pola kabisat 2.
    /// `time_zone` (jam) menentukan hari lokal.
    pub fn jd_ke_hijriah(&self, jd: f64, time_zone: f64) -> TanggalHijriah {
        self.hijriah_dari_jd(jd, time_zone, 2.0, 2.0)
    }

    /// Seperti [`jd_ke_hijriah`](Self::jd_ke_hijriah) dengan epoch (`h_cal_e`: 1 = Kamis 15 Juli 622 M,
    /// 2 = Jumat 16 Juli 622 M) dan pola tahun kabisat (`h_cal_l` 1–4) pilihan.
    pub fn jd_ke_hijriah_dengan(&self, jd: f64, time_zone: f64, h_cal_e: i32, h_cal_l: i32) -> TanggalHijriah {
        self.hijriah_dari_jd(jd, time_zone, f64::from(h_cal_e), f64::from(h_cal_l))
    }

    fn hijriah_dari_jd(&self, jd: f64, time_zone: f64, h_cal_e: f64, h_cal_l: f64) -> TanggalHijriah {
        let cjdn = (jd + 0.5 + time_zone / 24.0).floor();
        hijriah(cjdn, h_cal_e, h_cal_l, dart_index(MathFunction.modulo(cjdn, 7.0)))
    }

    /// Kalender Hijriah (aritmetik) → Chronological Julian Day Number.
    pub fn khcjdn(&self, h_cal_d: f64, h_cal_m: f64, h_cal_y: f64, h_cal_e: f64, h_cal_l: f64) -> f64 {
        let dlt_d = hijri_epoch(h_cal_e);
        let ly_cor = hijri_leap_year_correction(h_cal_l);
        let h_cal_dn = ((10631.0 * h_cal_y - 10631.0 + ly_cor) / 30.0).floor()
            + ((325.0 * h_cal_m - 320.0) / 11.0).floor()
            + (h_cal_d - 1.0);
        dart_trunc(h_cal_dn + dlt_d)
    }

    /// Chronological Julian Day Number → kalender Hijriah (aritmetik), API paritas Dart. Untuk kode baru pakai
    /// [`cjdn_ke_hijriah`](Self::cjdn_ke_hijriah).
    ///
    /// `opt_result`: "TGLH", "BLNH", "THNH" (angka), "NMBLNH", "NMHRH", "PASARAN" (teks). Default Dart: `h_cal_e` 2,
    /// `h_cal_l` 2, `opt_result` " ".
    pub fn cjdnkh(&self, cjdn: f64, h_cal_e: f64, h_cal_l: f64, opt_result: &str) -> NilaiKalender {
        let h = self.hijriah_dari_cjdn(cjdn, h_cal_e, h_cal_l);
        match clean_opt(opt_result).as_str() {
            "TGLH" | "TGL" => NilaiKalender::Angka(h.tanggal),
            "BLNH" | "BLN" => NilaiKalender::Angka(h.bulan),
            "THNH" | "THN" => NilaiKalender::Angka(h.tahun),
            "NMBLNH" | "BULAN" => NilaiKalender::Teks(h.nama_bulan),
            "NMHRH" | "HARI" | "HR" => NilaiKalender::Teks(h.nama_hari),
            "NMPSM" | "PASARAN" | "PS" => NilaiKalender::Teks(h.pasaran),
            _ => NilaiKalender::Teks(format!("{}, {}, {}, {}", h.nama_hari, h.tanggal, h.nama_bulan, h.tahun)),
        }
    }

    /// Chronological Julian Day Number → tanggal Hijriah aritmetik (urfi), epoch Jumat 16 Juli 622 M, pola
    /// kabisat 2.
    pub fn cjdn_ke_hijriah(&self, cjdn: f64) -> TanggalHijriah {
        self.hijriah_dari_cjdn(cjdn, 2.0, 2.0)
    }

    /// Seperti [`cjdn_ke_hijriah`](Self::cjdn_ke_hijriah) dengan epoch (1/2) dan pola kabisat (1–4) pilihan.
    pub fn cjdn_ke_hijriah_dengan(&self, cjdn: f64, h_cal_e: i32, h_cal_l: i32) -> TanggalHijriah {
        self.hijriah_dari_cjdn(cjdn, f64::from(h_cal_e), f64::from(h_cal_l))
    }

    fn hijriah_dari_cjdn(&self, cjdn: f64, h_cal_e: f64, h_cal_l: f64) -> TanggalHijriah {
        hijriah(cjdn, h_cal_e, h_cal_l, dart_index(cjdn - 7.0 * (cjdn / 7.0).floor()))
    }
}

/// epoch: 1 → Kamis 15 Juli 622 M; 2 (default) → Jumat 16 Juli 622 M.
fn hijri_epoch(h_cal_e: f64) -> f64 {
    if h_cal_e == 1.0 { 1948439.0 } else { 1948440.0 }
}

/// Koreksi tahun kabisat Hijriah (pola 1..4).
fn hijri_leap_year_correction(h_cal_l: f64) -> f64 {
    if h_cal_l == 1.0 {
        15.0
    } else if h_cal_l == 3.0 {
        11.0
    } else if h_cal_l == 4.0 {
        9.0
    } else {
        14.0
    }
}

/// Inti jdkh/cjdnkh. Indeks hari dihitung pemanggil karena kedua fungsi Dart memakai rumus modulo berbeda.
fn hijriah(cjdn: f64, h_cal_e: f64, h_cal_l: f64, no_hr_h: usize) -> TanggalHijriah {
    let mf = MathFunction;
    let dlt_d = hijri_epoch(h_cal_e);
    let ly_cor = hijri_leap_year_correction(h_cal_l);

    let h_cal_dn = cjdn - dlt_d;
    let x2 = ((30.0 * h_cal_dn + 29.0 - ly_cor) / 10631.0).floor();
    let r2 = mf.modulo(30.0 * h_cal_dn + 29.0 - ly_cor, 10631.0);
    let x1 = ((11.0 * (r2 / 30.0).floor() + 5.0) / 325.0).floor();
    let r1 = mf.modulo(11.0 * (r2 / 30.0).floor() + 5.0, 325.0);

    let h_cal_d = dart_to_int((r1 / 11.0).floor() + 1.0) as i32;
    let h_cal_m = dart_to_int(x1) as i32 + 1;
    let h_cal_y = dart_to_int(x2) as i32 + 1;
    let no_ps_h = dart_index(cjdn - 5.0 * (cjdn / 5.0).floor());

    TanggalHijriah {
        tanggal: h_cal_d,
        bulan: h_cal_m,
        tahun: h_cal_y,
        nama_bulan: NAMA_BULAN_HIJRIAH[(h_cal_m - 1) as usize].to_string(),
        nama_hari: NM_HR_H[no_hr_h].to_string(),
        pasaran: NM_PS_H[no_ps_h].to_string(),
    }
}
