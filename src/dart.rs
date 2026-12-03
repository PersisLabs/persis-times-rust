//! Helper semantik angka Dart/JS. Port Rust menerjemahkan rumus baris per baris dari port Go/Java, jadi operasi yang
//! perilakunya berbeda di Rust (modulo, pembulatan, format angka) harus lewat helper ini.

/// Dart `a % b`: modulo Euclidean, hasil selalu >= 0.
pub(crate) fn dart_mod(a: f64, b: f64) -> f64 {
    let r = a % b;
    if r < 0.0 { r + b.abs() } else { r }
}

/// Dart `x.round()` / `roundToDouble()`: .5 menjauhi nol.
pub(crate) fn dart_round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    if x >= 0.0 {
        let f = x.floor();
        if x - f >= 0.5 { f + 1.0 } else { f }
    } else {
        let c = x.ceil();
        if c - x >= 0.5 { c - 1.0 } else { c }
    }
}

/// Dart `a ~/ b` sebagai double (dipotong ke arah nol).
#[allow(dead_code)] // tidak dipakai port Rust, dipertahankan sesuai tabel PORTING.md
pub(crate) fn dart_idiv(a: f64, b: f64) -> f64 {
    dart_trunc(a / b)
}

/// Dart `x.truncate()` sebagai double (dipotong ke arah nol).
pub(crate) fn dart_trunc(x: f64) -> f64 {
    if x < 0.0 { x.ceil() } else { x.floor() }
}

/// Dart `x.toInt()`: dipotong ke arah nol; panic untuk NaN/±Inf seperti Dart (UnsupportedError).
pub(crate) fn dart_to_int(x: f64) -> i64 {
    if !x.is_finite() {
        panic!("Unsupported operation: Infinity or NaN toInt: {}", dart_str(x));
    }
    x as i64
}

/// Seperti [`dart_to_int`] untuk indeks slice; panic bila negatif (Dart: RangeError).
pub(crate) fn dart_index(x: f64) -> usize {
    let i = dart_to_int(x);
    usize::try_from(i).unwrap_or_else(|_| panic!("RangeError (index): Invalid value: {i}"))
}

/// Dart `double.toString()` (juga interpolasi `"$x"` untuk double).
pub(crate) fn dart_str(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    // Digit terpendek yang round-trip (sama dengan ECMAScript Number::toString).
    let e = format!("{:e}", x.abs()); // d.dddde±X
    let (mant, exp) = e.split_once('e').expect("format {:e}");
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let exp: i32 = exp.parse().expect("eksponen");
    let k = digits.len() as i32;
    let n = exp + 1; // x = 0.digits × 10^n
    let out = if k <= n && n <= 21 {
        format!("{digits}{}.0", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let ee = n - 1;
        let mut s = digits[..1].to_string();
        if k > 1 {
            s.push('.');
            s.push_str(&digits[1..]);
        }
        if ee >= 0 {
            s.push_str(&format!("e+{ee}"));
        } else {
            s.push_str(&format!("e-{}", -ee));
        }
        s
    };
    if x < 0.0 { format!("-{out}") } else { out }
}

/// JS `String(x)` / `` `${x}` ``: seperti [`dart_str`] tetapi bilangan bulat tanpa ".0".
pub(crate) fn js_str(x: f64) -> String {
    let s = dart_str(x);
    if s == "-0.0" {
        return "0".into();
    }
    match s.strip_suffix(".0") {
        Some(t) => t.to_string(),
        None => s,
    }
}

/// Bukan `None`, bukan NaN, bukan ±Inf.
pub(crate) fn is_finite_num(x: Option<f64>) -> bool {
    matches!(x, Some(v) if v.is_finite())
}

/// Dart `x.toStringAsFixed(n)` (= JS `toFixed`): pembulatan setengah menjauhi nol dari nilai biner eksak; notasi
/// eksponen untuk |x| >= 1e21.
pub(crate) fn to_fixed(x: f64, n: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x.abs() >= 1e21 {
        return dart_str(x);
    }
    let a = x.abs();
    let k = exact_frac_digits(a);
    let s = if k <= n {
        // Representasi desimal eksak sudah muat dalam n digit.
        format!("{a:.n$}")
    } else {
        // Uraian desimal eksak (format Rust eksak untuk presisi >= jumlah digit pecahan), lalu bulatkan .5 ke atas.
        let exact = format!("{a:.k$}");
        round_half_up(&exact, n)
    };
    if x < 0.0 { format!("-{s}") } else { s }
}

/// Jumlah digit pecahan pada uraian desimal eksak bilangan biner a (>= 0, berhingga).
fn exact_frac_digits(a: f64) -> usize {
    if a == 0.0 {
        return 0;
    }
    let bits = a.to_bits();
    let exp_bits = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (mant, e2) = if exp_bits == 0 { (frac, -1074) } else { (frac | (1u64 << 52), exp_bits - 1075) };
    let e = e2 + mant.trailing_zeros() as i32; // a = ganjil × 2^e
    if e >= 0 { 0 } else { (-e) as usize }
}

/// Bulatkan string desimal eksak "123.456789" ke n digit pecahan, setengah ke atas.
fn round_half_up(exact: &str, n: usize) -> String {
    let (int_part, frac_part) = exact.split_once('.').unwrap_or((exact, ""));
    let mut digits: Vec<u8> = int_part.bytes().chain(frac_part.bytes().take(n)).collect();
    let round_up = frac_part.as_bytes().get(n).is_some_and(|d| *d >= b'5');
    if round_up {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let s = String::from_utf8(digits).expect("ASCII");
    if n == 0 {
        s
    } else {
        let split = s.len() - n;
        format!("{}.{}", &s[..split], &s[split..])
    }
}

/// JS `s.padStart(width, pad)` untuk teks ASCII.
pub(crate) fn pad_start(s: &str, width: usize, pad: char) -> String {
    let len = s.chars().count();
    if len >= width {
        return s.to_string();
    }
    let mut out: String = std::iter::repeat_n(pad, width - len).collect();
    out.push_str(s);
    out
}

/// JS `Number.parseFloat` / Dart `double.parse` untuk keluaran toFixed/dart_str; NaN bila gagal.
pub(crate) fn parse_float(s: &str) -> f64 {
    let t = s.trim();
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// Dart `NaN.clamp(lo, hi)` menghasilkan hi; selain itu clamp biasa.
#[allow(dead_code)] // tidak dipakai port Rust, dipertahankan sesuai tabel PORTING.md
pub(crate) fn dart_clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x.is_nan() {
        return hi;
    }
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

/// Dart `int.clamp(lo, hi)`.
pub(crate) fn dart_clamp_int(x: i64, lo: i64, hi: i64) -> i64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

/// JS `Math.min`: NaN menular, -0 < +0.
pub(crate) fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() { a } else { b };
    }
    if a < b { a } else { b }
}

/// JS `Math.max`: NaN menular, +0 > -0.
pub(crate) fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() { b } else { a };
    }
    if a > b { a } else { b }
}

/// JS `Math.sign` (±0 dan NaN dipertahankan).
#[allow(dead_code)] // tidak dipakai port Rust, dipertahankan sesuai tabel PORTING.md
pub(crate) fn js_sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// Java `Integer.parseInt` / Dart `int.parse`: panic bila bukan bilangan bulat (seperti exception Dart).
pub(crate) fn atoi(s: &str) -> i64 {
    s.parse::<i64>().unwrap_or_else(|_| panic!("FormatException: {s}"))
}

/// Operator ternary untuk string.
pub(crate) fn pick<'a>(cond: bool, a: &'a str, b: &'a str) -> &'a str {
    if cond { a } else { b }
}

/// `opt.replace(" ", "").toUpperCase()`.
pub(crate) fn clean_opt(opt: &str) -> String {
    opt.replace(' ', "").to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dart_str_seperti_dart() {
        let cases = [
            (1.0, "1.0"),
            (-0.0, "-0.0"),
            (0.1, "0.1"),
            (123456789.0, "123456789.0"),
            (1e21, "1e+21"),
            (1e20, "100000000000000000000.0"),
            (1.5e-7, "1.5e-7"),
            (0.000001, "0.000001"),
            (2451545.123456789, "2451545.123456789"),
            (-12.5, "-12.5"),
            (f64::NAN, "NaN"),
            (f64::NEG_INFINITY, "-Infinity"),
        ];
        for (x, want) in cases {
            assert_eq!(dart_str(x), want, "{x:e}");
        }
        assert_eq!(js_str(5.0), "5");
        assert_eq!(js_str(-0.0), "0");
    }

    #[test]
    fn to_fixed_seperti_js() {
        let cases = [
            (0.5, 0, "1"),
            (2.5, 0, "3"),
            (1.125, 2, "1.13"),
            (1.005, 2, "1.00"), // 1.005 biner sedikit di bawah 1.005
            (-1.5, 0, "-2"),
            (-0.001, 2, "-0.00"),
            (-0.0, 2, "0.00"),
            (9.995, 2, "9.99"),
            (99.5, 0, "100"),
            (0.0, 3, "0.000"),
            (1234.5678, 1, "1234.6"),
            (1e21, 2, "1e+21"),
            (5e-324, 2, "0.00"),
            (0.3, 20, "0.29999999999999998890"),
        ];
        for (x, n, want) in cases {
            assert_eq!(to_fixed(x, n), want, "{x}.toFixed({n})");
        }
    }

    #[test]
    fn modulo_dan_round() {
        assert_eq!(dart_mod(-1.0, 360.0), 359.0);
        assert_eq!(dart_mod(370.0, -360.0), 10.0);
        assert_eq!(dart_round(-2.5), -3.0);
        assert_eq!(dart_round(2.4999), 2.0);
        assert_eq!(dart_trunc(-2.7), -2.0);
        assert_eq!(pad_start("7", 2, '0'), "07");
        assert!(parse_float("abc").is_nan());
    }
}
