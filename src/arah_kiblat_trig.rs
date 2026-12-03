//! Fungsi trigonometri ArahKiblat dengan reduksi argumen ala fdlibm.
//!
//! CATATAN Go: math.Cos/math.Tan Go mereduksi argumen dengan π/4 tiga-bagian (Cody–Waite) sehingga di dekat
//! kelipatan ganjil π/2 hasilnya meleset beberapa ULP (mis. math.Cos(π/2) = 6.123233995736757e-17, Java/V8 =
//! 6.123233995736766e-17). BayanganQiblatHarian di lintang 0° memakai tan(90°)·cos(p) dengan p ≈ 90°, sehingga
//! selisih itu membuat argumen acos keluar dari [-1, 1] (null di Go, angka di Dart). Helper berikut mereduksi
//! argumen dengan konstanta π/2 berpresisi tinggi ala fdlibm (__ieee754_rem_pio2 kasus menengah), lalu memakai
//! sin/cos pada sisa |y| ≤ π/4 (tanpa reduksi lagi), sehingga hasilnya sama dengan libm Java/V8.
//!
//! CATATAN Rust: libm sistem (macOS vs glibc) juga berbeda di dekat π/2, jadi helper ini dipakai apa adanya agar
//! hasil tidak bergantung OS.

// Literal fdlibm ditulis apa adanya (nilainya terbaca sama persis sebagai f64).
#![allow(clippy::excessive_precision, clippy::approx_constant)]

const ARAH_KIBLAT_INV_PIO2: f64 = 6.36619772367581382433e-01;
const ARAH_KIBLAT_PIO2_1: f64 = 1.57079632673412561417e+00;
const ARAH_KIBLAT_PIO2_1T: f64 = 6.07710050650619224932e-11;
const ARAH_KIBLAT_PIO2_2: f64 = 6.07710050630396597660e-11;
const ARAH_KIBLAT_PIO2_2T: f64 = 2.02226624879595063154e-21;
const ARAH_KIBLAT_PIO2_3: f64 = 2.02226624871116645580e-21;
const ARAH_KIBLAT_PIO2_3T: f64 = 8.47842766036889956997e-32;

/// Eksponen hasil `math.Frexp` Go: x = frac × 2^exp dengan |frac| ∈ [0.5, 1); 0 untuk ±0, NaN, ±Inf.
fn frexp_exp(x: f64) -> i32 {
    if x == 0.0 || x.is_nan() || x.is_infinite() {
        return 0;
    }
    let mut x = x;
    let mut exp = 0;
    // Subnormal: normalkan dulu (seperti Go).
    if x.abs() < f64::MIN_POSITIVE {
        x *= (1u64 << 52) as f64;
        exp = -52;
    }
    let bits = x.to_bits();
    exp + ((bits >> 52) & 0x7ff) as i32 - 1022
}

/// x = n·π/2 + (y0 + y1), |y0 + y1| ≲ π/4. `None` bila |x| terlalu besar untuk kasus menengah.
fn arah_kiblat_rem_pio2(x: f64) -> Option<(i64, f64, f64)> {
    if x.is_nan() || x.is_infinite() || x.abs() > 1e6 {
        return None;
    }
    let fn_ = (x * ARAH_KIBLAT_INV_PIO2).round();
    let n = fn_ as i64;
    let mut r = x - fn_ * ARAH_KIBLAT_PIO2_1;
    let mut w = fn_ * ARAH_KIBLAT_PIO2_1T;
    let mut y0 = r - w;
    let ex = frexp_exp(x);
    let mut ey = frexp_exp(y0);
    if ex - ey > 16 {
        let mut t = r;
        w = fn_ * ARAH_KIBLAT_PIO2_2;
        r = t - w;
        w = fn_ * ARAH_KIBLAT_PIO2_2T - ((t - r) - w);
        y0 = r - w;
        ey = frexp_exp(y0);
        if ex - ey > 49 {
            t = r;
            w = fn_ * ARAH_KIBLAT_PIO2_3;
            r = t - w;
            w = fn_ * ARAH_KIBLAT_PIO2_3T - ((t - r) - w);
            y0 = r - w;
        }
    }
    let y1 = (r - y0) - w;
    Some((n, y0, y1))
}

/// cos(x) dengan reduksi argumen berpresisi tinggi (lihat catatan modul).
pub(crate) fn arah_kiblat_cos(x: f64) -> f64 {
    let Some((n, y0, y1)) = arah_kiblat_rem_pio2(x) else {
        return x.cos();
    };
    let s = y0.sin() + y1 * y0.cos();
    let c = y0.cos() - y1 * y0.sin();
    match n & 3 {
        0 => c,
        1 => -s,
        2 => -c,
        _ => s,
    }
}

/// tan(x) dengan reduksi argumen berpresisi tinggi (lihat catatan modul).
pub(crate) fn arah_kiblat_tan(x: f64) -> f64 {
    let Some((n, y0, y1)) = arah_kiblat_rem_pio2(x) else {
        return x.tan();
    };
    let mut t = y0.tan();
    t += y1 * (1.0 + t * t);
    if n & 1 == 1 {
        return -1.0 / t;
    }
    t
}

/// atan(x). Untuk |x| > tan(3π/8) math.Atan Go menghitung Pi/2 - atan(1/x) + Morebits dengan urutan pembulatan
/// yang berbeda dari fdlibm (mis. atan(6.5e15) = 1.5707963267948963, Java/V8 = 1.5707963267948966); di sini dipakai
/// bentuk fdlibm pio2_hi - (atan(1/x) - pio2_lo).
pub(crate) fn arah_kiblat_atan(x: f64) -> f64 {
    const TAN3PIO8: f64 = 2.41421356237309504880;
    const PIO2_HI: f64 = 1.57079632679489655800e+00;
    const PIO2_LO: f64 = 6.12323399573676603587e-17;
    if x.is_nan() {
        return x;
    }
    let ax = x.abs();
    if ax <= TAN3PIO8 {
        return x.atan();
    }
    let r = if ax == f64::INFINITY { PIO2_HI + PIO2_LO } else { PIO2_HI - ((1.0 / ax).atan() - PIO2_LO) };
    if x < 0.0 { -r } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frexp_exp_seperti_go() {
        assert_eq!(frexp_exp(1.0), 1);
        assert_eq!(frexp_exp(0.5), 0);
        assert_eq!(frexp_exp(3.0), 2);
        assert_eq!(frexp_exp(0.0), 0);
        assert_eq!(frexp_exp(f64::from_bits(1)), -1073);
    }

    #[test]
    fn cos_pi_per_2_seperti_fdlibm() {
        assert_eq!(arah_kiblat_cos(std::f64::consts::FRAC_PI_2), 6.123233995736766e-17);
    }
}
