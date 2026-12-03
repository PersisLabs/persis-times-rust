use std::f64::consts::PI;

use crate::SafeMath;
use crate::dart::{clean_opt, dart_round, dart_str, dart_trunc, js_str, pad_start, parse_float, pick, to_fixed};

/// Konversi sudut, modulo, pembulatan, dan format jam/derajat (port `MathFunction` Dart).
///
/// ```
/// use persis_times::MathFunction;
/// let mf = MathFunction;
/// assert_eq!(mf.dhhm(17.9333, "HH:MM", 0, ""), "17:56");
/// assert_eq!(mf.round_double(2.345, 2), "2.35");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MathFunction;

impl MathFunction {
    /// Radian → derajat.
    pub fn deg(&self, x: f64) -> f64 {
        (x * 180.0) / PI
    }

    /// Derajat → radian.
    pub fn rad(&self, x: f64) -> f64 {
        (x * PI) / 180.0
    }

    /// `mod` Dart: `a - m*floor(a/m)`; 0 bila input tidak valid. (`mod` adalah kata kunci Rust.)
    pub fn modulo(&self, a: f64, m: f64) -> f64 {
        if !a.is_finite() || !m.is_finite() || m == 0.0 {
            return 0.0;
        }
        let quotient = SafeMath::safe_div(a, m, 0.0);
        a - m * quotient.floor()
    }

    /// floor; 0 bila tidak berhingga.
    pub fn floor(&self, value: f64) -> f64 {
        if !value.is_finite() { 0.0 } else { value.floor() }
    }

    pub fn abs(&self, x: f64) -> f64 {
        x.abs()
    }

    /// 1, -1, atau 0.
    pub fn sign(&self, x: f64) -> f64 {
        if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            0.0
        }
    }

    /// `x.toStringAsFixed(decimals)` Dart (pembulatan .5 menjauhi nol dari nilai biner eksak). Panic bila `decimals`
    /// di luar 0..=100 (Dart: RangeError).
    pub fn round_double(&self, value: f64, decimals: i32) -> String {
        let n = usize::try_from(decimals)
            .ok()
            .filter(|n| *n <= 100)
            .unwrap_or_else(|| panic!("RangeError: toStringAsFixed fractionDigits {decimals}"));
        to_fixed(value, n)
    }

    /// Potong ke `decimals` desimal (Dart default 2).
    pub fn trunc(&self, value: f64, decimals: f64) -> f64 {
        let m = 10f64.powf(decimals);
        dart_trunc(value * m) / m
    }

    /// Pembulatan manual ala RoundTo (Dart default place 2); hasil string ala `double.toString()` Dart.
    pub fn round_to(&self, x_dec: f64, place: f64) -> String {
        let a = 10f64.powf(place);
        let h = if x_dec >= 0.0 { self.floor(x_dec * a + 0.5) / a } else { -self.floor(self.abs(x_dec) * a + 0.5) / a };
        dart_str(h)
    }

    pub fn round_up(&self, value: f64, decimals: f64) -> f64 {
        let m = 10f64.powf(decimals);
        (value * m).ceil() / m
    }

    /// Jam desimal → `"HH:MM:SS"` (atau `"HHMMSS"`, `"MMSS"`, `"HH:MM"`).
    /// Default Dart: `opt_result` "HH:MM:SS", `sec_dec_places` 2, `pos_neg_sign` "".
    pub fn dhhms(&self, d_hrs: f64, opt_result: &str, sec_dec_places: i32, pos_neg_sign: &str) -> String {
        let u_d_hrs = self.abs(d_hrs);
        let mut u_hrs = self.floor(u_d_hrs);
        let u_d_min = (u_d_hrs - u_hrs) * 60.0;
        let mut u_min = self.floor(u_d_min);
        let u_d_sec = (u_d_min - u_min) * 60.0;

        let mut u_sec = self.round_double(u_d_sec, sec_dec_places);
        if parse_float(&u_sec) == 60.0 {
            u_sec = self.round_double(0.0, sec_dec_places);
            u_min += 1.0;
        }
        if u_min == 60.0 {
            u_min = 0.0;
            u_hrs += 1.0;
        }

        let h = dart_trunc(u_hrs);
        let m = dart_trunc(u_min);
        let s_hrs = if h < 10.0 { format!("0{}", js_str(h)) } else { js_str(h) };
        let s_min = if m < 10.0 { format!("0{}", js_str(m)) } else { js_str(m) };
        let s_sec = if parse_float(&u_sec) < 10.0 { format!("0{u_sec}") } else { u_sec };

        let pns = if pos_neg_sign == "+-" {
            if d_hrs > 0.0 {
                "+"
            } else if d_hrs < 0.0 {
                "-"
            } else {
                ""
            }
        } else if d_hrs < 0.0 {
            "-"
        } else {
            ""
        };

        match opt_result {
            "HHMMSS" => format!("{pns}{s_hrs}h {s_min}m {s_sec}s"),
            "MMSS" => format!("{pns}{s_min}m {s_sec}s"),
            "HH:MM" => format!("{pns}{s_hrs}:{s_min}"),
            _ => format!("{pns}{s_hrs}:{s_min}:{s_sec}"),
        }
    }

    /// Jam desimal → `"HH:MM"` dengan menit dibulatkan.
    /// Default Dart: `opt_result` "HH:MM", `min_dec_places` 0, `pos_neg_sign` "".
    pub fn dhhm(&self, d_hrs: f64, opt_result: &str, min_dec_places: i32, pos_neg_sign: &str) -> String {
        let is_neg = d_hrs < 0.0;
        let u_d_hrs = d_hrs.abs();
        let hrs = u_d_hrs.floor();
        let dec_min = (u_d_hrs - hrs) * 60.0;

        let mins_rounded = if min_dec_places == 0 {
            dart_round(dec_min)
        } else {
            parse_float(&self.round_double(dec_min, min_dec_places))
        };

        let mut hrs2 = hrs;
        let mut mins = mins_rounded;
        if mins >= 60.0 {
            mins -= 60.0;
            hrs2 += 1.0;
        }

        let s_hrs = pad_start(&js_str(hrs2), 2, '0');
        let s_min = if min_dec_places == 0 {
            pad_start(&js_str(dart_trunc(mins)), 2, '0')
        } else {
            pad_start(&self.round_double(mins, min_dec_places), 2 + 1 + min_dec_places as usize, '0')
        };

        let pns = if pos_neg_sign == "+-" {
            if d_hrs > 0.0 {
                "+"
            } else if d_hrs < 0.0 {
                "-"
            } else {
                ""
            }
        } else if is_neg {
            "-"
        } else {
            ""
        };

        if opt_result == "HHMM" { format!("{pns}{s_hrs}h {s_min}m") } else { format!("{pns}{s_hrs}:{s_min}") }
    }

    /// Derajat desimal → derajat, menit, detik.
    ///
    /// `opt_result`: "DMMSS" (default, juga ""), "DDMMSS", "DDDMMSS", "\[D\]", "\[M\]", "\[S\]", "D", "M", "S", "MSS",
    /// "DMM", "DDMM", "DDDMM", "DD", "DDD", "MM", "MMSS", "MS", "SS", "DM", "DMS". `sdp`: jumlah desimal detik
    /// (`None` = 3). `pos_neg_sign`: "", "+/-", "B"/"BUJUR" (BT/BB), "L"/"LINTANG" (LU/LS), "LON" (E/W),
    /// "LAT" (N/S).
    pub fn dddms(&self, x_dec_deg: f64, opt_result: &str, sdp: Option<i32>, pos_neg_sign: &str) -> String {
        let abs_dec_deg = x_dec_deg.abs();
        let mut abs_deg = abs_dec_deg.floor();
        let abs_dec_min = (abs_dec_deg - abs_deg) * 60.0;
        let mut abs_min = abs_dec_min.floor();
        let abs_dec_sec = (abs_dec_min - abs_min) * 60.0;

        let mut places = sdp.unwrap_or(3);
        if !(-16..=16).contains(&places) {
            places = 3;
        }
        let places = places.unsigned_abs() as usize;

        let sec_str_fixed = to_fixed(abs_dec_sec, places);
        let abs_sec = parse_float(&sec_str_fixed);
        if abs_sec == 60.0 {
            abs_min += 1.0;
        }
        if abs_min == 60.0 {
            abs_min = 0.0;
            abs_deg += 1.0;
        }

        let pos = x_dec_deg >= 0.0;
        let (pns, lls) = match clean_opt(pos_neg_sign).as_str() {
            "+/-" | "-/+" | "+-" | "-+" => (pick(pos, "+", "-"), ""),
            "B" | "BUJUR" => ("", pick(pos, " BT", " BB")),
            "L" | "LINTANG" => ("", pick(pos, " LU", " LS")),
            "LON" | "LONG" | "LONGITUDE" => ("", pick(pos, "E", "W")),
            "LAT" | "LATITUDE" => ("", pick(pos, "N", "S")),
            _ => (pick(pos, "", "-"), ""),
        };

        let deg0 = js_str(dart_trunc(abs_deg));
        let deg00 = pad_start(&deg0, 2, '0');
        let deg000 = pad_start(&deg0, 3, '0');
        let min0 = js_str(dart_trunc(abs_min));
        let min00 = pad_start(&min0, 2, '0');
        let sec_width = if places == 0 { 2 } else { places + 3 };
        let sec00x = pad_start(&sec_str_fixed, sec_width, '0');
        let s = &sec_str_fixed;

        match clean_opt(opt_result).as_str() {
            "DDMMSS" => format!("{pns}{deg00}° {min00}’ {sec00x}”{lls}"),
            "DDDMMSS" => format!("{pns}{deg000}° {min00}’ {sec00x}”{lls}"),
            "[D]" => format!("{pns}{deg0}"),
            "[M]" => format!("{pns}{min0}"),
            "[S]" => format!("{pns}{s}"),
            "D" => format!("{pns}{deg0}° {lls}"),
            "M" => format!("{pns}{min0}’ {lls}"),
            "S" => format!("{pns}{s}”{lls}"),
            "MSS" => format!("{pns}{min0}’ {sec00x}”{lls}"),
            "DMM" => format!("{pns}{deg0}° {min00}’ {lls}"),
            "DDMM" => format!("{pns}{deg00}° {min00}’ {lls}"),
            "DDDMM" => format!("{pns}{deg000}° {min00}’ {lls}"),
            "DD" => format!("{pns}{deg00}° {lls}"),
            "DDD" => format!("{pns}{deg000}° {lls}"),
            "MM" => format!("{pns}{min00}’ {lls}"),
            "MMSS" => format!("{pns}{min00}’ {sec00x}”{lls}"),
            "MS" => format!("{pns}{min0}’ {s}”{lls}"),
            "SS" => format!("{pns}{sec00x}”{lls}"),
            "DM" => format!("{pns}{deg0}° {min0}’ {lls}"),
            "DMS" => format!("{pns}{deg0}° {min0}’ {s}”{lls}"),
            _ => format!("{pns}{deg0}° {min00}’ {sec00x}”{lls}"),
        }
    }

    /// Format derajat versi 2: "DDMMSS" (default), "MMSS", "SS", "BBBT", "LULS".
    /// Default Dart: `opt_result` "DDMMSS", `sdp` 2, `pos_neg_sign` "".
    pub fn dddms2(&self, d_deg: f64, opt_result: &str, sdp: i32, pos_neg_sign: &str) -> String {
        let u_d_deg = self.abs(d_deg);
        let mut u_deg = to_fixed(self.floor(u_d_deg), 0);
        let u_d_min = (u_d_deg - parse_float(&u_deg)) * 60.0;
        let mut u_min = to_fixed(self.floor(u_d_min), 0);
        let u_d_sec = (u_d_min - parse_float(&u_min)) * 60.0;
        let mut u_sec = self.round_double(u_d_sec, sdp);

        if parse_float(&u_sec) == 60.0 {
            u_sec = self.round_double(0.0, sdp);
            u_min = to_fixed(parse_float(&u_min) + 1.0, 0);
        }
        if parse_float(&u_min) == 60.0 {
            u_min = "0".into();
            u_deg = to_fixed(parse_float(&u_deg) + 1.0, 0);
        }

        let pns = if pos_neg_sign == "+-" {
            if d_deg > 0.0 {
                "+"
            } else if d_deg < 0.0 {
                "-"
            } else {
                ""
            }
        } else if d_deg < 0.0 {
            "-"
        } else {
            ""
        };
        let bbbt = pick(d_deg > 0.0, "BT", "BB");
        let luls = pick(d_deg > 0.0, "LU", "LS");

        match opt_result {
            "MMSS" => format!("{pns}{u_min}’ {u_sec}”"),
            "SS" => format!("{pns}{u_sec}”"),
            "BBBT" => format!("{pns}{u_deg}° {u_min}’ {u_sec}” {bbbt}"),
            "LULS" => format!("{pns}{u_deg}° {u_min}’ {u_sec}” {luls}"),
            _ => format!("{pns}{u_deg}° {u_min}’ {u_sec}”"),
        }
    }

    /// Interpolasi dari lima nilai tabular (`opt_result` 0..4).
    pub fn interp5(&self, x_m2: f64, x_m1: f64, x00: f64, x_p1: f64, x_p2: f64, opt_result: i32) -> f64 {
        interp5_core(x_m1 - x_m2, x00 - x_m1, x_p1 - x00, x_p2 - x_p1, x00, opt_result)
    }

    /// Seperti [`interp5`](Self::interp5) untuk sudut (selisih dimodulo 360).
    pub fn interp5_angle(&self, x_m2: f64, x_m1: f64, x00: f64, x_p1: f64, x_p2: f64, opt_result: i32) -> f64 {
        interp5_core(
            self.modulo(x_m1 - x_m2, 360.0),
            self.modulo(x00 - x_m1, 360.0),
            self.modulo(x_p1 - x00, 360.0),
            self.modulo(x_p2 - x_p1, 360.0),
            x00,
            opt_result,
        )
    }

    /// Angka berhingga, selain itu `None`.
    pub fn safe_num(&self, v: Option<f64>) -> Option<f64> {
        v.filter(|d| d.is_finite())
    }
}

fn interp5_core(a: f64, b: f64, c: f64, d: f64, x00: f64, opt_result: i32) -> f64 {
    let e = b - a;
    let f = c - b;
    let g = d - c;
    let h = f - e;
    let j = g - f;
    let k = j - h;
    match opt_result {
        1 => (b + c) / 2.0 - (h + j) / 12.0,
        2 => f / 2.0 - k / 24.0,
        3 => (h + j) / 12.0,
        4 => k / 24.0,
        _ => x00,
    }
}
