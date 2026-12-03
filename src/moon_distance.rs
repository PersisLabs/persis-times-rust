use std::sync::LazyLock;

use crate::data_store::{Table, data_table};
use crate::moon_longitude::elp_sum;
use crate::{JulianDay, MathFunction};

const MF: MathFunction = MathFunction;
const JULIAN_DAY: JulianDay = JulianDay;

/// Jarak geosentrik Bulan ELP/MPP02 (port `MoonDistance` Dart).
///
/// Menyimpan cache 1-slot (jde, opt) **per nilai**, sehingga method-nya memakai `&mut self`.
/// `MoonDistance::default()` siap dipakai.
#[derive(Debug, Default, Clone)]
pub struct MoonDistance {
    // Key cache: (jde, opt); opt menentukan satuan/komponen hasil akhir.
    cache_jde: f64,
    cache_opt: String,
    cache_result: Option<f64>,
}

struct MoonDistanceData {
    r001: &'static Table,
    r002: &'static Table,
    r003: &'static Table,
    r004: &'static Table,
    r005: &'static Table,
    r006: &'static Table,
    r007: &'static Table,
    r008: &'static Table,
    r009: &'static Table,
    r010: &'static Table,
    r011: &'static Table,
    r012: &'static Table,
    r013: &'static Table,
    r101: &'static Table,
    r201: &'static Table,
    r301: &'static Table,
}

static MOON_DISTANCE_TABLES: LazyLock<MoonDistanceData> = LazyLock::new(|| MoonDistanceData {
    r001: data_table("MoonDataR001", "elpMpp02MtR0"),
    r002: data_table("MoonDataR002", "elpMpp02MtR0"),
    r003: data_table("MoonDataR003", "elpMpp02MtR0"),
    r004: data_table("MoonDataR004", "elpMpp02MtR0"),
    r005: data_table("MoonDataR005", "elpMpp02MtR0"),
    r006: data_table("MoonDataR006", "elpMpp02MtR0"),
    r007: data_table("MoonDataR007", "elpMpp02MtR0"),
    r008: data_table("MoonDataR008", "elpMpp02MtR0"),
    r009: data_table("MoonDataR009", "elpMpp02MtR0"),
    r010: data_table("MoonDataR010", "elpMpp02MtR0"),
    r011: data_table("MoonDataR011", "elpMpp02MtR0"),
    r012: data_table("MoonDataR012", "elpMpp02MtR0"),
    r013: data_table("MoonDataR013", "elpMpp02MtR0"),
    r101: data_table("MoonDataR101", "elpMpp02MtR1"),
    r201: data_table("MoonDataR201", "elpMpp02MtR2"),
    r301: data_table("MoonDataR301", "elpMpp02MtR3"),
});

impl MoonDistance {
    /// Jarak geosentrik Bulan.
    ///
    /// `opt`: "R0", "R1", "R2", "R3", "Rp" (deret), "R"/"KM" (km, default), "AU", "ER" (radius Bumi).
    pub fn moon_geocentric_distance(&mut self, jd: f64, delta_t: f64, opt: &str) -> f64 {
        let tb = &*MOON_DISTANCE_TABLES;
        let jde = jd + delta_t / 86400.0;

        // ✅ Cek cache: jde DAN opt harus sama
        if let Some(r) = self.cache_result.filter(|_| self.cache_jde == jde && self.cache_opt == opt) {
            return r;
        }

        let t = JULIAN_DAY.jc(jde);
        let t1 = t.powf(1.0);
        let t2 = t.powf(2.0);
        let t3 = t.powf(3.0);
        let t4 = t.powf(4.0);

        let r001sum = elp_sum(tb.r001, 1000, t1, t2, t3, t4);
        let r002sum = elp_sum(tb.r002, 1000, t1, t2, t3, t4);
        let r003sum = elp_sum(tb.r003, 1000, t1, t2, t3, t4);
        let r004sum = elp_sum(tb.r004, 1000, t1, t2, t3, t4);
        let r005sum = elp_sum(tb.r005, 1000, t1, t2, t3, t4);
        let r006sum = elp_sum(tb.r006, 1000, t1, t2, t3, t4);
        let r007sum = elp_sum(tb.r007, 1000, t1, t2, t3, t4);
        let r008sum = elp_sum(tb.r008, 1000, t1, t2, t3, t4);
        let r009sum = elp_sum(tb.r009, 1000, t1, t2, t3, t4);
        let r010sum = elp_sum(tb.r010, 1000, t1, t2, t3, t4);
        let r011sum = elp_sum(tb.r011, 1000, t1, t2, t3, t4);
        let r012sum = elp_sum(tb.r012, 1000, t1, t2, t3, t4);
        let r013sum = elp_sum(tb.r013, 819, t1, t2, t3, t4);
        let r101sum = elp_sum(tb.r101, 1165, t1, t2, t3, t4);
        let r201sum = elp_sum(tb.r201, 210, t1, t2, t3, t4);
        let r301sum = elp_sum(tb.r301, 2, t1, t2, t3, t4);

        let r0 = r001sum
            + r002sum
            + r003sum
            + r004sum
            + r005sum
            + r006sum
            + r007sum
            + r008sum
            + r009sum
            + r010sum
            + r011sum
            + r012sum
            + r013sum;

        let r1 = r101sum;
        let r2 = r201sum;
        let r3 = r301sum;

        let rp = r0 + r1 * t1 + r2 * t2 + r3 * t3;
        let abr = 0.0708 * MF.rad(225.0 + 477198.9 * t).cos();

        let r = r0 + r1 * t1 + r2 * t2 + r3 * t3 + abr;

        let r_km = r;
        let r_au = r / 149597870.7;
        let r_er = r / 6371.0;

        let result = match opt {
            "R0" => r0,
            "R1" => r1,
            "R2" => r2,
            "R3" => r3,
            "Rp" => rp,
            "R" => r,
            "AU" => r_au,
            "ER" => r_er,
            _ => r_km,
        };

        self.cache_jde = jde;
        self.cache_opt = opt.to_string();
        self.cache_result = Some(result);
        result
    }
}
