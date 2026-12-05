//! Opsi koreksi (opt-in) untuk perilaku Dart `persis_times` 1.0.47 yang menyimpang dari rujukan (falak-libs#21,
//! falak-libs#22). Perilaku bawaan tetap identik dengan Dart (diuji paritas di test lain); di sini hanya jalur
//! koreksinya. Cermin `test/koreksi.test.ts` versi TypeScript.
//!
//! Model ΔT bersifat global per proses, jadi setiap test di file ini memegang kunci yang sama dan mengembalikan
//! model ke bawaan setelah selesai (juga saat panic).

use std::sync::{Mutex, MutexGuard};

use persis_times::{
    ArahKiblat, CalendarService, DeltaTModel, DynamicalTime, HisabAwalBulanService, JulianDay, MoonFunction,
    PrayerMethod, QiblaService, R_RATA_RATA_KM,
};

static KUNCI: Mutex<()> = Mutex::new(());

/// Pegang kunci model ΔT; saat dilepas, model dikembalikan ke [`DeltaTModel::Persis`].
struct Model(#[allow(dead_code)] MutexGuard<'static, ()>);

impl Drop for Model {
    fn drop(&mut self) {
        DynamicalTime::set_model(DeltaTModel::Persis);
    }
}

fn kunci() -> Model {
    let g = KUNCI.lock().unwrap_or_else(|e| e.into_inner());
    DynamicalTime::set_model(DeltaTModel::Persis);
    Model(g)
}

const JD: JulianDay = JulianDay;
const DT: DynamicalTime = DynamicalTime;

fn kmjd(tgl: i32, bln: i32, thn: i32) -> f64 {
    JD.kmjd(f64::from(tgl), f64::from(bln), f64::from(thn), 0.0, 0.0)
}

#[test]
fn delta_t_bawaan_tetap_model_dart() {
    let _m = kunci();
    assert_eq!(DynamicalTime::model(), DeltaTModel::Persis);
    assert!(DT.delta_t(kmjd(1, 4, 1857)) < -50000.0);
}

#[test]
fn delta_t_koreksi_nasa_dan_iers() {
    let _m = kunci();
    DynamicalTime::set_model(DeltaTModel::Koreksi);
    assert_eq!(DynamicalTime::model().value(), "koreksi");
    // Nilai acuan NASA (deltatpoly2004) untuk awal tahun (toBeCloseTo(x, 0) = selisih < 0,5).
    let at = |y: i32| DT.delta_t2(kmjd(1, 1, y));
    assert!((at(1830) - 7.6).abs() < 0.5, "1830: {}", at(1830)); // 1800–1860 (Dart: suku t⁶ ×10)
    assert!((at(1890) - -6.2).abs() < 0.5, "1890: {}", at(1890)); // 1860–1900 (Dart: suku t⁵ ×10)
    assert!((at(1915) - 17.3).abs() < 0.5, "1915: {}", at(1915)); // 1900–1920 (Dart: suku t⁴ hilang)
    // Rentang tabel IERS: 2026 ≈ 69,2 s (toBeCloseTo(x, 1) = selisih < 0,05).
    let v2026 = DT.delta_t(kmjd(1, 7, 2026));
    assert!((v2026 - 69.2).abs() < 0.05, "2026-07: {v2026}");
    // Tanpa lompatan saat keluar dari tabel dan di ujung peralihan 2050.
    assert!((DT.delta_t(kmjd(1, 12, 2027)) - DT.delta_t(kmjd(1, 2, 2028))).abs() < 0.5);
    assert!((DT.delta_t(kmjd(1, 11, 2049)) - DT.delta_t(kmjd(1, 2, 2050))).abs() < 0.5);
    // Di luar 1600–2005 (dan di luar tabel) sama dengan polinomial Dart.
    let far = kmjd(1, 1, 1500);
    DynamicalTime::set_model(DeltaTModel::Persis);
    let dart = DT.delta_t(far);
    assert_eq!(DT.delta_t_koreksi(far), dart);
}

#[test]
fn kalender_panjang_bulan_1246_1276_wajar_dengan_koreksi() {
    let _m = kunci();
    DynamicalTime::set_model(DeltaTModel::Koreksi);
    let mut c = CalendarService::default();
    type Abq = fn(&mut CalendarService, i32, i32) -> f64;
    let kriteria: [(&str, Abq); 4] = [
        ("MABIMS", CalendarService::abq_mabims),
        ("Wujudul Hilal", CalendarService::abq_wujudul_hilal),
        ("Ummul Qura", CalendarService::abq_ummul_qura),
        ("Turki", CalendarService::abq_turki),
    ];
    for (nama, abq) in kriteria {
        let mut prev = (abq(&mut c, 12, 1245) + 0.5).floor();
        for y in 1246..=1276 {
            for m in 1..=12 {
                let s = (abq(&mut c, m, y) + 0.5).floor();
                let panjang = s - prev;
                assert!(panjang == 29.0 || panjang == 30.0, "{nama} {m}/{y} H: {panjang} hari");
                prev = s;
            }
        }
    }
}

#[test]
fn isna_15_terpisah_dari_predefined() {
    assert_eq!(PrayerMethod::ISLAMIC_SOCIETY_NORTH_AMERICA_15.hm_subuh, -15.0);
    assert_eq!(PrayerMethod::ISLAMIC_SOCIETY_NORTH_AMERICA_15.hm_isya, -15.0);
    assert_eq!(PrayerMethod::ISLAMIC_SOCIETY_NORTH_AMERICA.hm_subuh, -18.0);
    assert!(!PrayerMethod::PREDEFINED.contains(&PrayerMethod::ISLAMIC_SOCIETY_NORTH_AMERICA_15));
}

#[test]
fn hisab_koreksi_true_mengisi_longitude_true_geometris() {
    let _m = kunci();
    let h = HisabAwalBulanService;
    let dart = h.hitung(9, 1447, 106.8456, -6.2088, 7.0, 8.0, 1010.0, 27.0, 0, 0).moon_geo;
    let fix = h.hitung_opsi(9, 1447, 106.8456, -6.2088, 7.0, 8.0, 1010.0, 27.0, 0, 0, true).moon_geo;
    assert_eq!(dart.longitude_true, dart.longitude_apparent);
    assert_eq!(fix.longitude_apparent, dart.longitude_apparent);
    // Apparent − True = Δψ (+ aberasi kecil), beberapa detik busur.
    let diff = (fix.longitude_apparent - fix.longitude_true).abs() * 3600.0;
    assert!(diff > 1.0 && diff < 20.0, "selisih {diff}″");
}

#[test]
fn kiblat_jarak_spherical_jari_jari_rata_rata() {
    let ak = ArahKiblat::default();
    let eq = ak.jarak_qiblat_spherical(106.8456, -6.2088);
    let rata = ak.jarak_qiblat_spherical_rata_rata(106.8456, -6.2088, R_RATA_RATA_KM);
    assert!((rata - eq * R_RATA_RATA_KM / 6378.137).abs() < 5e-10);
    let r6371 = ak.jarak_qiblat_spherical_rata_rata(106.8456, -6.2088, 6371.0);
    assert!((r6371 - eq * 6371.0 / 6378.137).abs() < 5e-10);
    // Lebih dekat ke jarak elipsoid Vincenty daripada versi jari-jari ekuator.
    let vincenty = ak.arah_qibla_vincenty(106.8456, -6.2088, "Dist") / 1000.0;
    assert!((rata - vincenty).abs() < (eq - vincenty).abs());
}

#[test]
fn rashdul_bulan_koreksi_kulminasi_atas_bawaan_kulminasi_bawah() {
    let _m = kunci();
    let mut ak = ArahKiblat::default();
    let mut mo = MoonFunction::default();
    let lon_k = 39.0 + 49.0 / 60.0 + 34.27 / 3600.0;
    let mut lha = |t: f64| {
        let v = ((mo.moon_geocentric_greenwich_hour_angle(t, DT.delta_t(t)) + lon_k) % 360.0 + 360.0) % 360.0;
        if v > 180.0 { v - 360.0 } else { v }
    };
    let fix = ak.rashdul_qiblat_bulan_opsi(2026, 7.0, true);
    let dart = ak.rashdul_qiblat_bulan(2026, 7.0);
    assert_eq!(fix.len(), 5);
    for e in &fix {
        assert!(lha(e.jd).abs() < 1e-3, "LHA {} di jd {}", lha(e.jd), e.jd);
        assert!((e.deklinasi - 21.4225).abs() <= 0.5, "deklinasi {}", e.deklinasi);
    }
    assert!(!dart.is_empty());
    for e in &dart {
        assert!(lha(e.jd).abs() > 160.0, "LHA bawaan {}", lha(e.jd));
    }
    // Lewat QiblaService.
    let r = QiblaService::default().get_rashdul_bulan_range_opsi(2026, 2026, 7.0, true);
    let jd_r: Vec<f64> = r.data[0].events.iter().map(|e| e.jd).collect();
    let jd_fix: Vec<f64> = fix.iter().map(|e| e.jd).collect();
    assert_eq!(jd_r, jd_fix);
}
