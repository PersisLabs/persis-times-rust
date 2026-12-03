//! Pemuat tabel koefisien VSOP87D & ELPMPP02 (format biner PTD1, di-embed dengan `include_bytes!`).
//!
//! Format (big-endian, sama dengan `java.io.DataOutputStream`, dihasilkan `scripts/ConvertData.java` di port Java
//! dari package Dart persis_times 1.0.47):
//!
//! ```text
//! "PTD1" | i32 jumlahTabel | per tabel: u16 panjangNama, nama (ASCII), i32 jumlahBaris,
//! per baris: i32 jumlahKolom, f64 × jumlahKolom
//! ```

use std::collections::HashMap;
use std::sync::OnceLock;

/// Satu tabel: baris × kolom.
pub(crate) type Table = Vec<Vec<f64>>;
/// Semua tabel dalam satu kelas data Dart (nama field → tabel).
pub(crate) type Tables = HashMap<String, Table>;

macro_rules! data_files {
    ($($name:literal),* $(,)?) => {
        const FILES: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("data/", $name, ".bin")))),*
        ];
    };
}

data_files!(
    "MoonDataB001",
    "MoonDataB002",
    "MoonDataB003",
    "MoonDataB004",
    "MoonDataB005",
    "MoonDataB006",
    "MoonDataB007",
    "MoonDataB008",
    "MoonDataB101",
    "MoonDataB201",
    "MoonDataL001",
    "MoonDataL002",
    "MoonDataL003",
    "MoonDataL004",
    "MoonDataL005",
    "MoonDataL006",
    "MoonDataL007",
    "MoonDataL008",
    "MoonDataL009",
    "MoonDataL010",
    "MoonDataL011",
    "MoonDataL012",
    "MoonDataL013",
    "MoonDataL101",
    "MoonDataL201",
    "MoonDataL301",
    "MoonDataR001",
    "MoonDataR002",
    "MoonDataR003",
    "MoonDataR004",
    "MoonDataR005",
    "MoonDataR006",
    "MoonDataR007",
    "MoonDataR008",
    "MoonDataR009",
    "MoonDataR010",
    "MoonDataR011",
    "MoonDataR012",
    "MoonDataR013",
    "MoonDataR101",
    "MoonDataR201",
    "MoonDataR301",
    "SunDataB00",
    "SunDataB01",
    "SunDataB02",
    "SunDataB03",
    "SunDataB04",
    "SunDataL00",
    "SunDataL01",
    "SunDataL02",
    "SunDataL03",
    "SunDataL04",
    "SunDataL05",
    "SunDataR00",
    "SunDataR01",
    "SunDataR02",
    "SunDataR03",
    "SunDataR04",
    "SunDataR05",
);

static CACHE: [OnceLock<Tables>; FILES.len()] = [const { OnceLock::new() }; FILES.len()];

/// Semua tabel dalam satu kelas data Dart, mis. `data_set("MoonDataL101")`. Dimuat sekali, aman lintas thread.
/// Panic bila nama tidak dikenal (bug port).
pub(crate) fn data_set(name: &str) -> &'static Tables {
    let i = FILES
        .iter()
        .position(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("persis_times: nama data tidak dikenal: {name}"));
    CACHE[i].get_or_init(|| parse(name, FILES[i].1))
}

/// Satu tabel, mis. `data_table("MoonDataL101", "elpMpp02MtL1")`. Panic bila tidak ada (bug port).
pub(crate) fn data_table(name: &str, field: &str) -> &'static Table {
    data_set(name).get(field).unwrap_or_else(|| panic!("persis_times: tabel tidak dikenal: {name}.{field}"))
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
    name: &'a str,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let end = self.pos + n;
        let s = self.buf.get(self.pos..end).unwrap_or_else(|| panic!("persis_times: data {} terpotong", self.name));
        self.pos = end;
        s
    }
    fn i32(&mut self) -> usize {
        let v = i32::from_be_bytes(self.take(4).try_into().expect("4 byte"));
        usize::try_from(v).unwrap_or_else(|_| panic!("persis_times: data {} rusak", self.name))
    }
    fn u16(&mut self) -> usize {
        u16::from_be_bytes(self.take(2).try_into().expect("2 byte")) as usize
    }
    fn f64(&mut self) -> f64 {
        f64::from_be_bytes(self.take(8).try_into().expect("8 byte"))
    }
}

fn parse(name: &str, buf: &[u8]) -> Tables {
    let mut r = Reader { buf, pos: 0, name };
    assert!(r.take(4) == b"PTD1", "persis_times: format data tidak dikenal: {name}");
    let n_tables = r.i32();
    let mut out = HashMap::with_capacity(n_tables);
    for _ in 0..n_tables {
        let len = r.u16();
        let field = std::str::from_utf8(r.take(len)).expect("nama tabel ASCII").to_string();
        let n_rows = r.i32();
        let mut rows = Vec::with_capacity(n_rows);
        for _ in 0..n_rows {
            let n_cols = r.i32();
            rows.push((0..n_cols).map(|_| r.f64()).collect());
        }
        out.insert(field, rows);
    }
    assert!(r.pos == buf.len(), "persis_times: sisa {} byte di {name}", buf.len() - r.pos);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semua_data_bisa_dimuat() {
        let mut angka = 0usize;
        for (name, _) in FILES {
            for t in data_set(name).values() {
                angka += t.iter().map(Vec::len).sum::<usize>();
            }
        }
        assert_eq!(FILES.len(), 59);
        assert_eq!(angka, 222_681);
    }

    #[test]
    #[should_panic(expected = "nama data tidak dikenal")]
    fn nama_tidak_dikenal() {
        data_set("MoonDataX999");
    }
}
