use crate::dart::{dart_to_int, parse_float};
use crate::extras_internal::extras_parse_int_js;
use crate::{DynamicalTime, JulianDay, MoonFunction, MoonPhaseEvent};

const JDC: JulianDay = JulianDay;
const DT: DynamicalTime = DynamicalTime;

/// Nama fase (indeks = jenis: 1 = Bulan Baru, 2 = Kuartir Pertama, 3 = Purnama, 4 = Kuartir Akhir; TS
/// `JenisFaseBulan`). Go: `NamaFaseBulan()`.
pub const NAMA_FASE_BULAN: [&str; 5] =
    ["", "Bulan Baru (New Moon)", "Kuartir Pertama", "Bulan Purnama (Full Moon)", "Kuartir Akhir"];

/// Port `extras/fase-bulan.ts` (`_computeYearEvents` dari `moon_phase_page.dart`, aplikasi PERSIS TIMES,
/// lib/pages/lainnya_page/) — daftar fase utama Bulan (Bulan Baru, Kuartir Pertama, Purnama, Kuartir Akhir) dalam
/// satu tahun Masehi pada zona waktu tertentu.
///
/// ```no_run
/// use persis_times::{FaseBulan, NAMA_FASE_BULAN};
/// for e in FaseBulan::fase_bulan_setahun(2026, 7.0) {
///     println!("{}-{:02}-{:02} {:.2} {}", e.tahun, e.bulan, e.tanggal, e.hour, NAMA_FASE_BULAN[e.kind as usize]);
/// }
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct FaseBulan;

impl FaseBulan {
    /// Bulan sinodis rata-rata (hari).
    pub const SYNODIC_MONTH: f64 = 29.530588861;
    /// JDE Bulan Baru acuan (k = 0, 6 Jan 2000).
    pub const JDE2000_NEW_MOON: f64 = 2451550.09766;

    /// Semua fase utama Bulan pada tahun Masehi `year` (zona waktu `tm_zn` jam), terurut menurut waktu. Waktu fase
    /// dari [`MoonFunction::moon_phases_modified`] (JDE) dikurangi ΔT.
    pub fn fase_bulan_setahun(year: i32, tm_zn: f64) -> Vec<MoonPhaseEvent> {
        let mf = MoonFunction::default();
        let mut events = Vec::new();

        let jd_year_start = JDC.kmjd(1.0, 1.0, f64::from(year), 0.0, tm_zn);
        let k_approx = (jd_year_start - Self::JDE2000_NEW_MOON) / Self::SYNODIC_MONTH;
        let k_start = k_approx.floor() - 1.0;

        // ~15 lunasi cukup untuk menutupi 1 tahun penuh + buffer
        for i in 0..=14 {
            let k = k_start + f64::from(i);
            for kind in 1..=4 {
                let jde = mf.moon_phases_modified(dart_to_int(k + 17050.0) as i32, 0, kind);
                let delta_t_approx = DT.delta_t(jde);
                let jd_ut = jde - delta_t_approx / 86400.0;

                let thn = extras_parse_int_js(&JDC.jdkm(jd_ut, tm_zn, "THN"));
                if thn.is_nan() || thn != f64::from(year) {
                    continue;
                }

                let bln = extras_parse_int_js(&JDC.jdkm(jd_ut, tm_zn, "BLN"));
                let tgl = extras_parse_int_js(&JDC.jdkm(jd_ut, tm_zn, "TGL"));
                let jam = parse_float(&JDC.jdkm(jd_ut, tm_zn, "JAMDES"));

                events.push(MoonPhaseEvent {
                    tahun: thn as i32,
                    bulan: if bln.is_nan() { 1 } else { bln as i32 },
                    tanggal: if tgl.is_nan() { 1 } else { tgl as i32 },
                    hour: if jam.is_nan() { 0.0 } else { jam },
                    kind,
                    jd_ut,
                });
            }
        }

        events.sort_by(|a, b| {
            a.tahun
                .cmp(&b.tahun)
                .then(a.bulan.cmp(&b.bulan))
                .then(a.tanggal.cmp(&b.tanggal))
                .then(a.hour.partial_cmp(&b.hour).unwrap_or(std::cmp::Ordering::Equal))
        });

        events
    }
}
