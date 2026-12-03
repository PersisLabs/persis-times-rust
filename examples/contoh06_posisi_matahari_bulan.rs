//! Posisi Matahari & Bulan: ringkasan efemeris, fungsi tingkat rendah, Meeus, dan format sudut/jam.
use persis_times::{
    DynamicalTime, JulianDay, MathFunction, MoonFunction, MoonService, SunCalculator, SunFunction, SunService,
};

fn main() {
    let mf = MathFunction;
    let jdc = JulianDay;
    let (g_lon, g_lat, elev) = (106.8456, -6.2088, 8.0);

    // 1) Ringkasan efemeris siap pakai (geosentris & toposentris).
    //    Argumen: tgl_m, bln_m, thn_m, jam, menit, detik (06:00 WIB), g_lon, g_lat, elev, tm_zn, temp, pres,
    //    delta_t (None = otomatis).
    let sun = SunService::default().calculate(2, 12, 2026, 6, 0, 0, g_lon, g_lat, elev, 7.0, 27.0, 1010.0, None);
    let moon = MoonService::default().calculate(2, 12, 2026, 6, 0, 0, g_lon, g_lat, elev, 7.0, 27.0, 1010.0, None);
    println!("2 Des 2026 06:00 WIB, Jakarta (JD {}, ΔT {} s)", sun.jd, mf.round_double(sun.delta_t, 2));
    println!(
        "  Matahari: deklinasi {}, jarak {} AU",
        mf.dddms(sun.geo_declination_apparent, "", Some(1), ""),
        mf.round_double(sun.geo_distance_au, 6)
    );
    println!(
        "  Bulan   : RA {}, deklinasi {}",
        mf.dhhms(moon.geo_right_ascension_apparent / 15.0, "HH:MM:SS", 1, ""),
        mf.dddms(moon.geo_declination_apparent, "", Some(1), "")
    );
    println!(
        "            jarak {} km, iluminasi {}%",
        mf.round_double(moon.geo_distance_km, 0),
        mf.round_double(moon.geo_illuminated_fraction, 1)
    );
    println!(
        "            tinggi {}°, azimut {}°",
        mf.round_double(moon.topo_altitude_center_observed, 2),
        mf.round_double(moon.topo_azimuth_apparent, 2)
    );
    let jam_lokal = |x: Option<f64>| match x {
        Some(x) if x != 0.0 => {
            let j: f64 = jdc.jdkm(x, 7.0, "JAMDES").parse().expect("jam desimal");
            mf.dhhm(j, "HH:MM", 0, "")
        }
        _ => "-".to_string(),
    };
    println!(
        "            terbit {}, transit {}, terbenam {} WIB",
        jam_lokal(moon.jd_moon_rise),
        jam_lokal(moon.jd_moon_transit),
        jam_lokal(moon.jd_moon_set)
    );

    // 2) Fungsi tingkat rendah: argumen (jd UT, delta_t, bujur, lintang, elevasi, ...).
    let jd = jdc.kmjd(2.0, 12.0, 2026.0, 6.0, 7.0);
    let d_t = DynamicalTime.delta_t(jd);
    let mut sf = SunFunction::default();
    let mut mo = MoonFunction::default();
    println!("\nFungsi tingkat rendah:");
    println!(
        "  bujur ekliptika Matahari (apparent) {}°",
        mf.round_double(sf.sun_geocentric_longitude(jd, d_t, "Appa"), 6)
    );
    println!("  equation of time                   {}", mf.dhhms(sf.equation_of_time(jd, d_t), "MMSS", 1, "+-"));
    println!(
        "  tinggi Bulan toposentris (htc)     {}°",
        mf.round_double(mo.moon_topocentric_altitude(jd, d_t, g_lon, g_lat, elev, 1010.0, 27.0, "htc"), 4)
    );
    println!(
        "  elongasi Bulan–Matahari (geo)      {}°",
        mf.round_double(mo.moon_sun_geocentric_elongation(jd, d_t), 4)
    );

    // 3) Algoritma Meeus (lebih ringan, presisi sedikit di bawah VSOP87/ELP).
    let mut sc = SunCalculator::default();
    println!(
        "  deklinasi Matahari Meeus vs VSOP   {}° vs {}°",
        mf.round_double(sc.sun_geocentric_declination(jd, d_t), 6),
        mf.round_double(sf.sun_geocentric_declination(jd, d_t), 6)
    );

    // 4) Format sudut & jam (Rust tidak punya overload: semua parameter ditulis, nilai default Dart tertera di
    //    rustdoc).
    println!("\nFormat:");
    println!("  dddms(-6.2088, LINTANG)  {}", mf.dddms(-6.2088, "", Some(2), "L"));
    println!("  dddms(106.8456, BUJUR)   {}", mf.dddms(106.8456, "", Some(2), "B"));
    println!("  dhhms(17.9333)           {}", mf.dhhms(17.9333, "HH:MM:SS", 2, ""));
    println!("  dhhm(17.9333)            {}", mf.dhhm(17.9333, "HH:MM", 0, ""));
}
