/// Fungsi matematika yang tidak menghasilkan NaN/±Inf (port `SafeMath` Dart). Semua fungsi asosiatif:
/// `SafeMath::sqrt(x)`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SafeMath;

impl SafeMath {
    /// 0 untuk nilai negatif atau tidak berhingga.
    pub fn sqrt(value: f64) -> f64 {
        if value < 0.0 || !value.is_finite() { 0.0 } else { value.sqrt() }
    }

    /// asin dengan argumen dijepit ke [-1, 1]; 0 bila tidak berhingga.
    pub fn asin(value: f64) -> f64 {
        if !value.is_finite() {
            return 0.0;
        }
        value.clamp(-1.0, 1.0).asin()
    }

    /// acos dengan argumen dijepit ke [-1, 1]; 0 bila tidak berhingga.
    pub fn acos(value: f64) -> f64 {
        if !value.is_finite() {
            return 0.0;
        }
        value.clamp(-1.0, 1.0).acos()
    }

    /// a / b, atau `fallback` bila input/hasil tidak berhingga atau b = 0 (Dart: fallback default 0.0).
    pub fn safe_div(a: f64, b: f64, fallback: f64) -> f64 {
        if !a.is_finite() || !b.is_finite() || b == 0.0 {
            return fallback;
        }
        let r = a / b;
        if r.is_finite() { r } else { fallback }
    }

    /// `min` bila tidak berhingga.
    pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
        if !value.is_finite() {
            return min;
        }
        if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        }
    }

    /// Bukan `None` dan berhingga.
    pub fn is_valid(value: Option<f64>) -> bool {
        crate::dart::is_finite_num(value)
    }
}
