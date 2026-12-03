use std::panic::{self, AssertUnwindSafe};

use crate::dart::atoi;
use crate::{
    CalendarService, Ihtiyath, JulianDay, PrayerMethod, SalatDailyResult, SalatHarian, SalatStatus, SalatValue,
    TanggalSipil, WaktuSalat,
};

const JULIAN_DAY: JulianDay = JulianDay;

/// Satu nilai waktu di [`SalatRangeRow`]: jam desimal bila normal, selain itu status (di JSON berupa nama status
/// Dart, mis. `"up"`). Padanan `any` Go (`float64` atau `string`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum SalatRangeValue {
    /// Jam desimal waktu lokal.
    Waktu(f64),
    /// Status tidak normal.
    Status(SalatStatus),
}

impl SalatRangeValue {
    fn dari(v: SalatValue) -> SalatRangeValue {
        match v.time {
            Some(t) if v.is_normal() => SalatRangeValue::Waktu(t),
            _ => SalatRangeValue::Status(v.status),
        }
    }
}

/// Satu baris [`SalatService::get_salat_range`] (Dart: `Map` berkunci jd, subuh, …, nisfuLail).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SalatRangeRow {
    pub jd: f64,
    pub subuh: SalatRangeValue,
    pub syuruk: SalatRangeValue,
    pub duha: SalatRangeValue,
    pub zuhur: SalatRangeValue,
    pub asar: SalatRangeValue,
    pub magrib: SalatRangeValue,
    pub isya: SalatRangeValue,
    pub nisfu_lail: SalatRangeValue,
}

/// Port `SalatService` (persis_times/lib/src/service/salat_service.dart).
///
/// Untuk kode baru, pakai API bertipe dengan [`Ihtiyath`] dan [`TanggalSipil`]:
///
/// ```
/// use persis_times::{Ihtiyath, PrayerMethod, SalatService, TanggalSipil};
/// let salat = SalatService;
/// let hari = salat.waktu_salat_harian_tanggal(TanggalSipil::new(2026, 12, 2), 106.8456, -6.2088, 8.0, 7.0,
///     &PrayerMethod::PERSATUAN_ISLAM, Ihtiyath { subuh: 2, magrib: 2, ..Default::default() });
/// assert!(hari.magrib.is_normal());
/// let jadwal = salat.jadwal_salat(TanggalSipil::new(2026, 12, 1), TanggalSipil::new(2026, 12, 3), 106.8456,
///     -6.2088, 8.0, 7.0, &PrayerMethod::KEMENAG_RI, Ihtiyath::default());
/// assert_eq!(jadwal.len(), 3);
/// ```
///
/// [`waktu_salat_harian`](SalatService::waktu_salat_harian) (8 parameter `ihty*`) dan
/// [`get_salat_range`](SalatService::get_salat_range) adalah API paritas Dart (urutan parameter sama dengan TS).
/// Tanpa state: setiap pemanggilan membuat `WaktuSalat`/`CalendarService` sendiri.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SalatService;

fn apply_ihtiyath(ws: &WaktuSalat, value: SalatValue, iht: i32) -> SalatValue {
    match value.time {
        Some(t) if value.status == SalatStatus::Normal => {
            SalatValue { time: Some(ws.ihtiyath_shalat(t, iht)), status: SalatStatus::Normal }
        }
        _ => value,
    }
}

impl SalatService {
    /// Waktu salat harian (API paritas).
    ///
    /// `prayer_method` = opsi hm Subuh dan Isya. `ihty*` `None` = 0 menit. `ihty_duha` diabaikan (Dart memakai
    /// `ihty_syuruk` untuk Duha); `ihty_nisfu` diabaikan (Dart memakai `ihty_magrib` untuk Nisfu Lail).
    /// `is_ramadan` `None` = deteksi otomatis dari tanggal (hanya dipakai untuk metode yang Isya-nya berbasis
    /// interval setelah Magrib, mis. Ummul Qura). Default Dart: semua `ihty*` dan `is_ramadan` null.
    #[allow(clippy::too_many_arguments)]
    pub fn waktu_salat_harian(
        &self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        prayer_method: &PrayerMethod,
        ihty_subuh: Option<i32>,
        ihty_syuruk: Option<i32>,
        ihty_duha: Option<i32>,
        ihty_zuhur: Option<i32>,
        ihty_asar: Option<i32>,
        ihty_magrib: Option<i32>,
        ihty_isya: Option<i32>,
        ihty_nisfu: Option<i32>,
        is_ramadan: Option<bool>,
    ) -> SalatDailyResult {
        let _ = (ihty_duha, ihty_nisfu);
        let mut ws = WaktuSalat::default();

        let v = ws.subuh(tgl_m, bln_m, thn_m, g_lon, g_lat, tm_zn, Some(prayer_method.hm_subuh));
        let subuh = apply_ihtiyath(&ws, v, ihty_subuh.unwrap_or(0));
        let v = ws.syuruk(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn);
        let syuruk = apply_ihtiyath(&ws, v, ihty_syuruk.unwrap_or(0));
        // CATATAN: Dart memakai ihtySyuruk untuk Duha (ihtyDuha diabaikan).
        let v = ws.duha(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn);
        let duha = apply_ihtiyath(&ws, v, ihty_syuruk.unwrap_or(0));

        let v = ws.zuhur(tgl_m, bln_m, thn_m, g_lon, tm_zn);
        let zuhur = apply_ihtiyath(&ws, v, ihty_zuhur.unwrap_or(0));
        let v = ws.asar(tgl_m, bln_m, thn_m, g_lon, g_lat, tm_zn);
        let asar = apply_ihtiyath(&ws, v, ihty_asar.unwrap_or(0));
        let v = ws.magrib(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn);
        let magrib = apply_ihtiyath(&ws, v, ihty_magrib.unwrap_or(0));

        // ISYA
        // - Metode berbasis sudut: dari ketinggian Matahari (hmIsya).
        // - Metode berbasis interval (Ummul Qura): Magrib + 90 menit, atau + 120 menit saat Ramadan.
        let isya = if let Some(menit_biasa) = prayer_method.isya_menit_setelah_magrib {
            // Magrib mentah (sebelum ihtiyath), supaya tepat 90/120 menit.
            let magrib_raw = ws.magrib(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn);
            match magrib_raw.time {
                Some(t) if magrib_raw.is_normal() => {
                    let ramadan = match is_ramadan {
                        Some(r) => r,
                        None => self.is_ramadan_malam(tgl_m, bln_m, thn_m),
                    };
                    let mut menit = menit_biasa;
                    if ramadan {
                        if let Some(m) = prayer_method.isya_menit_setelah_magrib_ramadan {
                            menit = m;
                        }
                    }
                    apply_ihtiyath(
                        &ws,
                        SalatValue { time: Some(t + f64::from(menit) / 60.0), status: SalatStatus::Normal },
                        ihty_isya.unwrap_or(0),
                    )
                }
                _ => magrib_raw,
            }
        } else {
            let v = ws.isya(tgl_m, bln_m, thn_m, g_lon, g_lat, tm_zn, Some(prayer_method.hm_isya));
            apply_ihtiyath(&ws, v, ihty_isya.unwrap_or(0))
        };

        // CATATAN: Dart memakai ihtyMagrib untuk Nisfu Lail (ihtyNisfu diabaikan).
        let v = ws.nisfu_lail(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn, prayer_method);
        let nisfu_lail = apply_ihtiyath(&ws, v, ihty_magrib.unwrap_or(0));

        SalatDailyResult { subuh, syuruk, duha, zuhur, asar, magrib, isya, nisfu_lail }
    }

    /// Waktu salat harian dengan [`Ihtiyath`] (`Ihtiyath::default()` = tanpa ihtiyath).
    ///
    /// `is_ramadan` `None` = deteksi otomatis; hanya berpengaruh untuk metode yang Isya-nya berbasis interval
    /// setelah Magrib (mis. Ummul Qura: 90 menit, 120 menit saat Ramadan).
    #[allow(clippy::too_many_arguments)]
    pub fn waktu_salat_harian_ihtiyath(
        &self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        prayer_method: &PrayerMethod,
        ihtiyath: Ihtiyath,
        is_ramadan: Option<bool>,
    ) -> SalatDailyResult {
        self.harian(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn, prayer_method, ihtiyath, is_ramadan)
    }

    /// Waktu salat harian untuk `tanggal` dengan [`Ihtiyath`]; Ramadan dideteksi otomatis.
    #[allow(clippy::too_many_arguments)]
    pub fn waktu_salat_harian_tanggal(
        &self,
        tanggal: TanggalSipil,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        prayer_method: &PrayerMethod,
        ihtiyath: Ihtiyath,
    ) -> SalatDailyResult {
        self.harian(
            tanggal.tanggal,
            tanggal.bulan,
            tanggal.tahun,
            g_lon,
            g_lat,
            elev,
            tm_zn,
            prayer_method,
            ihtiyath,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn harian(
        &self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        prayer_method: &PrayerMethod,
        i: Ihtiyath,
        is_ramadan: Option<bool>,
    ) -> SalatDailyResult {
        self.waktu_salat_harian(
            tgl_m,
            bln_m,
            thn_m,
            g_lon,
            g_lat,
            elev,
            tm_zn,
            prayer_method,
            Some(i.subuh),
            Some(i.syuruk),
            None,
            Some(i.zuhur),
            Some(i.asar),
            Some(i.magrib),
            Some(i.isya),
            None,
            is_ramadan,
        )
    }

    /// Apakah malam setelah Magrib pada tanggal Masehi ini sudah Ramadan? Hari Hijriah dimulai saat Magrib, jadi
    /// Isya pada sore tanggal D termasuk tanggal Hijriah D+1.
    ///
    /// Dart: `DateTime(thn, bln, tgl).add(Duration(days: 1))`. Di sini kalender Gregorian proleptik (seperti
    /// `time.Date` UTC Go / `LocalDate` Java), termasuk normalisasi overflow (mis. tgl 32 atau bln 13). Galat/panic
    /// → false.
    ///
    /// CATATAN: Go memakai `recover`, jadi di sini `catch_unwind`.
    fn is_ramadan_malam(&self, tgl: i32, bln: i32, thn: i32) -> bool {
        panic::catch_unwind(AssertUnwindSafe(|| {
            let besok = tanggal_gregorian(thn, bln, tgl + 1);
            let mut cal = CalendarService::default();
            let raw = cal.service_kalender_hijriah_mabims(besok.tanggal, besok.bulan, besok.tahun);
            let teks = raw.split('|').nth(1).unwrap_or(&raw);
            teks.to_lowercase().contains("ramad") // Ramadan / Ramadhan
        }))
        .unwrap_or(false)
    }

    // ── SALAT TAHUNAN ATAU RENTANG ──

    /// Waktu salat untuk rentang tanggal (API paritas). Satu baris per hari: `jd` lalu `subuh` … `nisfu_lail`,
    /// masing-masing jam desimal bila normal, atau status (di JSON: nama status Dart).
    ///
    /// CATATAN: ihtyDuha & ihtyNisfu tidak diteruskan (sama seperti Dart). Default Dart: semua `ihty*` null.
    #[allow(clippy::too_many_arguments)]
    pub fn get_salat_range(
        &self,
        tgl_awal: i32,
        bln_awal: i32,
        thn_awal: i32,
        tgl_akhir: i32,
        bln_akhir: i32,
        thn_akhir: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        prayer_method: &PrayerMethod,
        ihty_subuh: Option<i32>,
        ihty_syuruk: Option<i32>,
        ihty_duha: Option<i32>,
        ihty_zuhur: Option<i32>,
        ihty_asar: Option<i32>,
        ihty_magrib: Option<i32>,
        ihty_isya: Option<i32>,
        ihty_nisfu: Option<i32>,
    ) -> Vec<SalatRangeRow> {
        let _ = (ihty_duha, ihty_nisfu);
        let iht = Ihtiyath {
            subuh: ihty_subuh.unwrap_or(0),
            syuruk: ihty_syuruk.unwrap_or(0),
            zuhur: ihty_zuhur.unwrap_or(0),
            asar: ihty_asar.unwrap_or(0),
            magrib: ihty_magrib.unwrap_or(0),
            isya: ihty_isya.unwrap_or(0),
        };
        self.rentang(
            tgl_awal,
            bln_awal,
            thn_awal,
            tgl_akhir,
            bln_akhir,
            thn_akhir,
            g_lon,
            g_lat,
            elev,
            tm_zn,
            prayer_method,
            iht,
        )
        .into_iter()
        .map(|h| {
            let d = h.waktu;
            SalatRangeRow {
                jd: h.jd,
                subuh: SalatRangeValue::dari(d.subuh),
                syuruk: SalatRangeValue::dari(d.syuruk),
                duha: SalatRangeValue::dari(d.duha),
                zuhur: SalatRangeValue::dari(d.zuhur),
                asar: SalatRangeValue::dari(d.asar),
                magrib: SalatRangeValue::dari(d.magrib),
                isya: SalatRangeValue::dari(d.isya),
                nisfu_lail: SalatRangeValue::dari(d.nisfu_lail),
            }
        })
        .collect()
    }

    /// Jadwal salat dari `awal` sampai `akhir` (inklusif), satu [`SalatHarian`] per hari. Ramadan dideteksi
    /// otomatis per hari. Pengganti bertipe untuk [`get_salat_range`](SalatService::get_salat_range).
    #[allow(clippy::too_many_arguments)]
    pub fn jadwal_salat(
        &self,
        awal: TanggalSipil,
        akhir: TanggalSipil,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        prayer_method: &PrayerMethod,
        ihtiyath: Ihtiyath,
    ) -> Vec<SalatHarian> {
        self.rentang(
            awal.tanggal,
            awal.bulan,
            awal.tahun,
            akhir.tanggal,
            akhir.bulan,
            akhir.tahun,
            g_lon,
            g_lat,
            elev,
            tm_zn,
            prayer_method,
            ihtiyath,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn rentang(
        &self,
        tgl_awal: i32,
        bln_awal: i32,
        thn_awal: i32,
        tgl_akhir: i32,
        bln_akhir: i32,
        thn_akhir: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        prayer_method: &PrayerMethod,
        iht: Ihtiyath,
    ) -> Vec<SalatHarian> {
        let mut results = Vec::new();

        let jd_start = JULIAN_DAY.kmjd(f64::from(tgl_awal), f64::from(bln_awal), f64::from(thn_awal), 12.0, tm_zn);
        let jd_end = JULIAN_DAY.kmjd(f64::from(tgl_akhir), f64::from(bln_akhir), f64::from(thn_akhir), 12.0, tm_zn);

        let mut jd = jd_start;
        while jd <= jd_end {
            let tgl = atoi(&JULIAN_DAY.jdkm(jd, tm_zn, "TGL")) as i32;
            let bln = atoi(&JULIAN_DAY.jdkm(jd, tm_zn, "BLN")) as i32;
            let thn = atoi(&JULIAN_DAY.jdkm(jd, tm_zn, "THN")) as i32;

            // isRamadan tidak diisi: dideteksi otomatis per hari.
            // CATATAN: ihtyDuha & ihtyNisfu tidak diteruskan (sama seperti Dart).
            let waktu = self.harian(tgl, bln, thn, g_lon, g_lat, elev, tm_zn, prayer_method, iht, None);
            results.push(SalatHarian { tanggal: tgl, bulan: bln, tahun: thn, jd, waktu });
            jd += 1.0;
        }

        results
    }
}

/// Normalisasi (tahun, bulan, tanggal) yang boleh meluap ke tanggal Gregorian proleptik, seperti `time.Date` Go.
fn tanggal_gregorian(thn: i32, bln: i32, tgl: i32) -> TanggalSipil {
    let m0 = i64::from(bln) - 1;
    let y = i64::from(thn) + m0.div_euclid(12);
    let m = m0.rem_euclid(12) + 1;
    let hari = hari_dari_sipil(y, m, 1) + i64::from(tgl) - 1;
    let (y, m, d) = sipil_dari_hari(hari);
    TanggalSipil::new(y as i32, m as i32, d as i32)
}

/// Jumlah hari sejak 1970-01-01 (algoritme Howard Hinnant `days_from_civil`).
fn hari_dari_sipil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Kebalikan [`hari_dari_sipil`] (`civil_from_days`).
fn sipil_dari_hari(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalisasi_gregorian() {
        assert_eq!(tanggal_gregorian(2026, 12, 32), TanggalSipil::new(2027, 1, 1));
        assert_eq!(tanggal_gregorian(2024, 2, 30), TanggalSipil::new(2024, 3, 1));
        assert_eq!(tanggal_gregorian(1500, 2, 29), TanggalSipil::new(1500, 3, 1));
        assert_eq!(tanggal_gregorian(2026, 13, 1), TanggalSipil::new(2027, 1, 1));
        assert_eq!(tanggal_gregorian(2026, 0, 1), TanggalSipil::new(2025, 12, 1));
        assert_eq!(tanggal_gregorian(0, 3, 0), TanggalSipil::new(0, 2, 29));
    }
}
