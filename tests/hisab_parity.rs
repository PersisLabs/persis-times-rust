//! Paritas ArahKiblat, QiblaService, HisabAwalBulanService, PetaVisibilitasService dengan Dart (fixture hisab).
//! ArahKiblat memakai parameter posisi; service memakai satu objek opsi (parameter bernama Dart) di args[0] yang
//! dipetakan ke parameter posisional. Dispatch generik TS ditulis eksplisit per "alias.method".
mod common;

use common::{Args, Hasil, ok, run_parity, to_float, unknown};
use persis_times::{ArahKiblat, HisabAwalBulanService, PetaVisibilitasService, QiblaService};
use serde_json::{Map, Value};

/// Seperti `toFloat` Go: kunci tidak ada/null → 0.
fn d(o: &Map<String, Value>, k: &str) -> f64 {
    match o.get(k) {
        None | Some(Value::Null) => 0.0,
        Some(v) => to_float(v),
    }
}

fn dn(o: &Map<String, Value>, k: &str) -> Option<f64> {
    match o.get(k) {
        None | Some(Value::Null) => None,
        Some(v) => Some(to_float(v)),
    }
}

fn i(o: &Map<String, Value>, k: &str) -> i32 {
    d(o, k) as i32
}

/// azQiblat: overload Java tanpa azQiblat = "spherical".
fn az(o: &Map<String, Value>) -> &str {
    match o.get("azQiblat") {
        Some(v) => v.as_str().unwrap_or(""),
        None => "spherical",
    }
}

#[test]
fn hisab_parity() {
    let mut ak = ArahKiblat::default();
    let mut qs = QiblaService::default();
    let hs = HisabAwalBulanService;
    let mut pv = PetaVisibilitasService::default();

    run_parity("hisab", |fn_: &str, a: &Args| -> Hasil {
        match fn_ {
            // ── ArahKiblat ──
            "ak.arahQiblatSpherical" => return ok(&ak.arah_qiblat_spherical(a.d(0), a.d(1))),
            "ak.arahQiblaWithEllipsoidCorrection" => {
                return ok(&ak.arah_qibla_with_ellipsoid_correction(a.d(0), a.d(1)));
            }
            "ak.arahQiblaVincenty" => return ok(&ak.arah_qibla_vincenty(a.d(0), a.d(1), a.s(2))),
            "ak.jarakQiblatSpherical" => return ok(&ak.jarak_qiblat_spherical(a.d(0), a.d(1))),
            "ak.jarakQiblatEllipsoid" => return ok(&ak.jarak_qiblat_ellipsoid(a.d(0), a.d(1))),
            "ak.bayanganQiblatHarian" => {
                return ok(&ak.bayangan_qiblat_harian(a.d(0), a.d(1), a.i(2), a.i(3), a.i(4), a.d(5), a.s(6), a.i(7)));
            }
            "ak.rashdulQiblat" => return ok(&ak.rashdul_qiblat(a.i(0), a.d(1), a.i(2))),
            "ak.antipodaKabah" => return ok(&ak.antipoda_kabah(a.i(0), a.d(1), a.i(2))),
            "ak.rashdulQiblatBulan" => return ok(&ak.rashdul_qiblat_bulan(a.i(0), a.d(1))),
            _ => {}
        }
        let o = a.map(0);
        match fn_ {
            // ── QiblaService ──
            "qs.getQibla" => ok(&qs.get_qibla(
                i(o, "tglM"),
                i(o, "blnM"),
                i(o, "thnM"),
                d(o, "gLon"),
                d(o, "gLat"),
                d(o, "tmZn"),
                az(o),
            )),
            "qs.getQiblaRange" => ok(&qs.get_qibla_range(
                i(o, "tglAwal"),
                i(o, "blnAwal"),
                i(o, "thnAwal"),
                i(o, "tglAkhir"),
                i(o, "blnAkhir"),
                i(o, "thnAkhir"),
                d(o, "gLon"),
                d(o, "gLat"),
                d(o, "tmZn"),
                az(o),
            )),
            "qs.getRashdulRange" => ok(&qs.get_rashdul_range(i(o, "tahunAwal"), i(o, "tahunAkhir"), d(o, "tmZn"))),
            "qs.getAntipodaRange" => ok(&qs.get_antipoda_range(i(o, "tahunAwal"), i(o, "tahunAkhir"), d(o, "tmZn"))),
            "qs.getRashdulBulanRange" => {
                ok(&qs.get_rashdul_bulan_range(i(o, "tahunAwal"), i(o, "tahunAkhir"), d(o, "tmZn")))
            }

            // ── HisabAwalBulanService ──
            "hs.hitung" => ok(&hs.hitung(
                i(o, "blnH"),
                i(o, "thnH"),
                d(o, "gLon"),
                d(o, "gLat"),
                d(o, "tmZn"),
                d(o, "elev"),
                d(o, "pres"),
                d(o, "temp"),
                i(o, "tbhHari"),
                i(o, "optKriteria"),
            )),

            // ── PetaVisibilitasService ──
            "pv.preHitung" => ok(&pv.pre_hitung(i(o, "blnH"), i(o, "thnH"))),
            "pv.hitung" => ok(&pv.hitung(
                i(o, "blnH"),
                i(o, "thnH"),
                d(o, "gLon"),
                d(o, "gLat"),
                d(o, "tmZn"),
                i(o, "tbhHari"),
                dn(o, "jdIjtimak"),
                dn(o, "deltaT"),
            )),
            _ => unknown(fn_),
        }
    });
}
