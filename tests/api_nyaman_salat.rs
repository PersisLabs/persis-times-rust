//! API bertipe (Ihtiyath, SalatHarian, TanggalSipil, TanggalHijriah) harus identik dengan API paritas. Terjemahan
//! `api_nyaman_salat_test.go` (= ApiNyamanTest.java); `time.Time` Go diganti [`TanggalSipil`].
mod common;

use common::norm;
use persis_times::{
    Ihtiyath, JulianDay, NilaiKalender, PrayerMethod, SalatDailyResult, SalatRangeValue, SalatService, TanggalSipil,
};
use serde::Serialize;

const JAKARTA_LON: f64 = 106.8456;
const JAKARTA_LAT: f64 = -6.2088;

/// Bandingkan lewat `norm` supaya NaN == NaN (seperti `Double.equals` di record Java).
fn sama<A: Serialize + ?Sized, B: Serialize + ?Sized>(label: &str, got: &A, want: &B) {
    let (g, w) = (norm(got), norm(want));
    assert_eq!(g, w, "{label}");
}

/// Tanggal berikutnya (kalender Gregorian proleptik), pengganti `time.Time.AddDate(0, 0, 1)` di uji Go.
fn besok(t: TanggalSipil) -> TanggalSipil {
    let kabisat = (t.tahun % 4 == 0 && t.tahun % 100 != 0) || t.tahun % 400 == 0;
    let jumlah = match t.bulan {
        2 if kabisat => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if t.tanggal < jumlah {
        TanggalSipil::new(t.tahun, t.bulan, t.tanggal + 1)
    } else if t.bulan < 12 {
        TanggalSipil::new(t.tahun, t.bulan + 1, 1)
    } else {
        TanggalSipil::new(t.tahun + 1, 1, 1)
    }
}

#[test]
fn jd_ke_hijriah_sama_dengan_jdkh() {
    let jd = JulianDay;
    let mut n = 0;
    let mut j = 1_948_000.3;
    while j < 2_600_000.0 {
        for tz in [-11.0, 0.0, 3.5, 7.0, 14.0] {
            for e in 1..=2 {
                for l in 1..=4 {
                    let h = jd.jd_ke_hijriah_dengan(j, tz, e, l);
                    let (fe, fl) = (f64::from(e), f64::from(l));
                    let got = (
                        NilaiKalender::Angka(h.tanggal),
                        NilaiKalender::Angka(h.bulan),
                        NilaiKalender::Angka(h.tahun),
                        NilaiKalender::Teks(h.nama_bulan.clone()),
                        NilaiKalender::Teks(h.nama_hari.clone()),
                        NilaiKalender::Teks(h.format()),
                    );
                    let want = (
                        jd.jdkh(j, tz, fe, fl, "TGLH"),
                        jd.jdkh(j, tz, fe, fl, "BLNH"),
                        jd.jdkh(j, tz, fe, fl, "THNH"),
                        jd.jdkh(j, tz, fe, fl, "NMBLNH"),
                        jd.jdkh(j, tz, fe, fl, "HRH"),
                        jd.jdkh(j, tz, fe, fl, ""),
                    );
                    assert_eq!(got, want, "jd {j} tz {tz} e {e} l {l}");
                    n += 1;
                }
            }
        }
        j += 97.37;
    }
    assert_eq!(
        NilaiKalender::Teks(jd.jd_ke_hijriah(2_461_377.5, 7.0).format()),
        jd.jdkh(2_461_377.5, 7.0, 2.0, 2.0, "")
    );
    assert!(n > 100_000, "hanya {n} kasus");
}

#[test]
fn cjdn_ke_hijriah_sama_dengan_cjdnkh() {
    let jd = JulianDay;
    let mut c = 1_948_000.0;
    while c < 2_600_000.0 {
        for e in 1..=2 {
            for l in 1..=4 {
                let h = jd.cjdn_ke_hijriah_dengan(c, e, l);
                let (fe, fl) = (f64::from(e), f64::from(l));
                let got = (
                    NilaiKalender::Angka(h.tanggal),
                    NilaiKalender::Angka(h.bulan),
                    NilaiKalender::Angka(h.tahun),
                    NilaiKalender::Teks(h.nama_bulan.clone()),
                    NilaiKalender::Teks(h.nama_hari.clone()),
                    NilaiKalender::Teks(h.pasaran.clone()),
                );
                let want = (
                    jd.cjdnkh(c, fe, fl, "TGLH"),
                    jd.cjdnkh(c, fe, fl, "BLNH"),
                    jd.cjdnkh(c, fe, fl, "THNH"),
                    jd.cjdnkh(c, fe, fl, "NMBLNH"),
                    jd.cjdnkh(c, fe, fl, "HARI"),
                    jd.cjdnkh(c, fe, fl, "PASARAN"),
                );
                assert_eq!(got, want, "cjdn {c} e {e} l {l}");
            }
        }
        assert_eq!(jd.cjdn_ke_hijriah_dengan(c, 2, 2), jd.cjdn_ke_hijriah(c), "cjdn {c}: default bukan (2, 2)");
        c += 13.0;
    }
}

#[test]
fn ihtiyath() {
    let lengkap = |subuh, syuruk, zuhur, asar, magrib, isya| Ihtiyath { subuh, syuruk, zuhur, asar, magrib, isya };
    assert_eq!(Ihtiyath { subuh: 2, magrib: 3, ..Default::default() }, lengkap(2, 0, 0, 0, 3, 0));
    assert_eq!(Ihtiyath::semua(2), lengkap(2, 2, 2, 2, 2, 2));
    let mut ubah = Ihtiyath::semua(2);
    ubah.isya = 7;
    assert_eq!(ubah, lengkap(2, 2, 2, 2, 2, 7));
    assert_eq!(Ihtiyath::semua(2), lengkap(2, 2, 2, 2, 2, 2), "salinan tidak memengaruhi asal");
    assert_eq!(Ihtiyath::default(), lengkap(0, 0, 0, 0, 0, 0), "nilai default bukan tanpa ihtiyath");
}

#[test]
fn waktu_salat_harian_dengan_ihtiyath() {
    let salat = SalatService;
    let iht = Ihtiyath { subuh: 2, syuruk: 1, zuhur: 3, asar: 4, magrib: 2, isya: 5 };
    for m in &PrayerMethod::PREDEFINED {
        for bln in 1..=12 {
            for lat in [JAKARTA_LAT, 21.42, 59.91, 68.0] {
                let lama = salat.waktu_salat_harian(
                    15,
                    bln,
                    2027,
                    JAKARTA_LON,
                    lat,
                    8.0,
                    7.0,
                    m,
                    Some(2),
                    Some(1),
                    Some(9),
                    Some(3),
                    Some(4),
                    Some(2),
                    Some(5),
                    Some(9),
                    None,
                );
                sama(
                    &format!("{} ihtiyath", m.name),
                    &salat.waktu_salat_harian_ihtiyath(15, bln, 2027, JAKARTA_LON, lat, 8.0, 7.0, m, iht, None),
                    &lama,
                );
                sama(
                    &format!("{} tanggal", m.name),
                    &salat.waktu_salat_harian_tanggal(
                        TanggalSipil::new(2027, bln, 15),
                        JAKARTA_LON,
                        lat,
                        8.0,
                        7.0,
                        m,
                        iht,
                    ),
                    &lama,
                );
                for ramadan in [true, false] {
                    sama(
                        &format!("{} ramadan", m.name),
                        &salat.waktu_salat_harian_ihtiyath(
                            15,
                            bln,
                            2027,
                            JAKARTA_LON,
                            lat,
                            8.0,
                            7.0,
                            m,
                            iht,
                            Some(ramadan),
                        ),
                        &salat.waktu_salat_harian(
                            15,
                            bln,
                            2027,
                            JAKARTA_LON,
                            lat,
                            8.0,
                            7.0,
                            m,
                            Some(2),
                            Some(1),
                            None,
                            Some(3),
                            Some(4),
                            Some(2),
                            Some(5),
                            None,
                            Some(ramadan),
                        ),
                    );
                }
            }
            sama(
                &format!("{} tanpa ihtiyath", m.name),
                &salat.waktu_salat_harian_tanggal(
                    TanggalSipil::new(2027, bln, 15),
                    JAKARTA_LON,
                    JAKARTA_LAT,
                    8.0,
                    7.0,
                    m,
                    Ihtiyath::default(),
                ),
                &salat.waktu_salat_harian(
                    15,
                    bln,
                    2027,
                    JAKARTA_LON,
                    JAKARTA_LAT,
                    8.0,
                    7.0,
                    m,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                ),
            );
        }
    }
}

#[test]
fn jadwal_salat_sama_dengan_get_salat_range() {
    let salat = SalatService;
    let iht = Ihtiyath { subuh: 2, syuruk: 1, zuhur: 3, asar: 4, magrib: 2, isya: 5 };
    // Melewati akhir Februari, awal Ramadhan 1448 H (deteksi Ramadan per hari), dan pergantian tahun.
    for m in [PrayerMethod::PERSATUAN_ISLAM, PrayerMethod::UMMUL_QURA] {
        let lama = salat.get_salat_range(
            25,
            1,
            2027,
            15,
            3,
            2027,
            JAKARTA_LON,
            JAKARTA_LAT,
            8.0,
            7.0,
            &m,
            Some(2),
            Some(1),
            Some(9),
            Some(3),
            Some(4),
            Some(2),
            Some(5),
            Some(9),
        );
        let baru = salat.jadwal_salat(
            TanggalSipil::new(2027, 1, 25),
            TanggalSipil::new(2027, 3, 15),
            JAKARTA_LON,
            JAKARTA_LAT,
            8.0,
            7.0,
            &m,
            iht,
        );
        assert_eq!(baru.len(), lama.len(), "{}: panjang", m.name);
        let mut tt = TanggalSipil::new(2027, 1, 25);
        for (i, h) in baru.iter().enumerate() {
            assert_eq!(h.tanggal_masehi(), tt, "{}[{i}]: tanggal", m.name);
            assert_eq!(h.jd, lama[i].jd, "{}[{i}]: jd", m.name);
            let l = &lama[i];
            let lama_map = [l.subuh, l.syuruk, l.duha, l.zuhur, l.asar, l.magrib, l.isya, l.nisfu_lail];
            for (w, want) in h.waktu.as_map().iter().zip(lama_map) {
                let v = match w.nilai.time {
                    Some(t) if w.nilai.is_normal() => SalatRangeValue::Waktu(t),
                    _ => SalatRangeValue::Status(w.nilai.status),
                };
                sama(&format!("{} {}", m.name, w.nama), &v, &want);
            }
            tt = besok(tt);
        }
    }
    let satu = salat.jadwal_salat(
        TanggalSipil::new(2026, 12, 31),
        TanggalSipil::new(2026, 12, 31),
        JAKARTA_LON,
        JAKARTA_LAT,
        8.0,
        7.0,
        &PrayerMethod::KEMENAG_RI,
        Ihtiyath::default(),
    );
    assert_eq!(satu.len(), 1, "satu hari");
    let terbalik = salat.jadwal_salat(
        TanggalSipil::new(2027, 1, 2),
        TanggalSipil::new(2027, 1, 1),
        JAKARTA_LON,
        JAKARTA_LAT,
        8.0,
        7.0,
        &PrayerMethod::KEMENAG_RI,
        Ihtiyath::default(),
    );
    assert!(terbalik.is_empty(), "rentang terbalik");
}

#[test]
fn as_map_berurutan() {
    let salat = SalatService;
    let r: SalatDailyResult = salat.waktu_salat_harian_tanggal(
        TanggalSipil::new(2026, 12, 2),
        JAKARTA_LON,
        JAKARTA_LAT,
        8.0,
        7.0,
        &PrayerMethod::PERSATUAN_ISLAM,
        Ihtiyath::default(),
    );
    let mut m = r.as_map();
    let nama: Vec<&str> = m.iter().map(|w| w.nama.as_str()).collect();
    assert_eq!(nama, ["subuh", "syuruk", "duha", "zuhur", "asar", "magrib", "isya", "nisfuLail"]);
    sama("isya", &m[6].nilai, &r.isya);
    // Mengubah hasil as_map tidak memengaruhi r.
    m[0].nilai = r.isya;
    sama("subuh tetap", &r.as_map()[0].nilai, &r.subuh);
}

#[test]
fn prayer_method_from_name_salinan() {
    let mut p = PrayerMethod::from_name("ummul qura").expect("from_name");
    assert_eq!(p.name, "Ummul Qura");
    assert!(p.isya_berbasis_interval());
    p.name = "diubah".into();
    assert_eq!(PrayerMethod::UMMUL_QURA.name, "Ummul Qura", "from_name mengembalikan alias ke metode bawaan");
    assert!(PrayerMethod::from_name("tidak ada").is_none(), "nama tak dikenal harus None");
}

#[test]
fn tanggal_sipil_serde() {
    let t = TanggalSipil::new(2026, 12, 2);
    assert_eq!(norm(&t), serde_json::json!({"tahun": 2026, "bulan": 12, "tanggal": 2}));
}
