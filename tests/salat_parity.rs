//! Paritas PrayerMethod, WaktuSalat, SalatService, CalendarService, SunService, MoonService dengan Dart (fixture
//! salat). Terjemahan `salat_parity_test.go` (= SalatParityTest.java = test/salat.test.ts), termasuk serialisasi
//! eksplisitnya (sama dengan generator/bin/gen_salat.dart di repo persis-times-fixtures).
mod common;

use common::{Args, Hasil, norm, ok, run_parity, to_float, unknown};
use persis_times::{
    CalendarService, MoonService, PrayerMethod, SalatDailyResult, SalatService, SalatValue, SunService, WaktuSalat,
};
use serde_json::{Map, Value, json};

fn pm_json(p: Option<&PrayerMethod>) -> Value {
    let Some(p) = p else {
        return json!({"null": true});
    };
    json!({
        "name": p.name,
        "hmSubuh": norm(&p.hm_subuh),
        "hmIsya": norm(&p.hm_isya),
        "isCustom": p.is_custom,
        "isyaMenitSetelahMagrib": p.isya_menit_setelah_magrib,
        "isyaMenitSetelahMagribRamadan": p.isya_menit_setelah_magrib_ramadan,
        "isyaBerbasisInterval": p.isya_berbasis_interval(),
    })
}

fn sv_json(v: SalatValue) -> Value {
    json!({
        "time": norm(&v.time),
        "status": v.status.value(),
        "label": v.status.label(),
        "isNormal": v.is_normal(),
    })
}

fn daily_json(r: SalatDailyResult) -> Value {
    json!({
        "subuh": sv_json(r.subuh),
        "syuruk": sv_json(r.syuruk),
        "duha": sv_json(r.duha),
        "zuhur": sv_json(r.zuhur),
        "asar": sv_json(r.asar),
        "magrib": sv_json(r.magrib),
        "isya": sv_json(r.isya),
        "nisfuLail": sv_json(r.nisfu_lail),
    })
}

/// Argumen metode di fixture: nama predefined atau `{custom: [nama, hmSubuh, hmIsya]}`.
fn pm(spec: &Value) -> PrayerMethod {
    if let Some(s) = spec.as_str() {
        return PrayerMethod::from_name(s).unwrap_or_else(|| panic!("metode tidak dikenal: {s}"));
    }
    let c = spec["custom"].as_array().expect("custom");
    PrayerMethod::custom(c[0].as_str().expect("nama").to_string(), to_float(&c[1]), to_float(&c[2]))
}

fn oi(o: &Map<String, Value>, k: &str) -> i32 {
    to_float(&o[k]) as i32
}
fn od(o: &Map<String, Value>, k: &str) -> f64 {
    to_float(&o[k])
}
fn oin(o: &Map<String, Value>, k: &str) -> Option<i32> {
    o.get(k).filter(|v| !v.is_null()).map(|_| oi(o, k))
}
fn odn(o: &Map<String, Value>, k: &str) -> Option<f64> {
    o.get(k).filter(|v| !v.is_null()).map(|_| od(o, k))
}

#[test]
fn salat_parity() {
    let mut ws = WaktuSalat::default();
    let svc = SalatService;
    let mut cal = CalendarService::default();
    let mut sun = SunService::default();
    let mut moon = MoonService::default();

    run_parity("salat", |fn_: &str, a: &Args| -> Hasil {
        match fn_ {
            "pm.predefined" => Ok(Value::Array(PrayerMethod::PREDEFINED.iter().map(|p| pm_json(Some(p))).collect())),
            "pm.fromName" => Ok(pm_json(PrayerMethod::from_name(a.s(0)).as_ref())),
            "pm.custom" => Ok(pm_json(Some(&PrayerMethod::custom(a.s(0).to_string(), a.d(1), a.d(2))))),
            "ws.nisfuLail" => {
                Ok(sv_json(ws.nisfu_lail(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5), a.d(6), &pm(a.raw(7)))))
            }
            "ws.ihtiyathShalat" => ok(&ws.ihtiyath_shalat(a.d(0), a.i(1))),
            "svc.waktuSalatHarian" => {
                let o = a.map(0);
                let r = o.get("isRamadan").and_then(Value::as_bool);
                Ok(daily_json(svc.waktu_salat_harian(
                    oi(o, "tglM"),
                    oi(o, "blnM"),
                    oi(o, "thnM"),
                    od(o, "gLon"),
                    od(o, "gLat"),
                    od(o, "elev"),
                    od(o, "tmZn"),
                    &pm(&o["prayerMethod"]),
                    oin(o, "ihtySubuh"),
                    oin(o, "ihtySyuruk"),
                    oin(o, "ihtyDuha"),
                    oin(o, "ihtyZuhur"),
                    oin(o, "ihtyAsar"),
                    oin(o, "ihtyMagrib"),
                    oin(o, "ihtyIsya"),
                    oin(o, "ihtyNisfu"),
                    r,
                )))
            }
            "svc.getSalatRange" => {
                let o = a.map(0);
                ok(&svc.get_salat_range(
                    oi(o, "tglAwal"),
                    oi(o, "blnAwal"),
                    oi(o, "thnAwal"),
                    oi(o, "tglAkhir"),
                    oi(o, "blnAkhir"),
                    oi(o, "thnAkhir"),
                    od(o, "gLon"),
                    od(o, "gLat"),
                    od(o, "elev"),
                    od(o, "tmZn"),
                    &pm(&o["prayerMethod"]),
                    oin(o, "ihtySubuh"),
                    oin(o, "ihtySyuruk"),
                    oin(o, "ihtyDuha"),
                    oin(o, "ihtyZuhur"),
                    oin(o, "ihtyAsar"),
                    oin(o, "ihtyMagrib"),
                    oin(o, "ihtyIsya"),
                    oin(o, "ihtyNisfu"),
                ))
            }
            "cal.namaBulanHijriah" => ok(&cal.nama_bulan_hijriah()),
            "sun.calculate" => {
                let o = a.map(0);
                ok(&sun.calculate(
                    oi(o, "tglM"),
                    oi(o, "blnM"),
                    oi(o, "thnM"),
                    oi(o, "jam"),
                    oi(o, "menit"),
                    oi(o, "detik"),
                    od(o, "gLon"),
                    od(o, "gLat"),
                    od(o, "elev"),
                    od(o, "tmZn"),
                    od(o, "temp"),
                    od(o, "pres"),
                    odn(o, "deltaTOverride"),
                ))
            }
            "moon.calculate" => {
                let o = a.map(0);
                ok(&moon.calculate(
                    oi(o, "tglM"),
                    oi(o, "blnM"),
                    oi(o, "thnM"),
                    oi(o, "jam"),
                    oi(o, "menit"),
                    oi(o, "detik"),
                    od(o, "gLon"),
                    od(o, "gLat"),
                    od(o, "elev"),
                    od(o, "tmZn"),
                    od(o, "temp"),
                    od(o, "pres"),
                    odn(o, "deltaTOverride"),
                ))
            }

            // ── WaktuSalat (dispatch generik TS → svJson) ──
            "ws.zuhur" => Ok(sv_json(ws.zuhur(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4)))),
            "ws.asar" => Ok(sv_json(ws.asar(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5)))),
            "ws.magrib" => Ok(sv_json(ws.magrib(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5), a.d(6)))),
            "ws.isya" => Ok(sv_json(ws.isya(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5), a.dn(6)))),
            "ws.subuh" => Ok(sv_json(ws.subuh(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5), a.dn(6)))),
            "ws.syuruk" => Ok(sv_json(ws.syuruk(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5), a.d(6)))),
            "ws.duha" => Ok(sv_json(ws.duha(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5), a.d(6)))),

            // ── CalendarService (dispatch generik TS) ──
            "cal.abqMabims" => ok(&cal.abq_mabims(a.i(0), a.i(1))),
            "cal.abqWujudulHilal" => ok(&cal.abq_wujudul_hilal(a.i(0), a.i(1))),
            "cal.abqUmmulQura" => ok(&cal.abq_ummul_qura(a.i(0), a.i(1))),
            "cal.abqTurki" => ok(&cal.abq_turki(a.i(0), a.i(1))),
            "cal.serviceKalenderHijriahMABIMS" => ok(&cal.service_kalender_hijriah_mabims(a.i(0), a.i(1), a.i(2))),
            "cal.serviceKalenderHijriahWH" => ok(&cal.service_kalender_hijriah_wh(a.i(0), a.i(1), a.i(2))),
            "cal.serviceKalenderHijriahUQ" => ok(&cal.service_kalender_hijriah_uq(a.i(0), a.i(1), a.i(2))),
            "cal.serviceKalenderHijriahTURKI" => ok(&cal.service_kalender_hijriah_turki(a.i(0), a.i(1), a.i(2))),
            _ => unknown(fn_),
        }
    });
}
