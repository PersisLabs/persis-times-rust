//! Paritas extras (rumus level aplikasi PERSIS TIMES) dengan Dart (fixture extras). Terjemahan dispatch
//! `extras_parity_test.go` (dari test/extras.test.ts), termasuk serialisasi eksplisitnya.
mod common;

use std::collections::HashMap;

use common::{Args, Hasil, norm, ok, run_parity, to_float, unknown};
use persis_times::{
    Error, FaseBulan, GerhanaBulanPeta, HariRaya, Kastner, KastnerCalculator, KastnerInput, KastnerMode,
    KastnerObserver, KastnerOptics, KurvaCity, KurvaVisib, KurvaVisibParams, MoonLike, RamadanHelper, SunLike,
    TanggalSipil, Vincenty, VisibilityAstro, VisibilityComputeParams, VisibilityEngine,
};
use serde_json::{Map, Value, json};

/// Fixture null / angka / "NaN" / "Infinity" → Option<f64>.
fn num(v: Option<&Value>) -> Option<f64> {
    v.filter(|v| !v.is_null()).map(to_float)
}
fn d(o: &Map<String, Value>, k: &str, def: f64) -> f64 {
    num(o.get(k)).unwrap_or(def)
}
fn dn(o: &Map<String, Value>, k: &str) -> Option<f64> {
    num(o.get(k))
}
fn i(o: &Map<String, Value>, k: &str) -> i32 {
    to_float(&o[k]) as i32
}
fn sp(o: &Map<String, Value>, k: &str) -> Option<String> {
    o.get(k).and_then(Value::as_str).map(str::to_string)
}
fn s<'a>(o: &'a Map<String, Value>, k: &str) -> &'a str {
    o[k].as_str().unwrap_or_else(|| panic!("{k} bukan string"))
}
fn obj<'a>(o: &'a Map<String, Value>, k: &str) -> &'a Map<String, Value> {
    o[k].as_object().unwrap_or_else(|| panic!("{k} bukan objek"))
}

/// `new KastnerOptics(o)` TS: field yang tidak ada memakai default.
fn optics(o: &Map<String, Value>) -> KastnerOptics {
    let def = KastnerOptics::default();
    KastnerOptics {
        n: d(o, "n", def.n),
        t: d(o, "t", def.t),
        ds_d: d(o, "dsD", def.ds_d),
        usia: d(o, "usia", def.usia),
        d: d(o, "d", def.d),
        m: d(o, "m", def.m),
        theta_s: d(o, "thetaS", def.theta_s),
    }
}

/// Objek Matahari/Bulan untuk argumen akurasi fixture ("meeus" → Meeus, lainnya → VSOP87/ELPMPP02).
fn pilih<'a>(
    meeus: &'a mut VisibilityAstro,
    vsop: &'a mut VisibilityAstro,
    nama: &str,
) -> (&'a mut dyn SunLike, &'a mut dyn MoonLike) {
    let x = if nama == "meeus" { meeus } else { vsop };
    (&mut *x.sn, &mut *x.mo)
}

#[test]
fn extras_parity() {
    let mut meeus = VisibilityEngine::astro_untuk_akurasi("Akurasi Sedang");
    let mut vsop = VisibilityEngine::astro_untuk_akurasi("Akurasi Tinggi");
    let mut ramadan: HashMap<String, RamadanHelper> = HashMap::new();

    run_parity("extras", |fn_: &str, a: &Args| -> Hasil {
        match fn_ {
            // ── visibility engine ──
            "ve.qOdeh" => ok(&VisibilityEngine::q_odeh(a.d(0), a.d(1))),
            "ve.qYallop" => ok(&VisibilityEngine::q_yallop(a.d(0), a.d(1))),
            "ve.bruin" => ok(&VisibilityEngine::bruin(a.d(0), a.d(1))),
            "ve.maunder" => ok(&VisibilityEngine::maunder(a.d(0), a.d(1))),
            "ve.saao" => ok(&VisibilityEngine::saao(a.d(0), a.d(1))),
            "ve.bisectLinear" => {
                let (k, c, thr, lim) = (a.d(0), a.d(1), a.d(2), a.d(3));
                ok(&VisibilityEngine::bisect(|lon| if lon > lim { f64::NEG_INFINITY } else { lon * k + c }, thr, 12))
            }
            "ve.calcSunset" => {
                let (sn, _) = pilih(&mut meeus, &mut vsop, a.s(5));
                ok(&VisibilityEngine::calc_sunset(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), sn))
            }
            "ve.sunsetValues" => {
                let (sn, mo) = pilih(&mut meeus, &mut vsop, a.s(6));
                ok(&VisibilityEngine::sunset_values(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5), sn, mo))
            }
            "ve.ghurub00UTCode" => {
                let (sn, _) = pilih(&mut meeus, &mut vsop, a.s(5));
                ok(&VisibilityEngine::ghurub00_ut_code(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), sn))
            }
            "ve.bisectMoonAlt0" => {
                let (sn, mo) = pilih(&mut meeus, &mut vsop, a.s(4));
                ok(&VisibilityEngine::bisect_moon_alt0(a.i(0), a.i(1), a.i(2), a.d(3), sn, mo))
            }
            "ve.bisectIjtimakTopo" => {
                let (sn, mo) = pilih(&mut meeus, &mut vsop, a.s(6));
                ok(&VisibilityEngine::bisect_ijtimak_topo(a.i(0), a.i(1), a.i(2), a.d(3), a.i(4), a.i(5), sn, mo))
            }
            "ve.bisectAltLine" => {
                let (sn, mo) = pilih(&mut meeus, &mut vsop, a.s(5));
                ok(&VisibilityEngine::bisect_alt_line(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), sn, mo))
            }
            "ve.bisectSunset00UT" => {
                let (sn, _) = pilih(&mut meeus, &mut vsop, a.s(4));
                ok(&VisibilityEngine::bisect_sunset00_ut(a.i(0), a.i(1), a.i(2), a.d(3), sn))
            }
            "ve.calcFajarNZUTC" => {
                let (sn, _) = pilih(&mut meeus, &mut vsop, a.s(2));
                ok(&VisibilityEngine::calc_fajar_nz_utc(a.d(0), a.d(1), sn))
            }
            "ve.computeVisibility" => {
                let p = a.map(0);
                ok(&VisibilityEngine::compute_visibility(&VisibilityComputeParams {
                    bln_h: i(p, "blnH"),
                    thn_h: i(p, "thnH"),
                    tbh_hari: i(p, "tbhHari"),
                    lat_step: dn(p, "latStep"),
                    method: sp(p, "method"),
                    subuh_angle: dn(p, "subuhAngle"),
                    akurasi: sp(p, "akurasi"),
                }))
            }

            // ── Kastner ──
            "ks.hitung" => {
                let p = a.map(0);
                let o = obj(p, "obs");
                let obs = KastnerObserver {
                    name: s(o, "name").to_string(),
                    lat: d(o, "lat", 0.0),
                    lon: d(o, "lon", 0.0),
                    elev: d(o, "elev", 0.0),
                    tz: d(o, "tz", 7.0),
                    temp: d(o, "temp", 10.0),
                    pres: d(o, "pres", 1010.0),
                };
                let mode = KastnerMode::from_value(s(p, "mode")).map_err(|e| e.to_string())?;
                let r = KastnerCalculator::hitung(&KastnerInput {
                    bln_h: i(p, "blnH"),
                    thn_h: i(p, "thnH"),
                    tambah_hari: i(p, "tambahHari"),
                    jumlah_menit: i(p, "jumlahMenit"),
                    mode,
                    obs,
                    sky: optics(obj(p, "sky")),
                    hilal: optics(obj(p, "hilal")),
                });
                match r {
                    Err(e) => {
                        assert!(matches!(e, Error::State(_)), "ks.hitung: galat bukan Error::State: {e}");
                        Err(e.to_string())
                    }
                    Ok(r) => {
                        let mut out = norm(&r);
                        out.as_object_mut().expect("objek").insert("csv".into(), Value::String(r.to_csv()));
                        Ok(out)
                    }
                }
            }
            "ks.optics" => {
                let o = optics(a.map(0));
                Ok(json!({"ft": o.ft(), "de": o.de(), "dm": o.dm(), "fp": o.fp(), "fa": o.fa(), "fm": o.fm(),
                    "fr": o.fr()}))
            }
            "ks.gabungkanKata" => ok(&Kastner::gabungkan_kata(a.s(0))),
            "ks.lokasiUntukJudul" => ok(&Kastner::lokasi_untuk_judul(a.s(0))),

            // ── Vincenty ──
            "vc.vincentyLokasi1" => ok(&Vincenty::vincenty_lokasi1(a.d(0), a.d(1), a.d(2), a.d(3), a.s(4))),
            "vc.hitungKm" => ok(&Vincenty::hitung_jarak_km(a.d(0), a.d(1), a.d(2), a.d(3))),
            "vc.parseKoordinat" => ok(&Vincenty::parse_koordinat(a.s(0))),

            // ── Kurva visib ──
            "kv.toMari" => ok(&KurvaVisib::to_mari(a.d(0))),
            "kv.fromMari" => ok(&KurvaVisib::from_mari(a.d(0))),
            "kv.odehQ" => ok(&KurvaVisib::odeh_q(a.d(0), a.d(1), a.d(2), a.d(3))),
            "kv.dazAt" => ok(&KurvaVisib::daz_pada_tinggi(a.d(0), a.d(1), a.d(2))),
            "kv.odeh" => ok(&KurvaVisib::batas_zona_odeh(a.d(0), a.d(1), a.d(2), a.d(3))),
            "kv.compute" => {
                let p = a.map(0);
                let cities = p["cities"]
                    .as_array()
                    .expect("cities")
                    .iter()
                    .map(|co| {
                        let c = co.as_object().expect("city");
                        KurvaCity {
                            key: s(c, "key").to_string(),
                            name: s(c, "name").to_string(),
                            prov: s(c, "prov").to_string(),
                            lat: d(c, "lat", 0.0),
                            lon: d(c, "lon", 0.0),
                            elev: dn(c, "elev"),
                            tz: dn(c, "tz"),
                        }
                    })
                    .collect();
                let r = KurvaVisib::compute_kurva_visib(&KurvaVisibParams {
                    bln_h: i(p, "blnH"),
                    thn_h: i(p, "thnH"),
                    tbh_hari: i(p, "tbhHari"),
                    cities,
                });
                let zones: Vec<_> = r.points.iter().map(KurvaVisib::zona_odeh).collect();
                let mabims: Vec<_> = r.points.iter().map(KurvaVisib::memenuhi_mabims364_g).collect();
                Ok(json!({"points": norm(&r.points), "meta": norm(&r.meta), "zones": norm(&zones),
                    "mabims364G": mabims, "refs": norm(&KurvaVisib::refs_for(&r.points))}))
            }

            // ── Hari raya ──
            "hr.hitungHariRaya" => ok(&HariRaya::hitung_hari_raya(a.s(0), TanggalSipil::new(a.i(1), a.i(2), a.i(3)))),
            "hr.cjdnAwalBulan" => ok(&HariRaya::cjdn_awal_bulan(a.s(0), a.i(1), a.i(2))),
            "hr.isRamadanMalam" => {
                let key = a.s(3);
                let h = ramadan.entry(key.to_string()).or_default();
                ok(&h.is_ramadan_malam(a.i(0), a.i(1), a.i(2), key))
            }

            // ── Fase Bulan ──
            "mp.computeYearEvents" => Ok(Value::Array(
                FaseBulan::fase_bulan_setahun(a.i(0), a.d(1))
                    .iter()
                    .map(|e| {
                        json!({"tahun": e.tahun, "bulan": e.bulan, "tanggal": e.tanggal, "hour": norm(&e.hour),
                            "kind": e.kind})
                    })
                    .collect(),
            )),

            // ── Lingkaran kontak gerhana Bulan ──
            "le.buildContactCircles" => {
                let contacts = a.map(0);
                let out: Vec<Value> = GerhanaBulanPeta::build_contact_circles(|k| num(contacts.get(k)))
                    .iter()
                    .map(|c| {
                        let pts: Vec<_> = c.points.iter().step_by(45).collect();
                        let segments: Vec<usize> =
                            GerhanaBulanPeta::split_at_antimeridian(&c.points).iter().map(Vec::len).collect();
                        json!({"key": c.key, "n": c.points.len(), "points": norm(&pts), "segments": segments})
                    })
                    .collect();
                Ok(Value::Array(out))
            }
            _ => unknown(fn_),
        }
    });
}
