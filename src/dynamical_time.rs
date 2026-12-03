use crate::JulianDay;
use crate::dart::atoi;

/// ΔT (selisih TD − UT) menurut polinom Espenak–Meeus (port `DynamicalTime` Dart).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DynamicalTime;

impl DynamicalTime {
    /// ΔT (detik) dengan koreksi percepatan pasang-surut di luar 1955–2005.
    pub fn delta_t(&self, jd: f64) -> f64 {
        let (d_y, dlt_t) = delta_t_polynomial(jd);
        if !(1955.0..=2005.0).contains(&d_y) {
            let diff = d_y - 1955.0;
            return dlt_t + -0.000012932 * (diff * diff);
        }
        dlt_t
    }

    /// ΔT (detik) tanpa koreksi percepatan pasang-surut.
    pub fn delta_t2(&self, jd: f64) -> f64 {
        delta_t_polynomial(jd).1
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
