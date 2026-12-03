use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::dart::dart_to_int;
use crate::extras_internal::extras_normalisasi_tanggal;
use crate::hari_raya::hari_raya_abq;
use crate::{CalendarService, JulianDay, RentangRamadan};

const JDC: JulianDay = JulianDay;

/// Port `RamadanHelper` (extras/hari-raya.ts, `ramadan_helper.dart`): deteksi Ramadan. Dipakai untuk Isya berbasis
/// interval (Ummul Qura): 90 menit setelah Magrib, atau 120 menit pada bulan Ramadan.
///
/// Buat satu nilai per proses hitung; rentang Ramadan per tahun Hijriah di-cache **per nilai**, jadi method memakai
/// `&mut self`. `RamadanHelper::default()` siap dipakai.
///
/// ```no_run
/// use persis_times::RamadanHelper;
/// let mut h = RamadanHelper::default();
/// assert!(h.is_ramadan_malam(18, 2, 2026, "mabims"));
/// ```
#[derive(Debug, Default, Clone)]
pub struct RamadanHelper {
    cal: CalendarService,
    cache: HashMap<String, RentangRamadan>,
}

impl RamadanHelper {
    /// CJDN 1 Ramadan (awal) dan 1 Syawal (akhir, eksklusif) tahun Hijriah `thn_h` menurut kalender `key`.
    pub fn rentang(&mut self, key: &str, thn_h: i32) -> RentangRamadan {
        let ck = format!("{key}:{thn_h}");
        if let Some(cached) = self.cache.get(&ck) {
            return cached.clone();
        }
        let res = RentangRamadan {
            awal: dart_to_int((hari_raya_abq(&mut self.cal, key, 9, thn_h) + 0.5).floor()),
            akhir: dart_to_int((hari_raya_abq(&mut self.cal, key, 10, thn_h) + 0.5).floor()),
        };
        self.cache.insert(ck, res.clone());
        res
    }

    /// Apakah malam setelah Magrib pada tanggal Masehi (tgl, bln, thn) sudah Ramadan? Hari Hijriah dimulai saat
    /// Magrib, jadi Isya pada sore tanggal D termasuk tanggal Hijriah D+1. Galat internal (panic) → `false`,
    /// seperti `catch RuntimeException` Java.
    ///
    /// CATATAN: aslinya `DateTime(thn, bln, tgl).add(Duration(days: 1))` (lokal) — di zona ber-DST bisa tetap di
    /// tanggal yang sama pada hari pergantian DST. Di sini memakai hari sipil berikutnya.
    ///
    /// CATATAN: `recover` Go → `std::panic::catch_unwind`; panic hook bawaan tetap mencetak pesan panic ke stderr.
    pub fn is_ramadan_malam(&mut self, tgl: i32, bln: i32, thn: i32, key: &str) -> bool {
        catch_unwind(AssertUnwindSafe(|| {
            let besok = extras_normalisasi_tanggal(thn, bln, tgl + 1);
            let jdv = JDC.kmjd(f64::from(besok.tanggal), f64::from(besok.bulan), f64::from(besok.tahun), 0.0, 0.0);
            let cjdn = (jdv + 0.5).floor();
            let thn_h = JDC.cjdn_ke_hijriah(cjdn).tahun;
            let rr = self.rentang(key, thn_h);
            cjdn >= rr.awal as f64 && cjdn < rr.akhir as f64
        }))
        .unwrap_or(false)
    }
}
