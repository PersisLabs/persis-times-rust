//! Paritas LunarEclipseService dengan Dart (fixture lunar). Serialisasi eksplisit, cermin dari `lunar_parity_test.go`
//! (test/lunar.test.ts dan generator/bin/gen_lunar.dart di repo persis-times-fixtures).
mod common;

use common::{Args, Hasil, norm, run_parity, to_float, unknown};
use persis_times::{
    EclipseEphemerisBody, LunarBesselianResult, LunarEclipseGlobalResult, LunarEclipseGlobalSummary,
    LunarEclipseLocalResult, LunarEclipseLocalSummary, LunarEclipseService, TimeScale,
};
use serde_json::{Map, Value};

fn ser_body(b: Option<&EclipseEphemerisBody>) -> Value {
    let Some(b) = b else { return Value::Null };
    let mut m = Map::new();
    m.insert("ra".into(), norm(&b.ra));
    m.insert("dec".into(), norm(&b.dec));
    m.insert("sd".into(), norm(&b.sd));
    m.insert("hp".into(), norm(&b.hp));
    Value::Object(m)
}

fn ser_bessel(b: Option<&LunarBesselianResult>) -> Value {
    let Some(b) = b else { return Value::Null };
    let mut m = Map::new();
    m.insert("jde".into(), norm(&b.jde));
    m.insert("deltaT".into(), norm(&b.delta_t));
    m.insert("t0".into(), norm(&b.t0));
    m.insert("x".into(), norm(&b.x));
    m.insert("y".into(), norm(&b.y));
    m.insert("d".into(), norm(&b.d));
    m.insert("f1".into(), norm(&b.f1));
    m.insert("f2".into(), norm(&b.f2));
    m.insert("sm".into(), norm(&b.sm));
    m.insert("mu".into(), norm(&b.mu));
    m.insert("hp".into(), norm(&b.hp));
    m.insert("dm".into(), norm(&b.dm));
    m.insert("isValid".into(), Value::Bool(b.is_valid()));
    Value::Object(m)
}

/// Kunci angka NUM_GLOBAL (urutan sama dengan TS).
#[allow(clippy::too_many_arguments)]
fn put_global_nums(
    m: &mut Map<String, Value>,
    p1: Option<f64>,
    u1: Option<f64>,
    u2: Option<f64>,
    mx: Option<f64>,
    u3: Option<f64>,
    u4: Option<f64>,
    p4: Option<f64>,
    dur_p: Option<f64>,
    dur_u: Option<f64>,
    dur_t: Option<f64>,
    mag_p: Option<f64>,
    mag_u: Option<f64>,
    rad_p: Option<f64>,
    rad_u: Option<f64>,
) {
    m.insert("p1".into(), norm(&p1));
    m.insert("u1".into(), norm(&u1));
    m.insert("u2".into(), norm(&u2));
    m.insert("mx".into(), norm(&mx));
    m.insert("u3".into(), norm(&u3));
    m.insert("u4".into(), norm(&u4));
    m.insert("p4".into(), norm(&p4));
    m.insert("durasiPenumbral".into(), norm(&dur_p));
    m.insert("durasiUmbral".into(), norm(&dur_u));
    m.insert("durasiTotal".into(), norm(&dur_t));
    m.insert("magnitudePenumbral".into(), norm(&mag_p));
    m.insert("magnitudeUmbral".into(), norm(&mag_u));
    m.insert("radiusPenumbral".into(), norm(&rad_p));
    m.insert("radiusUmbral".into(), norm(&rad_u));
}

/// Sisa kunci NUM_LOCAL setelah NUM_GLOBAL.
fn put_local_nums(m: &mut Map<String, Value>, azm: [Option<f64>; 7], alt: [Option<f64>; 7], delta_t: Option<f64>) {
    const SUFFIX: [&str; 7] = ["P1", "U1", "U2", "Mx", "U3", "U4", "P4"];
    for (s, v) in SUFFIX.iter().zip(azm) {
        m.insert(format!("azm{s}"), norm(&v));
    }
    for (s, v) in SUFFIX.iter().zip(alt) {
        m.insert(format!("alt{s}"), norm(&v));
    }
    m.insert("deltaT".into(), norm(&delta_t));
}

fn ser_global(r: Option<&LunarEclipseGlobalResult>) -> Value {
    let Some(r) = r else { return Value::Null };
    let mut m = Map::new();
    m.insert("isValid".into(), Value::Bool(r.is_valid));
    put_global_nums(
        &mut m,
        r.p1,
        r.u1,
        r.u2,
        r.mx,
        r.u3,
        r.u4,
        r.p4,
        r.durasi_penumbral,
        r.durasi_umbral,
        r.durasi_total,
        r.magnitude_penumbral,
        r.magnitude_umbral,
        r.radius_penumbral,
        r.radius_umbral,
    );
    m.insert("besselian".into(), ser_bessel(r.besselian.as_ref()));
    m.insert("sun".into(), ser_body(r.sun.as_ref()));
    m.insert("moon".into(), ser_body(r.moon.as_ref()));
    m.insert("jenis".into(), Value::String(r.jenis.clone()));
    Value::Object(m)
}

fn ser_local(r: Option<&LunarEclipseLocalResult>) -> Value {
    let Some(r) = r else { return Value::Null };
    let mut m = Map::new();
    m.insert("isValid".into(), Value::Bool(r.is_valid));
    m.insert("ada".into(), Value::Bool(r.ada));
    put_global_nums(
        &mut m,
        r.p1,
        r.u1,
        r.u2,
        r.mx,
        r.u3,
        r.u4,
        r.p4,
        r.durasi_penumbral,
        r.durasi_umbral,
        r.durasi_total,
        r.magnitude_penumbral,
        r.magnitude_umbral,
        r.radius_penumbral,
        r.radius_umbral,
    );
    put_local_nums(
        &mut m,
        [r.azm_p1, r.azm_u1, r.azm_u2, r.azm_mx, r.azm_u3, r.azm_u4, r.azm_p4],
        [r.alt_p1, r.alt_u1, r.alt_u2, r.alt_mx, r.alt_u3, r.alt_u4, r.alt_p4],
        r.delta_t,
    );
    let mut b = Map::new();
    b.insert("jde".into(), norm(&r.besselian.as_ref().map(|b| b.jde)));
    m.insert("besselian".into(), Value::Object(b));
    m.insert("sun".into(), ser_body(r.sun.as_ref()));
    m.insert("moon".into(), ser_body(r.moon.as_ref()));
    m.insert("jenis".into(), Value::String(r.jenis.clone()));
    Value::Object(m)
}

fn ser_global_summary(r: &LunarEclipseGlobalSummary) -> Value {
    let mut m = Map::new();
    m.insert("tahunHijri".into(), norm(&r.tahun_hijri));
    m.insert("bulanHijri".into(), norm(&r.bulan_hijri));
    m.insert("p1".into(), norm(&r.p1));
    m.insert("u1".into(), norm(&r.u1));
    m.insert("u2".into(), norm(&r.u2));
    m.insert("mx".into(), norm(&r.mx));
    m.insert("u3".into(), norm(&r.u3));
    m.insert("u4".into(), norm(&r.u4));
    m.insert("p4".into(), norm(&r.p4));
    m.insert("durasiPenumbral".into(), norm(&r.durasi_penumbral));
    m.insert("durasiUmbral".into(), norm(&r.durasi_umbral));
    m.insert("durasiTotal".into(), norm(&r.durasi_total));
    m.insert("besselian".into(), ser_bessel(r.besselian.as_ref()));
    m.insert("sun".into(), ser_body(r.sun.as_ref()));
    m.insert("moon".into(), ser_body(r.moon.as_ref()));
    m.insert("jenis".into(), Value::String(r.jenis.clone()));
    Value::Object(m)
}

fn ser_local_summary(r: &LunarEclipseLocalSummary) -> Value {
    let mut m = Map::new();
    m.insert("tahunHijri".into(), norm(&r.tahun_hijri));
    m.insert("bulanHijri".into(), norm(&r.bulan_hijri));
    put_global_nums(
        &mut m,
        r.p1,
        r.u1,
        r.u2,
        r.mx,
        r.u3,
        r.u4,
        r.p4,
        r.durasi_penumbral,
        r.durasi_umbral,
        r.durasi_total,
        r.magnitude_penumbral,
        r.magnitude_umbral,
        r.radius_penumbral,
        r.radius_umbral,
    );
    put_local_nums(
        &mut m,
        [r.azm_p1, r.azm_u1, r.azm_u2, r.azm_mx, r.azm_u3, r.azm_u4, r.azm_p4],
        [r.alt_p1, r.alt_u1, r.alt_u2, r.alt_mx, r.alt_u3, r.alt_u4, r.alt_p4],
        r.delta_t,
    );
    m.insert("besselianJde".into(), norm(&r.besselian.as_ref().map(|b| b.jde)));
    m.insert("sunData".into(), ser_body(r.sun_data.as_ref()));
    m.insert("moonData".into(), ser_body(r.moon_data.as_ref()));
    m.insert("jenis".into(), Value::String(r.jenis.clone()));
    Value::Object(m)
}

fn i(o: &Map<String, Value>, k: &str) -> i32 {
    to_float(&o[k]) as i32
}

fn d(o: &Map<String, Value>, k: &str) -> f64 {
    to_float(&o[k])
}

fn time_scale(v: &Value) -> TimeScale {
    for ts in [TimeScale::JdTd, TimeScale::JdUt] {
        if v.as_str() == Some(ts.value()) {
            return ts;
        }
    }
    panic!("timeScale tidak dikenal: {v}");
}

#[test]
fn lunar_parity() {
    let mut svc = LunarEclipseService::default();
    run_parity("lunar", |fn_: &str, a: &Args| -> Hasil {
        match fn_ {
            "lBesselian" => Ok(ser_bessel(svc.l_besselian(a.i(0), a.i(1)).as_ref())),
            "lunarEclipseGlobal" => {
                let o = a.map(0);
                Ok(ser_global(svc.lunar_eclipse_global(i(o, "blnH"), i(o, "thnH")).as_ref()))
            }
            "lunarEclipseLocal" => {
                let o = a.map(0);
                let r = svc.lunar_eclipse_local(
                    i(o, "blnH"),
                    i(o, "thnH"),
                    d(o, "gLon"),
                    d(o, "gLat"),
                    d(o, "elev"),
                    d(o, "pres"),
                    d(o, "temp"),
                    d(o, "tmZn"),
                );
                Ok(ser_local(r.as_ref()))
            }
            "lunarEclipseGlobalRangeHijri" => {
                let o = a.map(0);
                let out = svc.lunar_eclipse_global_range_hijri(i(o, "tahunAwalH"), i(o, "tahunAkhirH"));
                Ok(Value::Array(out.iter().map(ser_global_summary).collect()))
            }
            "lunarEclipseLocalRangeHijri" => {
                let o = a.map(0);
                let out = svc.lunar_eclipse_local_range_hijri(
                    i(o, "tahunAwalH"),
                    i(o, "tahunAkhirH"),
                    d(o, "gLon"),
                    d(o, "gLat"),
                    d(o, "elev"),
                    d(o, "pres"),
                    d(o, "temp"),
                    d(o, "tmZn"),
                    time_scale(&o["timeScale"]),
                );
                Ok(Value::Array(out.iter().map(ser_local_summary).collect()))
            }
            _ => unknown(fn_),
        }
    });
}
