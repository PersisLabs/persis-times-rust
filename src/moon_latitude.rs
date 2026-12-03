use std::sync::LazyLock;

use crate::data_store::{Table, data_table};
use crate::moon_longitude::elp_sum;
use crate::{JulianDay, MathFunction};

const MF: MathFunction = MathFunction;
const JULIAN_DAY: JulianDay = JulianDay;

/// Lintang geosentrik Bulan ELP/MPP02 (port `MoonLatitude` Dart).
///
/// Menyimpan cache 1-slot (jde, opt) **per nilai**, sehingga method-nya memakai `&mut self`.
/// `MoonLatitude::default()` siap dipakai.
#[derive(Debug, Default, Clone)]
pub struct MoonLatitude {
    // Key cache: (jde, opt), karena "Appa" vs "True" mengubah hasil akhir (ada/tidaknya suku aberasi).
    cache_jde: f64,
    cache_opt: String,
    cache_result: Option<f64>,
}

struct MoonLatitudeData {
    b001: &'static Table,
    b002: &'static Table,
    b003: &'static Table,
    b004: &'static Table,
    b005: &'static Table,
    b006: &'static Table,
    b007: &'static Table,
    b008: &'static Table,
    b101: &'static Table,
    b201: &'static Table,
}

static MOON_LATITUDE_TABLES: LazyLock<MoonLatitudeData> = LazyLock::new(|| MoonLatitudeData {
    b001: data_table("MoonDataB001", "elpMpp02MtB0"),
    b002: data_table("MoonDataB002", "elpMpp02MtB0"),
    b003: data_table("MoonDataB003", "elpMpp02MtB0"),
    b004: data_table("MoonDataB004", "elpMpp02MtB0"),
    b005: data_table("MoonDataB005", "elpMpp02MtB0"),
    b006: data_table("MoonDataB006", "elpMpp02MtB0"),
    b007: data_table("MoonDataB007", "elpMpp02MtB0"),
    b008: data_table("MoonDataB008", "elpMpp02MtB0"),
    b101: data_table("MoonDataB101", "elpMpp02MtB1"),
    b201: data_table("MoonDataB201", "elpMpp02MtB2"),
});

impl MoonLatitude {
    /// Lintang geosentrik Bulan (derajat). `opt`: "True" (tanpa aberasi) atau "Appa" (default).
    pub fn moon_geocentric_latitude(&mut self, jd: f64, delta_t: f64, opt: &str) -> f64 {
        let tb = &*MOON_LATITUDE_TABLES;
        let jde = jd + delta_t / 86400.0;

        // ✅ Cek cache: jde DAN opt harus sama
        if let Some(r) = self.cache_result.filter(|_| self.cache_jde == jde && self.cache_opt == opt) {
            return r;
        }

        // waktu abad Julian
        let t = JULIAN_DAY.jc(jde);
        let t1 = t.powf(1.0);
        let t2 = t.powf(2.0);
        let t3 = t.powf(3.0);
        let t4 = t.powf(4.0);

        let b001sum = elp_sum(tb.b001, 1000, t1, t2, t3, t4);
        let b002sum = elp_sum(tb.b002, 1000, t1, t2, t3, t4);
        let b003sum = elp_sum(tb.b003, 1000, t1, t2, t3, t4);
        let b004sum = elp_sum(tb.b004, 1000, t1, t2, t3, t4);
        let b005sum = elp_sum(tb.b005, 1000, t1, t2, t3, t4);
        let b006sum = elp_sum(tb.b006, 1000, t1, t2, t3, t4);
        let b007sum = elp_sum(tb.b007, 1000, t1, t2, t3, t4);
        let b008sum = elp_sum(tb.b008, 380, t1, t2, t3, t4);
        let b101sum = elp_sum(tb.b101, 516, t1, t2, t3, t4);
        let b201sum = elp_sum(tb.b201, 52, t1, t2, t3, t4);

        let b0 = b001sum + b002sum + b003sum + b004sum + b005sum + b006sum + b007sum + b008sum;
        let b1 = b101sum;
        let b2 = b201sum;

        let b = b0 + b1 * t1 + b2 * t2;

        let abr = -0.00001754 * MF.rad(183.3 + 483202.0 * t).sin();

        let moon_lat = b / 3600.0 + abr;

        let result = match opt {
            "True" => b / 3600.0,
            _ => moon_lat,
        };

        self.cache_jde = jde;
        self.cache_opt = opt.to_string();
        self.cache_result = Some(result);
        result
    }
}
