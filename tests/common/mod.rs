//! Harness paritas: menjalankan fixture dari PersisLabs/persis-times-fixtures (dihasilkan dari package Dart asli)
//! dan membandingkan hasil Rust. Angka: toleransi relatif; string/bool/null: persis; objek: setiap kunci fixture
//! harus ada di hasil Rust.
//!
//! Hasil Rust dinormalisasi lewat `serde::Serialize` (fitur `serde`, aktif saat `cargo test`) dengan serializer
//! khusus: NaN/±Inf menjadi string "NaN"/"Infinity"/"-Infinity" seperti fixture (serde_json biasa menjadikannya
//! null).
#![allow(dead_code)]

use std::cell::Cell;
use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::Once;

use serde::Serialize;
use serde_json::{Map, Value};

mod norm;
pub use norm::norm;

/// Toleransi relatif default.
pub const REL_TOL: f64 = 1e-9;

/// Argumen fixture dengan akses bertipe.
pub struct Args<'a>(pub &'a [Value]);

impl Args<'_> {
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn raw(&self, i: usize) -> &Value {
        &self.0[i]
    }
    pub fn is_null(&self, i: usize) -> bool {
        self.0.get(i).is_none_or(Value::is_null)
    }
    /// Angka (juga string "NaN"/"Infinity"/"-Infinity").
    pub fn d(&self, i: usize) -> f64 {
        to_float(&self.0[i])
    }
    pub fn dn(&self, i: usize) -> Option<f64> {
        (!self.is_null(i)).then(|| self.d(i))
    }
    pub fn i(&self, i: usize) -> i32 {
        self.d(i) as i32
    }
    pub fn in_(&self, i: usize) -> Option<i32> {
        (!self.is_null(i)).then(|| self.i(i))
    }
    pub fn s(&self, i: usize) -> &str {
        self.0[i].as_str().unwrap_or_else(|| panic!("argumen {i} bukan string: {}", self.0[i]))
    }
    pub fn sn(&self, i: usize) -> Option<&str> {
        (!self.is_null(i)).then(|| self.s(i))
    }
    pub fn b(&self, i: usize) -> bool {
        self.0[i].as_bool().unwrap_or_else(|| panic!("argumen {i} bukan bool: {}", self.0[i]))
    }
    pub fn bn(&self, i: usize) -> Option<bool> {
        (!self.is_null(i)).then(|| self.b(i))
    }
    pub fn map(&self, i: usize) -> &Map<String, Value> {
        self.0[i].as_object().unwrap_or_else(|| panic!("argumen {i} bukan objek: {}", self.0[i]))
    }
    pub fn list(&self, i: usize) -> &Vec<Value> {
        self.0[i].as_array().unwrap_or_else(|| panic!("argumen {i} bukan array: {}", self.0[i]))
    }
    /// Array angka (elemen boleh "NaN"/"Infinity").
    pub fn doubles(&self, i: usize) -> Vec<f64> {
        self.list(i).iter().map(to_float).collect()
    }
}

/// Angka JSON atau string NaN/Infinity → f64.
pub fn to_float(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().expect("angka"),
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        Value::String(s) if s == "-Infinity" => f64::NEG_INFINITY,
        _ => panic!("bukan angka: {v}"),
    }
}

/// Hasil satu kasus: nilai ternormalisasi, atau error (fungsi yang di Dart melempar exception).
pub type Hasil = Result<Value, String>;

/// Normalisasi hasil Rust: `ok(&x)`.
pub fn ok<T: Serialize + ?Sized>(v: &T) -> Hasil {
    Ok(norm(v))
}

/// Error untuk fn fixture yang belum di-dispatch.
pub fn unknown(fn_: &str) -> Hasil {
    Err(format!("fn tidak dikenal: {fn_}"))
}

#[derive(Default)]
pub struct Opts {
    pub tol: f64,
    pub canonical: Option<Box<dyn Fn(Value) -> Value>>,
}

fn fixture_dir() -> PathBuf {
    match std::env::var_os("PERSIS_TIMES_FIXTURES") {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata").join("fixtures"),
    }
}

fn load_fixture(area: &str) -> Vec<Value> {
    let f = fixture_dir().join(format!("{area}.json"));
    let raw = std::fs::read_to_string(&f)
        .unwrap_or_else(|e| panic!("fixture {} tidak ada ({e}). Jalankan: ./scripts/fetch-fixtures.sh", f.display()));
    let cases: Vec<Value> = serde_json::from_str(&raw).unwrap_or_else(|e| panic!("fixture {}: {e}", f.display()));
    assert!(!cases.is_empty(), "fixture {area} kosong");
    cases
}

thread_local! {
    static DALAM_DISPATCH: Cell<bool> = const { Cell::new(false) };
}

/// Panic di dalam dispatch dianggap "melempar" (seperti exception Dart) dan tidak dicetak; panic lain tetap tampil.
fn pasang_panic_hook() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let bawaan = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if !DALAM_DISPATCH.with(Cell::get) {
                bawaan(info);
            }
        }));
    });
}

fn safe_dispatch(dispatch: &mut dyn FnMut(&str, &Args) -> Hasil, fn_: &str, a: &Args) -> Hasil {
    DALAM_DISPATCH.with(|c| c.set(true));
    let r = panic::catch_unwind(AssertUnwindSafe(|| dispatch(fn_, a)));
    DALAM_DISPATCH.with(|c| c.set(false));
    match r {
        Ok(h) => h,
        Err(p) => {
            let msg = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_else(|| "panic".into());
            Err(format!("panic: {msg}"))
        }
    }
}

/// Jalankan semua kasus fixture `area` dengan toleransi default.
pub fn run_parity(area: &str, dispatch: impl FnMut(&str, &Args) -> Hasil) {
    run_parity_with(area, dispatch, Opts::default());
}

/// Jalankan semua kasus fixture `area` dan laporkan semua kegagalan (maks. 25 pertama ditampilkan). Kasus yang di
/// Dart melempar exception (`{"error": ...}`) lolos bila port Rust mengembalikan `Err` atau panic.
pub fn run_parity_with(area: &str, mut dispatch: impl FnMut(&str, &Args) -> Hasil, o: Opts) {
    pasang_panic_hook();
    let tol = if o.tol == 0.0 { REL_TOL } else { o.tol };
    let cases = load_fixture(area);
    let mut failures = Vec::new();
    for c in &cases {
        let fn_ = c["fn"].as_str().expect("fn");
        let args_v = c["args"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let label = format!("{fn_}({})", Value::Array(args_v.to_vec()));
        let expected = &c["result"];
        let expects_error = expected.as_object().is_some_and(|m| m.contains_key("error"));

        match safe_dispatch(&mut dispatch, fn_, &Args(args_v)) {
            Err(e) => {
                if !expects_error {
                    failures.push(format!("{label}: {e}"));
                }
            }
            Ok(mut actual) => {
                let mut expected = expected.clone();
                if let Some(canon) = &o.canonical {
                    actual = canon(actual);
                    expected = canon(expected);
                }
                if let Err(e) = assert_close(&actual, &expected, &label, tol) {
                    failures.push(e);
                }
            }
        }
    }
    if !failures.is_empty() {
        let shown: Vec<_> = failures.iter().take(25).cloned().collect();
        panic!("{} dari {} kasus {area} gagal:\n{}", failures.len(), cases.len(), shown.join("\n"));
    }
    println!("{} kasus {area} identik dengan Dart", cases.len());
}

/// Bandingkan secara mendalam; angka memakai toleransi relatif.
pub fn assert_close(a: &Value, expected: &Value, path: &str, tol: f64) -> Result<(), String> {
    match expected {
        Value::Number(n) => {
            let e = n.as_f64().expect("angka");
            let Some(x) = a.as_f64() else {
                return Err(format!("{path}: {a} ≠ {expected}"));
            };
            let scale = e.abs().max(1.0);
            if (x - e).abs() <= tol * scale {
                Ok(())
            } else {
                Err(format!("{path}: {a} ≠ {expected} (selisih {:e})", (x - e).abs()))
            }
        }
        Value::Array(el) => {
            let Some(al) = a.as_array().filter(|al| al.len() == el.len()) else {
                let n = a.as_array().map_or_else(|| a.to_string(), |al| al.len().to_string());
                return Err(format!("{path}: panjang array beda ({n} vs {})", el.len()));
            };
            for (i, (x, e)) in al.iter().zip(el).enumerate() {
                assert_close(x, e, &format!("{path}[{i}]"), tol)?;
            }
            Ok(())
        }
        Value::Object(em) => {
            let Some(am) = a.as_object() else {
                return Err(format!("{path}: {a} bukan objek"));
            };
            let keys: BTreeMap<_, _> = em.iter().collect();
            for (k, e) in keys {
                let Some(v) = am.get(k) else {
                    return Err(format!("{path}.{k}: kunci tidak ada di hasil Rust"));
                };
                assert_close(v, e, &format!("{path}.{k}"), tol)?;
            }
            Ok(())
        }
        _ => {
            if a == expected {
                Ok(())
            } else {
                Err(format!("{path}: {a} ≠ {expected}"))
            }
        }
    }
}

/// Ganti nilai di bawah `key` (rekursif) dengan penanda bila `is_degenerate(nilai)`. Untuk besaran yang tidak
/// terdefinisi secara fisik dan sangat sensitif terhadap selisih 1 ULP libm.
pub fn mark_degenerate(key: &'static str, is_degenerate: fn(f64) -> bool) -> impl Fn(Value) -> Value {
    fn apply(v: Value, key: &str, deg: fn(f64) -> bool) -> Value {
        match v {
            Value::Array(l) => Value::Array(l.into_iter().map(|e| apply(e, key, deg)).collect()),
            Value::Object(m) => Value::Object(
                m.into_iter()
                    .map(|(k, e)| {
                        let degenerate = k == key && e.as_f64().is_some_and(deg);
                        let e = if degenerate { Value::String("TIDAK_TERDEFINISI".into()) } else { apply(e, key, deg) };
                        (k, e)
                    })
                    .collect(),
            ),
            other => other,
        }
    }
    move |v| apply(v, key, is_degenerate)
}
