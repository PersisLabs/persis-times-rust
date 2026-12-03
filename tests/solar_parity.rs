//! Paritas SolarEclipseService (gerhana Matahari) dengan Dart (fixture solar). Terjemahan test/solar.test.ts /
//! `solar_parity_test.go`, termasuk serialisasi eksplisitnya.
mod common;

use common::{Args, Hasil, Opts, mark_degenerate, norm, run_parity_with, unknown};
use persis_times::{SolarBesselianResult, SolarEclipseService, TimeScale};
use serde::Serialize;
use serde_json::{Map, Value, json};

// Daftar field model, sama dengan serialisasi eksplisit di generator/bin/gen_solar.dart (repo persis-times-fixtures).
#[rustfmt::skip]
const GLOBAL_KEYS: &[&str] = &[
    "ada", "keterangan", "besselian", "p1TD", "u1TD", "c1TD", "u2TD", "p2TD", "mxTD", "p3TD", "u3TD", "c2TD", "u4TD",
    "p4TD", "p1UT", "u1UT", "c1UT", "u2UT", "p2UT", "mxUT", "p3UT", "u3UT", "c2UT", "u4UT", "p4UT", "lonP1", "lonU1",
    "lonC1", "lonU2", "lonP2", "lonMx", "lonP3", "lonU3", "lonC2", "lonU4", "lonP4", "latP1", "latU1", "latC1", "latU2",
    "latP2", "latMx", "latP3", "latU3", "latC2", "latU4", "latP4", "azmP1", "azmU1", "azmC1", "azmU2", "azmP2", "azmMx",
    "azmP3", "azmU3", "azmC2", "azmU4", "azmP4", "altP1", "altU1", "altC1", "altU2", "altP2", "altMx", "altP3", "altU3",
    "altC2", "altU4", "altP4", "magnitude", "jenis", "durasiTotalitas", "lebar", "sunEphemeris", "moonEphemeris",
];
#[rustfmt::skip]
const GLOBAL_SUM_KEYS: &[&str] = &[
    "tahunHijri", "bulanHijri", "p1TD", "u1TD", "c1TD", "u2TD", "p2TD", "mxTD", "p3TD", "u3TD", "c2TD", "u4TD", "p4TD",
    "p1UT", "u1UT", "c1UT", "u2UT", "p2UT", "mxUT", "p3UT", "u3UT", "c2UT", "u4UT", "p4UT", "lonP1", "lonU1", "lonC1",
    "lonU2", "lonP2", "lonMx", "lonP3", "lonU3", "lonC2", "lonU4", "lonP4", "latP1", "latU1", "latC1", "latU2", "latP2",
    "latMx", "latP3", "latU3", "latC2", "latU4", "latP4", "azmP1", "azmU1", "azmC1", "azmU2", "azmP2", "azmMx", "azmP3",
    "azmU3", "azmC2", "azmU4", "azmP4", "altP1", "altU1", "altC1", "altU2", "altP2", "altMx", "altP3", "altU3", "altC2",
    "altU4", "altP4", "magnitude", "durasiTotalitas", "lebar", "jenis", "besselian", "sunEphemeris", "moonEphemeris",
];
#[rustfmt::skip]
const LOCAL_KEYS: &[&str] = &[
    "ada", "keterangan", "besselian", "u1TD", "u2TD", "mxTD", "u3TD", "u4TD", "u1UT", "u2UT", "mxUT", "u3UT", "u4UT",
    "altU1", "altU2", "altMx", "altU3", "altU4", "azmU1", "azmU2", "azmMx", "azmU3", "azmU4", "sunEphemeris",
    "moonEphemeris", "magnitude", "obscuration", "jenis", "durasiGerhana", "durasiTotalitas",
];
#[rustfmt::skip]
const LOCAL_SUM_KEYS: &[&str] = &[
    "tahunHijri", "bulanHijri", "u1TD", "u2TD", "mxTD", "u3TD", "u4TD", "u1UT", "u2UT", "mxUT", "u3UT", "u4UT", "altU1",
    "altU2", "altMx", "altU3", "altU4", "azmU1", "azmU2", "azmMx", "azmU3", "azmU4", "magnitude", "obscuration",
    "durasiTotalitas", "durasiGerhana", "sunEphemeris", "moonEphemeris", "besselian", "jenis",
];
const EPH_KEYS: &[&str] = &["ra", "dec", "sd", "hp"];

/// Serialisasi Besselian sama dengan gen_solar.dart (termasuk getter isValid).
fn bessel_json(b: Option<&SolarBesselianResult>) -> Value {
    let Some(b) = b else {
        return Value::Null;
    };
    json!({
        "jde": norm(&b.jde),
        "deltaT": norm(&b.delta_t),
        "t0": norm(&b.t0),
        "x": norm(&b.x),
        "y": norm(&b.y),
        "d": norm(&b.d),
        "mu": norm(&b.mu),
        "l1": norm(&b.l1),
        "l2": norm(&b.l2),
        "tanf1": norm(&b.tanf1),
        "tanf2": norm(&b.tanf2),
        "isValid": b.is_valid(),
    })
}

fn pick(m: &Map<String, Value>, keys: &[&str]) -> Value {
    let mut o = Map::new();
    for k in keys {
        let v = m.get(*k).unwrap_or_else(|| panic!("kunci {k:?} tidak ada"));
        o.insert((*k).into(), v.clone());
    }
    Value::Object(o)
}

/// Model hasil → objek berisi kunci `keys` saja, sama dengan toJson di solar.test.ts. Field dibaca lewat nama serde
/// (= kunci Dart); kunci yang tidak ada di struct dianggap bug port.
fn to_json<T: Serialize>(r: Option<&T>, besselian: Option<&SolarBesselianResult>, keys: &[&str]) -> Value {
    let Some(r) = r else {
        return Value::Null;
    };
    let Value::Object(m) = norm(r) else {
        panic!("bukan objek");
    };
    let mut o = Map::new();
    for k in keys {
        let v = m.get(*k).unwrap_or_else(|| panic!("kunci {k:?} tidak ada"));
        let v = match *k {
            "besselian" => bessel_json(besselian),
            "sunEphemeris" | "moonEphemeris" => match v {
                Value::Object(e) => pick(e, EPH_KEYS),
                _ => Value::Null,
            },
            _ => v.clone(),
        };
        o.insert((*k).into(), v);
    }
    Value::Object(o)
}

fn ts(n: &str) -> TimeScale {
    [TimeScale::JdTd, TimeScale::JdUt]
        .into_iter()
        .find(|t| t.value() == n)
        .unwrap_or_else(|| panic!("TimeScale tidak dikenal: {n}"))
}

#[test]
fn solar_parity() {
    let mut s = SolarEclipseService::default();
    run_parity_with(
        "solar",
        |fn_: &str, a: &Args| -> Hasil {
            match fn_ {
                "sBesselian" => Ok(bessel_json(s.s_besselian(a.i(0), a.i(1)).as_ref())),
                "solarEclipseGlobal" => {
                    let r = s.solar_eclipse_global(a.i(0), a.i(1));
                    Ok(to_json(r.as_ref(), r.as_ref().and_then(|r| r.besselian.as_ref()), GLOBAL_KEYS))
                }
                "solarEclipseLocal" => {
                    let r = s.solar_eclipse_local(a.i(0), a.i(1), a.d(2), a.d(3), a.d(4), a.d(5), a.d(6), a.d(7));
                    Ok(to_json(r.as_ref(), r.as_ref().and_then(|r| r.besselian.as_ref()), LOCAL_KEYS))
                }
                "solarEclipseGlobalRangeHijri" => {
                    let rs = s.solar_eclipse_global_range_hijri(a.i(0), a.i(1), ts(a.s(2)));
                    Ok(Value::Array(
                        rs.iter().map(|r| to_json(Some(r), r.besselian.as_ref(), GLOBAL_SUM_KEYS)).collect(),
                    ))
                }
                "solarEclipseLocalRangeHijri" => {
                    let rs = s.solar_eclipse_local_range_hijri(
                        a.i(0),
                        a.i(1),
                        a.d(2),
                        a.d(3),
                        a.d(4),
                        a.d(5),
                        a.d(6),
                        a.d(7),
                        ts(a.s(8)),
                    );
                    Ok(Value::Array(
                        rs.iter().map(|r| to_json(Some(r), r.besselian.as_ref(), LOCAL_SUM_KEYS)).collect(),
                    ))
                }
                _ => unknown(fn_),
            }
        },
        Opts {
            tol: common::REL_TOL,
            // Gerhana non-sentral (mis. cincin non-sentral 29 April 2014): sumbu bayangan tidak mengenai Bumi,
            // sehingga `lebar` jalur tidak terdefinisi dan Dart menghasilkan angka ~1e17–1e18 dari pembagian
            // mendekati nol. Nilainya berbeda antara libm macOS dan Linux, jadi dibandingkan sebagai penanda saja.
            canonical: Some(Box::new(mark_degenerate("lebar", |v| v.abs() > 1e5))),
        },
    );
}
