//! Hisab awal bulan: ijtimak, ghurub, data hilal, dan status kriteria (awal Ramadhan 1448 H, Jakarta).
use persis_times::{HisabAwalBulanService, JulianDay, MathFunction};

fn main() {
    let mf = MathFunction;
    let jd = JulianDay;
    let tm_zn = 7.0;
    let waktu = |x: f64| {
        let j: f64 = jd.jdkm(x, tm_zn, "JAMDES").parse().expect("jam desimal");
        format!("{} {} WIB", jd.jdkm(x, tm_zn, ""), mf.dhhms(j, "HH:MM:SS", 0, ""))
    };
    let status = |s: f64| if s == 1.0 { "memenuhi" } else { "tidak memenuhi" };

    for tbh_hari in [0, 1] {
        let h = HisabAwalBulanService.hitung(
            9, 1448, // bulan & tahun Hijriah yang dicari awalnya
            106.8456, -6.2088, // g_lon, g_lat
            tm_zn, 8.0, // tm_zn, elev
            1010.0, 27.0,     // pres (mbar), temp (°C)
            tbh_hari, // 0 = ghurub hari ijtimak, 1 = sehari sesudahnya
            1,        // opt_kriteria
        );

        let terbenam = h.moonset_jd.map_or("-".to_string(), waktu);
        println!("Hilal awal Ramadhan 1448 H, Jakarta (tbhHari = {tbh_hari})");
        println!("  Ijtimak (geosentris)   {}", waktu(h.geojd_ijtimak));
        println!("  Ghurub Matahari        {}", waktu(h.sunset_jd));
        println!("  Terbenam Bulan         {terbenam}");
        println!("  Umur hilal             {}", mf.dhhm((h.sunset_jd - h.geojd_ijtimak) * 24.0, "HHMM", 0, ""));
        println!(
            "  Tinggi hilal hakiki    {} (toposentris, pusat piringan)",
            mf.dddms(h.moon_topo.altitude_airless_center, "", Some(0), "")
        );
        println!(
            "  Tinggi hilal mar'i     {} (+refraksi, piringan atas)",
            mf.dddms(h.moon_topo.altitude_observed_upper, "", Some(0), "")
        );
        println!(
            "  Elongasi (geo / topo)  {}° / {}°",
            mf.round_double(h.hilal.elongation_geo, 2),
            mf.round_double(h.hilal.elongation_topo, 2)
        );
        println!("  q Odeh                 {}", mf.round_double(h.hilal.q_odeh, 3));
        println!("  Kriteria MABIMS        {}", status(h.imkan_mabims_status));
        println!("  Kriteria Turki/KHGT    {}", status(h.imkan_turki_status));
        println!("  Wujudul hilal          {}\n", status(h.wujud_hilal_status));
    }
}
