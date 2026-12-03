//! Paritas JulianDay, DynamicalTime, MathFunction dengan Dart (fixture base).
mod common;

use common::{Args, Hasil, ok, run_parity, unknown};
use persis_times::{DynamicalTime, JulianDay, MathFunction};

#[test]
fn base_parity() {
    let (jd, dt, mf) = (JulianDay, DynamicalTime, MathFunction);
    run_parity("base", |fn_: &str, a: &Args| -> Hasil {
        match fn_ {
            "kmjd" => ok(&jd.kmjd(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "jdkm" => ok(&jd.jdkm(a.d(0), a.d(1), a.s(2))),
            "deltaT" => ok(&dt.delta_t(a.d(0))),
            "deltaT2" => ok(&dt.delta_t2(a.d(0))),
            "jdkh" => ok(&jd.jdkh(a.d(0), a.d(1), a.d(2), a.d(3), a.s(4))),
            "khcjdn" => ok(&jd.khcjdn(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "cjdnkh" => ok(&jd.cjdnkh(a.d(0), 2.0, 2.0, a.s(1))),
            "dhhms" => ok(&mf.dhhms(a.d(0), a.s(1), a.i(2), a.s(3))),
            "dhhm" => ok(&mf.dhhm(a.d(0), a.s(1), a.i(2), a.s(3))),
            "dddms" => ok(&mf.dddms(a.d(0), a.s(1), a.in_(2), a.s(3))),
            "dddms2" => ok(&mf.dddms2(a.d(0), a.s(1), a.i(2), a.s(3))),
            "roundTo" => ok(&mf.round_to(a.d(0), a.d(1))),
            "mod" => ok(&mf.modulo(a.d(0), a.d(1))),
            "trunc" => ok(&mf.trunc(a.d(0), a.d(1))),
            "roundUp" => ok(&mf.round_up(a.d(0), a.d(1))),
            "interp5" => ok(&mf.interp5(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4), a.i(5))),
            "interp5Angle" => ok(&mf.interp5_angle(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4), a.i(5))),
            _ => unknown(fn_),
        }
    });
}
