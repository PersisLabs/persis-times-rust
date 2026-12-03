//! Waktu salat harian & bulanan (Jakarta, metode Persatuan Islam).
use persis_times::{Ihtiyath, MathFunction, PrayerMethod, SalatService, SalatValue, TanggalSipil};

fn main() {
    let mf = MathFunction;
    let salat = SalatService;
    let (g_lon, g_lat, elev, tm_zn) = (106.8456, -6.2088, 8.0, 7.0);
    let jam = |v: &SalatValue| mf.dhhm(v.time.expect("waktu normal"), "HH:MM", 0, "");

    // 1) Jadwal satu hari. Setiap waktu berupa SalatValue { time: jam desimal | None, status }.
    let hari = salat.waktu_salat_harian_tanggal(
        TanggalSipil::new(2026, 12, 2),
        g_lon,
        g_lat,
        elev,
        tm_zn,
        &PrayerMethod::PERSATUAN_ISLAM,
        Ihtiyath::default(),
    );
    println!("Jakarta, 2 Desember 2026 (Persatuan Islam):");
    for w in hari.as_map() {
        let s = if w.nilai.is_normal() { jam(&w.nilai) } else { w.nilai.status.value().to_string() };
        println!("  {:<9} {s}", w.nama);
    }

    // 2) Bandingkan metode: sudut Subuh/Isya berbeda.
    println!("\nSubuh & Isya per metode:");
    for m in [
        PrayerMethod::KEMENAG_RI,
        PrayerMethod::MUHAMMADIYAH,
        PrayerMethod::MUSLIM_WORLD_LEAGUE,
        PrayerMethod::UMMUL_QURA,
    ] {
        let r =
            salat.waktu_salat_harian_ihtiyath(2, 12, 2026, g_lon, g_lat, elev, tm_zn, &m, Ihtiyath::default(), None);
        println!("  {:<20} subuh {}  isya {}", m.name, jam(&r.subuh), jam(&r.isya));
    }

    // 3) Metode kustom + ihtiyath (menit pengaman) per waktu; waktu yang tidak diisi = 0 menit.
    let kustom = salat.waktu_salat_harian_tanggal(
        TanggalSipil::new(2026, 12, 2),
        g_lon,
        g_lat,
        elev,
        tm_zn,
        &PrayerMethod::custom("Kustom -19/-17", -19.0, -17.0),
        Ihtiyath { subuh: 3, magrib: 3, ..Default::default() },
    );
    println!("\nKustom -19/-17 (+3 menit): subuh {}, magrib {}", jam(&kustom.subuh), jam(&kustom.magrib));

    // 4) Jadwal rentang tanggal (mis. awal Ramadhan 1448 H), satu SalatHarian per hari.
    let rentang = salat.jadwal_salat(
        TanggalSipil::new(2027, 2, 8),
        TanggalSipil::new(2027, 2, 12),
        g_lon,
        g_lat,
        elev,
        tm_zn,
        &PrayerMethod::PERSATUAN_ISLAM,
        Ihtiyath::default(),
    );
    println!("\nTanggal      Subuh  Magrib Isya");
    for h in &rentang {
        println!(
            "  {:02}-{:02}-{} {}  {}  {}",
            h.tanggal,
            h.bulan,
            h.tahun,
            jam(&h.waktu.subuh),
            jam(&h.waktu.magrib),
            jam(&h.waktu.isya)
        );
    }

    // 5) Lintang tinggi: status bukan "normal" ketika Matahari tidak cukup turun.
    let oslo = salat.waktu_salat_harian_ihtiyath(
        21,
        6,
        2027,
        10.75,
        59.91,
        0.0,
        2.0,
        &PrayerMethod::MUSLIM_WORLD_LEAGUE,
        Ihtiyath::default(),
        None,
    );
    println!("\nOslo, 21 Juni 2027: subuh = {}, isya = {}", oslo.subuh.status.value(), oslo.isya.status.value());
}
