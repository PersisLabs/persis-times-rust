use std::collections::HashMap;

use crate::dart::dart_to_int;
use crate::extras_internal::{
    extras_cjdn_ke_tanggal_sipil, extras_iso_tanggal, extras_normalisasi_tanggal, extras_tanggal_ke_cjdn,
};
use crate::{CalendarService, HariRayaBerikutnya, TanggalHariRaya, TanggalSipil};

/// Urutan target: nama, bulan Hijriah, tanggal Hijriah.
const HARI_RAYA_NAMA: [&str; 3] = ["ramadan", "fitri", "adha"];
const HARI_RAYA_BULAN: [i32; 3] = [9, 10, 12];
const HARI_RAYA_HARI: [i64; 3] = [1, 1, 10];

/// Port `extras/hari-raya.ts` (`ramadan_helper.dart` dan `_cjdnAwalBulan` / `hitungHariRayaIsolate` aplikasi
/// PERSIS TIMES): tanggal hari raya berikutnya (1 Ramadan, 1 Syawal, 10 Zulhijah) menurut kalender pilihan:
/// `"mabims"` | `"turki"` | `"ummulqura"` (selain itu → MABIMS; lihat [`KalenderKey`](crate::KalenderKey)). Deteksi
/// malam Ramadan ada di [`RamadanHelper`](crate::RamadanHelper).
///
/// TANGGAL: aslinya memakai `DateTime` lokal Dart (bergantung zona waktu perangkat). Di sini API memakai TANGGAL
/// SIPIL murni ([`TanggalSipil`]) — yaitu tanggal kalender lokal pengguna — dan semua aritmetika hari dikerjakan
/// tanpa zona, sehingga hasil tidak bergantung zona waktu mesin. Setiap pemanggilan membuat [`CalendarService`]
/// sendiri.
///
/// ```no_run
/// use persis_times::{HariRaya, TanggalSipil};
/// let r = HariRaya::hari_raya_berikutnya("mabims", TanggalSipil::new(2026, 1, 15));
/// assert_eq!(r.fitri.unwrap().iso, "2026-03-21T00:00:00.000");
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct HariRaya;

pub(crate) fn hari_raya_abq(cal: &mut CalendarService, key: &str, bln_h: i32, thn_h: i32) -> f64 {
    match key {
        "turki" => cal.abq_turki(bln_h, thn_h),
        "ummulqura" => cal.abq_ummul_qura(bln_h, thn_h),
        _ => cal.abq_mabims(bln_h, thn_h),
    }
}

fn hari_raya_cjdn_awal_bulan(cal: &mut CalendarService, key: &str, bln_h: i32, thn_h: i32) -> i64 {
    dart_to_int((hari_raya_abq(cal, key, bln_h, thn_h) + 0.5).floor())
}

impl HariRaya {
    /// JD awal bulan Hijriah (abq) menurut kalender `key`.
    pub fn abq_kalender(key: &str, bln_h: i32, thn_h: i32) -> f64 {
        hari_raya_abq(&mut CalendarService::default(), key, bln_h, thn_h)
    }

    /// CJDN tanggal 1 bulan Hijriah `bln_h`/`thn_h` menurut kalender `key` (`_cjdnAwalBulan`).
    pub fn cjdn_awal_bulan(key: &str, bln_h: i32, thn_h: i32) -> i64 {
        hari_raya_cjdn_awal_bulan(&mut CalendarService::default(), key, bln_h, thn_h)
    }

    /// Cari tanggal Masehi berikutnya (≥ `hari_ini`) untuk 1 Ramadan, 1 Syawal, dan 10 Zulhijah
    /// (`hitungHariRayaIsolate`). `hari_ini` = tanggal sipil lokal pengguna (dinormalkan seperti `DateTime` Dart).
    ///
    /// CATATAN: aslinya CJDN hari ini = `today.difference(DateTime(1970,1,1)).inDays + 2440588` pada waktu lokal;
    /// di zona ber-DST selisih bisa kurang 1 jam sehingga `inDays` terpotong satu hari. Nilai itu hanya untuk
    /// menaksir tahun Hijriah, jadi hasil akhir praktis tidak terpengaruh.
    pub fn hari_raya_berikutnya(key: &str, hari_ini: TanggalSipil) -> HariRayaBerikutnya {
        let mut cal = CalendarService::default();
        let today = extras_normalisasi_tanggal(hari_ini.tahun, hari_ini.bulan, hari_ini.tanggal);
        let cjdn_today = extras_tanggal_ke_cjdn(today.tahun, today.bulan, today.tanggal);
        let hy_est = dart_to_int(((cjdn_today - 1948440) as f64 / 354.367).floor() + 1.0);

        let mut out: [Option<TanggalHariRaya>; 3] = [None, None, None];
        for ti in 0..HARI_RAYA_NAMA.len() {
            let month = HARI_RAYA_BULAN[ti];
            let day = HARI_RAYA_HARI[ti];
            for hy in hy_est - 1..=hy_est + 2 {
                let cjdn = hari_raya_cjdn_awal_bulan(&mut cal, key, month, hy as i32) + (day - 1);
                if cjdn >= cjdn_today {
                    let t = extras_cjdn_ke_tanggal_sipil(cjdn);
                    out[ti] = Some(TanggalHariRaya {
                        tahun: t.tahun,
                        bulan: t.bulan,
                        tanggal: t.tanggal,
                        cjdn,
                        iso: extras_iso_tanggal(t),
                    });
                    break;
                }
            }
        }
        let [ramadan, fitri, adha] = out;
        HariRayaBerikutnya { ramadan, fitri, adha }
    }

    /// Bentuk keluaran persis `hitungHariRayaIsolate`: `{ramadan, fitri, adha}` → string ISO lokal (kunci yang tidak
    /// ditemukan tidak ada).
    pub fn hitung_hari_raya(key: &str, hari_ini: TanggalSipil) -> HashMap<String, String> {
        let r = Self::hari_raya_berikutnya(key, hari_ini);
        let v = [r.ramadan, r.fitri, r.adha];
        let mut out = HashMap::new();
        for (nama, t) in HARI_RAYA_NAMA.iter().zip(v) {
            if let Some(t) = t {
                out.insert((*nama).to_string(), t.iso);
            }
        }
        out
    }
}
