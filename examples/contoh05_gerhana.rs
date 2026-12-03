//! Gerhana Matahari (global & lokal) dan daftar gerhana Bulan/Matahari per rentang tahun Hijriah.
use persis_times::{JulianDay, LunarEclipseService, MathFunction, SolarEclipseService, TimeScale};

fn main() {
    let mf = MathFunction;
    let jd = JulianDay;
    let jam = |x: Option<f64>, tz: f64| match x {
        None => "-".to_string(),
        Some(x) => {
            let j: f64 = jd.jdkm(x, tz, "JAMDES").parse().expect("jam desimal");
            mf.dhhms(j, "HH:MM:SS", 0, "")
        }
    };
    let nilai = |x: Option<f64>| x.expect("gerhana terjadi");

    // 1) Gerhana Matahari global. bln_h/thn_h = bulan Hijriah tempat gerhana terjadi (akhir bulan).
    let mut solar = SolarEclipseService::default();
    let g = solar.solar_eclipse_global(9, 1445).expect("ada gerhana");
    println!("Gerhana Matahari Ramadhan 1445 H (global):");
    println!("  jenis       {}", g.jenis);
    println!("  puncak      {} {} UT", jd.jdkm(nilai(g.mx_ut), 0.0, ""), jam(g.mx_ut, 0.0));
    println!(
        "  di          {}, {}",
        mf.dddms(nilai(g.lat_mx), "", Some(0), "LAT"),
        mf.dddms(nilai(g.lon_mx), "", Some(0), "LON")
    );
    println!("  magnitudo   {}", mf.round_double(nilai(g.magnitude), 4));
    println!("  totalitas   {} (di titik puncak)", mf.dhhms(nilai(g.durasi_totalitas), "MMSS", 0, ""));
    println!("  lebar jalur {} km", mf.round_double(nilai(g.lebar), 0));

    // 2) Gerhana Matahari lokal: 20 April 2023 dilihat dari Jakarta.
    //    Argumen: bln_h, thn_h, g_lon, g_lat, elev, pres, temp, tm_zn.
    let lokal = solar.solar_eclipse_local(9, 1444, 106.8456, -6.2088, 8.0, 1010.0, 27.0, 7.0).expect("terlihat");
    println!("\nGerhana Matahari 20 April 2023 dari Jakarta:");
    println!("  jenis       {}", lokal.jenis);
    println!("  mulai       {} WIB", jam(lokal.u1_ut, 7.0));
    println!(
        "  puncak      {} WIB (tinggi Matahari {}°)",
        jam(lokal.mx_ut, 7.0),
        mf.round_double(nilai(lokal.alt_mx), 1)
    );
    println!("  selesai     {} WIB", jam(lokal.u4_ut, 7.0));
    println!(
        "  magnitudo   {}, tertutup {}%",
        mf.round_double(nilai(lokal.magnitude), 3),
        mf.round_double(nilai(lokal.obscuration), 1)
    );

    // 3) Daftar gerhana Bulan 1447–1448 H (waktu dalam UT; tampilkan dalam WIB).
    println!("\nGerhana Bulan 1447–1448 H (WIB):");
    let mut lunar = LunarEclipseService::default();
    for e in lunar.lunar_eclipse_global_range_hijri(1447, 1448) {
        let total = match e.durasi_total {
            Some(d) if d != 0.0 => format!(", total {}", mf.dhhm(d, "HHMM", 0, "")),
            _ => String::new(),
        };
        println!("  {:<26} puncak {}  {}{total}", jd.jdkm(nilai(e.mx), 7.0, ""), jam(e.mx, 7.0), e.jenis);
    }

    // 4) Daftar gerhana Matahari global 1447–1450 H.
    println!("\nGerhana Matahari 1447–1450 H:");
    for e in solar.solar_eclipse_global_range_hijri(1447, 1450, TimeScale::JdUt) {
        println!("  {:<26} {}", jd.jdkm(nilai(e.mx_ut), 0.0, ""), e.jenis);
    }
}
