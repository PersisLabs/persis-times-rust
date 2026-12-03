use std::sync::LazyLock;

use crate::data_store::{Table, data_table};
use crate::{JulianDay, MathFunction, NutationAndObliquity};

const MF: MathFunction = MathFunction;
const JULIAN_DAY: JulianDay = JulianDay;
const NT: NutationAndObliquity = NutationAndObliquity;

/// Bujur geosentrik Bulan ELP/MPP02 (port `MoonLongitude` Dart).
///
/// Menyimpan cache 1-slot (jde, opt) **per nilai**, sehingga method-nya memakai `&mut self`.
/// `MoonLongitude::default()` siap dipakai.
#[derive(Debug, Default, Clone)]
pub struct MoonLongitude {
    // Key cache HARUS menyertakan (jde, opt): jde menentukan L0..L3, opt menentukan post-processing (nutasi,
    // aberasi). computeEphemeris memanggil dengan opt="Appa" berulang untuk jd yang sama, jadi 1 slot cukup.
    cache_jde: f64,
    cache_opt: String,
    cache_result: Option<f64>,
}

struct MoonLongitudeData {
    l001: &'static Table,
    l002: &'static Table,
    l003: &'static Table,
    l004: &'static Table,
    l005: &'static Table,
    l006: &'static Table,
    l007: &'static Table,
    l008: &'static Table,
    l009: &'static Table,
    l010: &'static Table,
    l011: &'static Table,
    l012: &'static Table,
    l013: &'static Table,
    l101: &'static Table,
    l201: &'static Table,
    l301: &'static Table,
}

static MOON_LONGITUDE_TABLES: LazyLock<MoonLongitudeData> = LazyLock::new(|| MoonLongitudeData {
    l001: data_table("MoonDataL001", "elpMpp02MtL0"),
    l002: data_table("MoonDataL002", "elpMpp02MtL0"),
    l003: data_table("MoonDataL003", "elpMpp02MtL0"),
    l004: data_table("MoonDataL004", "elpMpp02MtL0"),
    l005: data_table("MoonDataL005", "elpMpp02MtL0"),
    l006: data_table("MoonDataL006", "elpMpp02MtL0"),
    l007: data_table("MoonDataL007", "elpMpp02MtL0"),
    l008: data_table("MoonDataL008", "elpMpp02MtL0"),
    l009: data_table("MoonDataL009", "elpMpp02MtL0"),
    l010: data_table("MoonDataL010", "elpMpp02MtL0"),
    l011: data_table("MoonDataL011", "elpMpp02MtL0"),
    l012: data_table("MoonDataL012", "elpMpp02MtL0"),
    l013: data_table("MoonDataL013", "elpMpp02MtL0"),
    l101: data_table("MoonDataL101", "elpMpp02MtL1"),
    l201: data_table("MoonDataL201", "elpMpp02MtL2"),
    l301: data_table("MoonDataL301", "elpMpp02MtL3"),
});

/// Σ A·sin(φ0 + φ1·t + φ2·t² + φ3·t³ + φ4·t⁴) untuk `n` suku pertama tabel ELP/MPP02 (urutan operasi sama
/// dengan loop Dart/Go).
pub(crate) fn elp_sum(tb: &Table, n: usize, t1: f64, t2: f64, t3: f64, t4: f64) -> f64 {
    let mut sum = 0.0;
    for row in &tb[..n] {
        sum += row[0] * (row[1] + row[2] * t1 + row[3] * t2 + row[4] * t3 + row[5] * t4).sin();
    }
    sum
}

impl MoonLongitude {
    /// Bujur geosentrik Bulan.
    ///
    /// `opt`: "L0", "L1", "L2", "L3", "L" (deret, detik busur), "True" (bujur sejati, derajat), "Appa" (default:
    /// bujur semu, derajat).
    pub fn moon_geocentric_longitude(&mut self, jd: f64, delta_t: f64, opt: &str) -> f64 {
        let tb = &*MOON_LONGITUDE_TABLES;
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

        let l001sum = elp_sum(tb.l001, 1000, t1, t2, t3, t4);
        let l002sum = elp_sum(tb.l002, 1000, t1, t2, t3, t4);
        let l003sum = elp_sum(tb.l003, 1000, t1, t2, t3, t4);
        let l004sum = elp_sum(tb.l004, 1000, t1, t2, t3, t4);
        let l005sum = elp_sum(tb.l005, 1000, t1, t2, t3, t4);
        let l006sum = elp_sum(tb.l006, 1000, t1, t2, t3, t4);
        let l007sum = elp_sum(tb.l007, 1000, t1, t2, t3, t4);
        let l008sum = elp_sum(tb.l008, 1000, t1, t2, t3, t4);
        let l009sum = elp_sum(tb.l009, 1000, t1, t2, t3, t4);
        let l010sum = elp_sum(tb.l010, 1000, t1, t2, t3, t4);
        let l011sum = elp_sum(tb.l011, 1000, t1, t2, t3, t4);
        let l012sum = elp_sum(tb.l012, 1000, t1, t2, t3, t4);
        let l013sum = elp_sum(tb.l013, 337, t1, t2, t3, t4);
        let l101sum = elp_sum(tb.l101, 1199, t1, t2, t3, t4);
        let l201sum = elp_sum(tb.l201, 219, t1, t2, t3, t4);
        let l301sum = elp_sum(tb.l301, 2, t1, t2, t3, t4);

        let l0 = l001sum
            + l002sum
            + l003sum
            + l004sum
            + l005sum
            + l006sum
            + l007sum
            + l008sum
            + l009sum
            + l010sum
            + l011sum
            + l012sum
            + l013sum;
        let l1 = l101sum;
        let l2 = l201sum;
        let l3 = l301sum;
        let l = l0 + l1 * t1 + l2 * t2 + l3 * t3;

        // Bujur rata-rata Bulan
        let w0 = 3.81034409083088;
        let w1 = 8399.68473007193;
        let w2 = -0.0000331895204255009;
        let w3 = 3.11024944910606e-08;
        let w4 = -2.03282376489228e-10;
        let w = w0 + w1 * t1 + w2 * t2 + w3 * t3 + w4 * t4;

        // Presesi
        let p1 = 5029.0966 - 0.29965;
        let p2 = 1.112;
        let p3 = 0.000077;
        let p4 = -0.00002353;
        let p = p1 * t1 + p2 * t2 + p3 * t3 + p4 * t4;

        // Bujur ekliptika geosentrik sejati
        let moon_true_lon = MF.modulo(MF.deg(w) + l / 3600.0 + p / 3600.0, 360.0);
        let nutation = NT.nutation_in_longitude(jd, delta_t);

        // Aberasi
        let abr = -0.00019524 - 0.00001059 * MF.rad(225.0 + 477198.9 * t).sin();

        // Bujur ekliptika geosentrik semu
        let moon_appa_lon = moon_true_lon + nutation + abr;

        let result = match opt {
            "L0" => l0,
            "L1" => l1,
            "L2" => l2,
            "L3" => l3,
            "L" => l,
            "True" => moon_true_lon,
            _ => moon_appa_lon,
        };

        self.cache_jde = jde;
        self.cache_opt = opt.to_string();
        self.cache_result = Some(result);
        result
    }
}
