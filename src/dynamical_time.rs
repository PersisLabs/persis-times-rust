use std::sync::atomic::{AtomicU8, Ordering};

use crate::JulianDay;
use crate::dart::atoi;

/// Model ΔT yang dipakai [`DynamicalTime`] (lihat [`DynamicalTime::set_model`]).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DeltaTModel {
    /// Bawaan: identik dengan Dart `persis_times` 1.0.47, termasuk salah ketik koefisiennya.
    #[default]
    #[cfg_attr(feature = "serde", serde(rename = "persis"))]
    Persis,
    /// Polinomial Espenak–Meeus dengan koefisien NASA yang benar, ditambah observasi IERS 1973–2027.
    #[cfg_attr(feature = "serde", serde(rename = "koreksi"))]
    Koreksi,
}

impl DeltaTModel {
    /// Nama model seperti di versi TypeScript: `"persis"` atau `"koreksi"`.
    pub fn value(self) -> &'static str {
        match self {
            DeltaTModel::Persis => "persis",
            DeltaTModel::Koreksi => "koreksi",
        }
    }
}

/// Model ΔT aktif untuk seluruh proses (0 = Persis, 1 = Koreksi).
static ACTIVE_MODEL: AtomicU8 = AtomicU8::new(0);

/// ΔT (selisih TD − UT) menurut polinom Espenak–Meeus (port `DynamicalTime` Dart).
///
/// Model bawaan identik dengan Dart. Model koreksi (opt-in) dipilih lewat [`DynamicalTime::set_model`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DynamicalTime;

impl DynamicalTime {
    /// Pilih model ΔT untuk seluruh library (dipakai juga di dalam kalender, hisab, dan gerhana).
    /// Bawaan [`DeltaTModel::Persis`] = identik dengan aplikasi PERSIS TIMES. [`DeltaTModel::Koreksi`] = koefisien
    /// NASA yang benar + IERS.
    ///
    /// Pengaturan ini global untuk seluruh proses (berlaku di semua thread).
    ///
    /// ```
    /// use persis_times::{DeltaTModel, DynamicalTime};
    /// DynamicalTime::set_model(DeltaTModel::Koreksi);
    /// assert_eq!(DynamicalTime::model(), DeltaTModel::Koreksi);
    /// DynamicalTime::set_model(DeltaTModel::Persis);
    /// ```
    pub fn set_model(model: DeltaTModel) {
        let v = match model {
            DeltaTModel::Persis => 0,
            DeltaTModel::Koreksi => 1,
        };
        ACTIVE_MODEL.store(v, Ordering::Relaxed);
    }

    /// Model ΔT yang sedang aktif.
    pub fn model() -> DeltaTModel {
        match ACTIVE_MODEL.load(Ordering::Relaxed) {
            1 => DeltaTModel::Koreksi,
            _ => DeltaTModel::Persis,
        }
    }

    /// ΔT (detik) dengan koreksi percepatan pasang-surut di luar 1955–2005.
    pub fn delta_t(&self, jd: f64) -> f64 {
        if Self::model() == DeltaTModel::Koreksi {
            return delta_t_koreksi(jd, true);
        }
        let (d_y, dlt_t) = delta_t_polynomial(jd);
        if !(1955.0..=2005.0).contains(&d_y) {
            let diff = d_y - 1955.0;
            return dlt_t + -0.000012932 * (diff * diff);
        }
        dlt_t
    }

    /// ΔT (detik) tanpa koreksi percepatan pasang-surut.
    pub fn delta_t2(&self, jd: f64) -> f64 {
        if Self::model() == DeltaTModel::Koreksi {
            return delta_t_koreksi(jd, false);
        }
        delta_t_polynomial(jd).1
    }

    /// ΔT (detik) model koreksi (dengan koreksi pasang-surut), tanpa mengubah model aktif.
    pub fn delta_t_koreksi(&self, jd: f64) -> f64 {
        delta_t_koreksi(jd, true)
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
}

/// Polinom ΔT Espenak–Meeus (NASA) tanpa koreksi percepatan pasang-surut. Mengembalikan (tahun desimal, ΔT).
#[rustfmt::skip]
fn delta_t_polynomial(jd: f64) -> (f64, f64) {
    let julian_day = JulianDay;
    let thn_m = atoi(&julian_day.jdkm(jd, 0.0, "ThnM"));
    let bln_m = atoi(&julian_day.jdkm(jd, 0.0, "BlnM"));
    let d_y = thn_m as f64 + (bln_m as f64 - 0.5) / 12.0;

    let dlt_t = if d_y <= -500.0 {
        let ku = (d_y - 1820.0) / 100.0;
        -20.0 + 32.0*(ku*ku)
    } else if d_y > -500.0 && d_y <= 500.0 {
        let ku = d_y / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        let ku4 = ku3 * ku;
        let ku5 = ku4 * ku;
        let ku6 = ku5 * ku;
        10583.6 - 1014.41*ku + 33.78311*ku2 - 5.952053*ku3 - 0.1798452*ku4 + 0.022174192*ku5 + 0.0090316521*ku6
    } else if d_y > 500.0 && d_y <= 1600.0 {
        let ku = (d_y - 1000.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        let ku4 = ku3 * ku;
        let ku5 = ku4 * ku;
        let ku6 = ku5 * ku;
        1574.2 - 556.01*ku + 71.23472*ku2 + 0.319781*ku3 - 0.8503463*ku4 - 0.005050998*ku5 + 0.0083572073*ku6
    } else if d_y > 1600.0 && d_y <= 1700.0 {
        let ku = (d_y - 1600.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        120.0 - 98.08*ku - 153.2*ku2 + ku3/0.007129
    } else if d_y > 1700.0 && d_y <= 1800.0 {
        let ku = (d_y - 1700.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        let ku4 = ku3 * ku;
        8.83 + 16.03*ku - 59.285*ku2 + 133.36*ku3 - ku4/0.01174
    } else if d_y > 1800.0 && d_y <= 1860.0 {
        let ku = (d_y - 1800.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        let ku4 = ku3 * ku;
        let ku5 = ku4 * ku;
        let ku6 = ku5 * ku;
        let ku7 = ku6 * ku;
        13.72 - 33.2447*ku + 68.612*ku2 + 4111.6*ku3 - 37436.0*ku4 + 121272.0*ku5 - 1699000.0*ku6 + 87500.0*ku7
    } else if d_y > 1860.0 && d_y <= 1900.0 {
        let ku = (d_y - 1860.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        let ku4 = ku3 * ku;
        let ku5 = ku4 * ku;
        7.62 + 57.37*ku - 2517.54*ku2 + 16806.68*ku3 - 44736.24*ku4 + ku5/0.00000233174
    } else if d_y > 1900.0 && d_y <= 1920.0 {
        let ku = (d_y - 1900.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        -2.79 + 149.4119*ku - 598.939*ku2 + 6196.6*ku3
    } else if d_y > 1920.0 && d_y <= 1941.0 {
        let ku = (d_y - 1920.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        21.2 + 84.493*ku - 761.0*ku2 + 2093.6*ku3
    } else if d_y > 1941.0 && d_y <= 1961.0 {
        let ku = (d_y - 1950.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        29.07 + 40.7*ku - ku2/0.0233 + ku3/0.002547
    } else if d_y > 1961.0 && d_y <= 1986.0 {
        let ku = (d_y - 1975.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        45.45 + 106.7*ku - ku2/0.026 - ku3/0.000718
    } else if d_y > 1986.0 && d_y <= 2005.0 {
        let ku = (d_y - 2000.0) / 100.0;
        let ku2 = ku * ku;
        let ku3 = ku2 * ku;
        let ku4 = ku3 * ku;
        let ku5 = ku4 * ku;
        63.86 + 33.45*ku - 603.74*ku2 + 1727.5*ku3 + 65181.4*ku4 + 237359.9*ku5
    } else if d_y > 2005.0 && d_y <= 2015.0 {
        let ku = d_y - 2005.0;
        64.69 + 0.293*ku
    } else if d_y > 2015.0 && d_y <= 3000.0 {
        let ku = d_y - 2015.0;
        let ku2 = ku * ku;
        67.62 + 0.3645*ku + 0.0039755*ku2
    } else {
        0.0
    };
    (d_y, dlt_t)
}

/// Polinom Espenak–Meeus (NASA, <https://eclipse.gsfc.nasa.gov/SEhelp/deltatpoly2004.html>) dengan koefisien benar.
/// Versi Dart salah ketik di 1800–1860 (suku t⁶ ×10), 1860–1900 (suku t⁵ ×10), 1900–1920 (suku t⁴ hilang), dan
/// 1986–2005 (suku t⁴ ×10). Akibatnya ΔT 1800–1860 bernilai hingga −70.000 detik, sehingga awal bulan Hijriah
/// 1246–1276 H bergeser. Di luar 1600–2005 nilainya sama dengan versi Dart.
#[rustfmt::skip]
fn delta_t_polynomial_koreksi(jd: f64) -> (f64, f64) {
    let (d_y, base) = delta_t_polynomial(jd);
    let dlt_t = if d_y > 1800.0 && d_y <= 1860.0 {
        let t = d_y - 1800.0;
        13.72 - 0.332447*t + 0.0068612*t.powi(2) + 0.0041116*t.powi(3) - 0.00037436*t.powi(4)
            + 0.0000121272*t.powi(5) - 0.0000001699*t.powi(6) + 0.000000000875*t.powi(7)
    } else if d_y > 1860.0 && d_y <= 1900.0 {
        let t = d_y - 1860.0;
        7.62 + 0.5737*t - 0.251754*t.powi(2) + 0.01680668*t.powi(3) - 0.0004473624*t.powi(4) + t.powi(5)/233174.0
    } else if d_y > 1900.0 && d_y <= 1920.0 {
        let t = d_y - 1900.0;
        -2.79 + 1.494119*t - 0.0598939*t.powi(2) + 0.0061966*t.powi(3) - 0.000197*t.powi(4)
    } else if d_y > 1986.0 && d_y <= 2005.0 {
        let t = d_y - 2000.0;
        63.86 + 0.3345*t - 0.060374*t.powi(2) + 0.0017275*t.powi(3) + 0.000651814*t.powi(4) + 0.00002373599*t.powi(5)
    } else {
        base
    };
    (d_y, dlt_t)
}

/// Tahun pertama tabel IERS.
const IERS_FIRST: f64 = 1973.0;
/// ΔT (detik) awal tahun 1973–2027 dari IERS/USNO (2027: prediksi IERS Bulletin A).
#[rustfmt::skip]
const IERS_TABLE: [f64; 55] = [
    43.37, 44.49, 45.48, 46.46, 47.52, 48.53, 49.59, 50.54, 51.38, 52.17, 52.96, 53.79, 54.34, 54.87, 55.32, 55.82, 56.3,
    56.86, 57.57, 58.31, 59.12, 59.98, 60.78, 61.63, 62.29, 62.97, 63.47, 63.83, 64.09, 64.3, 64.47, 64.57, 64.69, 64.85,
    65.15, 65.46, 65.78, 66.07, 66.32, 66.6, 66.91, 67.28, 67.64, 68.1, 68.59, 68.97, 69.22, 69.36, 69.36, 69.29, 69.2,
    69.18, 69.2, 69.2, 69.2,
];
/// Tahun terakhir tabel IERS.
const IERS_LAST: f64 = IERS_FIRST + (IERS_TABLE.len() - 1) as f64;
/// Setelah tabel, selisih terhadap polinomial diperkecil bertahap sampai tahun ini agar tidak melompat.
const IERS_BLEND_END: f64 = 2050.0;

fn iers(d_y: f64) -> f64 {
    let i = ((d_y - IERS_FIRST).floor() as usize).min(IERS_TABLE.len() - 2);
    let f = d_y - IERS_FIRST - i as f64;
    IERS_TABLE[i] + (IERS_TABLE[i + 1] - IERS_TABLE[i]) * f
}

/// Koreksi percepatan pasang-surut yang dipakai `delta_t` di luar 1955–2005.
fn tidal(d_y: f64) -> f64 {
    if !(1955.0..=2005.0).contains(&d_y) {
        let diff = d_y - 1955.0;
        return -0.000012932 * (diff * diff);
    }
    0.0
}

/// ΔT model koreksi; `with_tidal` = sertakan koreksi pasang-surut (seperti `delta_t`, bukan `delta_t2`).
fn delta_t_koreksi(jd: f64, with_tidal: bool) -> f64 {
    let (d_y, dlt_t) = delta_t_polynomial_koreksi(jd);
    if (IERS_FIRST..=IERS_LAST).contains(&d_y) {
        return iers(d_y);
    }
    let tid = |y: f64| if with_tidal { tidal(y) } else { 0.0 };
    let model = dlt_t + tid(d_y);
    if d_y > IERS_LAST && d_y < IERS_BLEND_END {
        let u = IERS_LAST - 2015.0;
        let model_at_last = 67.62 + 0.3645 * u + 0.0039755 * u.powi(2) + tid(IERS_LAST);
        let gap = IERS_TABLE[IERS_TABLE.len() - 1] - model_at_last;
        return model + gap * (1.0 - (d_y - IERS_LAST) / (IERS_BLEND_END - IERS_LAST));
    }
    model
}
