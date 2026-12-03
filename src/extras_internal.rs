//! Port `extras_internal.go` (extras/Internal.java, extras/internal.ts): semantik Dart/JS tambahan yang tidak ada di
//! `dart.rs` serta utilitas tanggal sipil (aritmetika hari murni, bebas zona waktu mesin).
//!
//! CATATAN Rust: regex Go (`extrasJsInt`, `extrasCIWord`, ...) ditulis ulang sebagai pemrosesan string manual
//! (tanpa dependency `regex`).

use crate::TanggalSipil;
use crate::dart::pad_start;

/// CJDN 1 Jan 1970.
const EXTRAS_CJDN_EPOCH: i64 = 2440588;

/// Dart `num.clamp(lo, hi)`: NaN.clamp(lo, hi) menghasilkan hi; lo NaN menghasilkan lo.
pub(crate) fn extras_dclamp(x: f64, lo: f64, hi: f64) -> f64 {
    if lo.is_nan() {
        return lo;
    }
    if x < lo {
        return lo;
    }
    if x > hi || x.is_nan() {
        return hi;
    }
    x
}

/// Hari sejak 1 Jan 1970 dari tanggal proleptik Gregorian (algoritme `days_from_civil` H. Hinnant).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Kebalikan [`days_from_civil`].
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Hari sejak 1 Jan 1970 untuk tanggal sipil dengan nilai di luar rentang dinormalkan (seperti JS/Dart
/// `DateTime(y, m, d)` / Go `time.Date(y, 1, 1).AddDate(0, m-1, 0).AddDate(0, 0, d-1)`).
fn extras_epoch_day(tahun: i32, bulan: i32, tanggal: i32) -> i64 {
    let m0 = i64::from(bulan) - 1;
    let y = i64::from(tahun) + m0.div_euclid(12);
    let m = m0.rem_euclid(12) + 1;
    days_from_civil(y, m, 1) + i64::from(tanggal) - 1
}

fn extras_sipil_dari_epoch_day(days: i64) -> TanggalSipil {
    let (y, m, d) = civil_from_days(days);
    TanggalSipil { tahun: y as i32, bulan: m as i32, tanggal: d as i32 }
}

/// Normalisasi tanggal sipil (mis. 32 Januari → 1 Februari), setara konstruktor `DateTime(y, m, d)` Dart.
pub(crate) fn extras_normalisasi_tanggal(tahun: i32, bulan: i32, tanggal: i32) -> TanggalSipil {
    extras_sipil_dari_epoch_day(extras_epoch_day(tahun, bulan, tanggal))
}

/// Tanggal sipil → CJDN (Chronological Julian Day Number; 1 Jan 1970 = 2440588).
pub(crate) fn extras_tanggal_ke_cjdn(tahun: i32, bulan: i32, tanggal: i32) -> i64 {
    extras_epoch_day(tahun, bulan, tanggal) + EXTRAS_CJDN_EPOCH
}

/// CJDN → tanggal sipil.
pub(crate) fn extras_cjdn_ke_tanggal_sipil(cjdn: i64) -> TanggalSipil {
    extras_sipil_dari_epoch_day(cjdn - EXTRAS_CJDN_EPOCH)
}

/// Format seperti `DateTime(y, m, d).toIso8601String()` Dart: `yyyy-MM-ddT00:00:00.000`.
pub(crate) fn extras_iso_tanggal(t: TanggalSipil) -> String {
    let mut y = t.tahun;
    // Dart: tahun 0..9999 → 4 digit; di luar itu bertanda dan 6 digit.
    let ys = if (0..=9999).contains(&y) {
        extras_pad(y, 4)
    } else {
        let mut sign = "+";
        if y < 0 {
            sign = "-";
            y = -y;
        }
        format!("{sign}{}", extras_pad(y, 6))
    };
    format!("{ys}-{}-{}T00:00:00.000", extras_pad(t.bulan, 2), extras_pad(t.tanggal, 2))
}

fn extras_pad(n: i32, width: usize) -> String {
    pad_start(&n.to_string(), width, '0')
}

/// Karakter termasuk whitespace JS (`\s`)?
pub(crate) fn extras_is_js_ws(r: char) -> bool {
    matches!(
        r,
        '\t' | '\n'
            | '\u{000B}'
            | '\u{000C}'
            | '\r'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    ) || ('\u{2000}'..='\u{200A}').contains(&r)
}

/// `String.prototype.trim()` JavaScript (membuang whitespace Unicode, mis. NBSP).
pub(crate) fn extras_js_trim(s: &str) -> &str {
    s.trim_matches(extras_is_js_ws)
}

/// Panjang (byte) deretan whitespace JS mulai dari indeks byte `p` (`\s*`).
pub(crate) fn extras_ws_len(s: &str, p: usize) -> usize {
    s[p..].chars().take_while(|&c| extras_is_js_ws(c)).map(char::len_utf8).sum()
}

/// `Number.parseInt(s, 10)` JavaScript: awalan bilangan bulat (`^\s*([+-]?[0-9]+)`), NaN bila tidak ada.
pub(crate) fn extras_parse_int_js(s: &str) -> f64 {
    let t = &s[extras_ws_len(s, 0)..];
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let mulai_digit = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == mulai_digit {
        return f64::NAN;
    }
    t[..i].parse::<f64>().unwrap_or(f64::NAN)
}

/// Apakah `s[p..]` diawali kata ASCII `w` (tanpa membedakan huruf besar/kecil, hanya ASCII; seperti
/// `CASE_INSENSITIVE` Java / flag `i` JS tanpa `u`)? Pengganti `extrasCIWord` Go.
pub(crate) fn extras_ci_word_at(s: &str, p: usize, w: &str) -> bool {
    let b = &s.as_bytes()[p..];
    b.len() >= w.len() && b[..w.len()].eq_ignore_ascii_case(w.as_bytes())
}

/// Karakter kata ASCII (`\w` RE2/JS tanpa `u`).
pub(crate) fn extras_is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tanggal_sipil_dinormalkan() {
        assert_eq!(extras_normalisasi_tanggal(2026, 1, 32), TanggalSipil::new(2026, 2, 1));
        assert_eq!(extras_normalisasi_tanggal(2026, 13, 1), TanggalSipil::new(2027, 1, 1));
        assert_eq!(extras_normalisasi_tanggal(2026, 0, 0), TanggalSipil::new(2025, 11, 30));
        assert_eq!(extras_normalisasi_tanggal(2024, 2, 30), TanggalSipil::new(2024, 3, 1));
        assert_eq!(extras_tanggal_ke_cjdn(1970, 1, 1), 2440588);
        assert_eq!(extras_tanggal_ke_cjdn(2000, 1, 1), 2451545);
        assert_eq!(extras_cjdn_ke_tanggal_sipil(2451545), TanggalSipil::new(2000, 1, 1));
        assert_eq!(extras_cjdn_ke_tanggal_sipil(1721060), TanggalSipil::new(0, 1, 1));
        assert_eq!(extras_iso_tanggal(TanggalSipil::new(2026, 2, 9)), "2026-02-09T00:00:00.000");
        assert_eq!(extras_iso_tanggal(TanggalSipil::new(-5, 2, 9)), "-000005-02-09T00:00:00.000");
        assert_eq!(extras_iso_tanggal(TanggalSipil::new(10000, 2, 9)), "+010000-02-09T00:00:00.000");
    }

    #[test]
    fn parse_int_js() {
        assert_eq!(extras_parse_int_js("  2026"), 2026.0);
        assert_eq!(extras_parse_int_js("\u{00A0}-07x"), -7.0);
        assert!(extras_parse_int_js("x1").is_nan());
        assert!(extras_parse_int_js("+").is_nan());
        assert_eq!(extras_js_trim("\u{00A0} a b \u{3000}"), "a b");
    }
}
