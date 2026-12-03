//! Rumus tingkat aplikasi: kriteria visibilitas, peta zona, Kastner, Vincenty, hari raya, dan fase Bulan.
use persis_times::{
    FaseBulan, HariRaya, Kastner, KastnerInput, KastnerMode, KastnerObserver, KastnerOptics, MathFunction,
    NAMA_FASE_BULAN, RamadanHelper, TanggalSipil, Vincenty, VisibilityComputeParams, VisibilityEngine,
};

fn main() -> Result<(), persis_times::Error> {
    let mf = MathFunction;
    let f = |x: f64, n: i32| mf.round_double(x, n); // = toStringAsFixed Dart
    let ya = |x: f64| if x >= 0.0 { "ya" } else { "tidak" };

    // 1) Kriteria visibilitas hilal di satu titik (ghurub 7 Feb 2027, Jakarta).
    // "Akurasi Sedang" = Meeus; "Akurasi Tinggi" = VSOP87D/ELPMPP02.
    let mut astro = VisibilityEngine::astro_untuk_akurasi("Akurasi Sedang");
    let ijt = VisibilityEngine::pre_hitung_ijtimak(9, 1448); // ijtimak menjelang Ramadhan 1448 H
    let v =
        VisibilityEngine::sunset_values(7, 2, 2027, -6.2088, 106.8456, ijt.jd_ijtimak, &mut *astro.sn, &mut *astro.mo)
            .expect("ghurub sesudah ijtimak");
    println!("Visibilitas hilal, ghurub 7 Feb 2027, Jakarta:");
    println!(
        "  tinggi topo {}°, mar'i {}°, ARCV {}°, DAZ {}°, W {}'",
        f(v.moon_alt_topo, 2),
        f(v.moon_alt_mari, 2),
        f(v.arcv, 2),
        f(v.daz, 2),
        f(v.w, 3)
    );
    println!(
        "  Odeh   q = {}   (≥ 5.65 mata telanjang, ≥ 2.00 alat bantu optik)",
        f(VisibilityEngine::q_odeh(v.arcv, v.w), 3)
    );
    println!("  Yallop q = {}   (> 0.216 mudah terlihat)", f(VisibilityEngine::q_yallop(v.arcv_geo, v.w_yallop), 3));
    let maunder = VisibilityEngine::maunder(v.arcv, v.daz);
    println!("  Maunder  = {}   terpenuhi: {}", f(maunder, 3), ya(maunder));
    let bruin = VisibilityEngine::bruin(v.arcv, v.w);
    println!("  Bruin    = {}   terpenuhi: {}", f(bruin, 3), ya(bruin));
    let s = VisibilityEngine::saao(v.moon_alt_topo, v.daz);
    println!("  SAAO     = optik {}, mata {}", f(s.v1, 3), f(s.v2, 3));
    let mabims = VisibilityEngine::kriteria_mabims(v.moon_alt_mari, v.elo_geo);
    println!("  MABIMS   = {}   terpenuhi: {}", f(mabims, 3), ya(mabims));
    let turki = VisibilityEngine::kriteria_turki(v.moon_alt_geo, v.elo_geo);
    println!("  Turki    = {}   terpenuhi: {}", f(turki, 3), ya(turki));

    // 2) Peta zona visibilitas global (poligon [lat, lon] siap digambar di Leaflet/Mapbox/Google Maps).
    // lat_step, method, subuh_angle, akurasi bertipe Option: None = default.
    let peta = VisibilityEngine::compute_visibility(&VisibilityComputeParams {
        bln_h: 9,
        thn_h: 1448,
        tbh_hari: 1,
        lat_step: Some(5.0),
        method: Some("Odeh".into()),
        ..Default::default()
    });
    println!("\nPeta Odeh 1 Ramadhan 1448 H (ghurub {}-{}-{}):", peta.info.tgl_m, peta.info.bln_m, peta.info.thn_m);
    let zona = ["A: mata telanjang", "B: alat optik, bisa mata", "C: alat optik saja", "merah: tidak mungkin"];
    for (i, z) in zona.iter().enumerate() {
        println!("  zona {z:<26} poligon {} titik", peta.polygons[i].len());
    }
    let garis = peta.altitude_lines.iter().filter(|l| !l.is_empty()).count();
    println!("  garis ketinggian 0°–5°: {garis} garis");

    // 3) Model Kastner: kecerahan hilal relatif terhadap langit senja (Dm ≥ 1 = berpeluang terlihat).
    let obs = KastnerObserver { elev: 8.0, ..KastnerObserver::new("INDONESIA Jakarta", -6.2088, 106.8456) };
    let k = Kastner::hitung_kastner(&KastnerInput {
        bln_h: 9,
        thn_h: 1448,
        tambah_hari: 1,
        jumlah_menit: 40,
        mode: KastnerMode::KasatMata,
        obs,
        sky: KastnerOptics::default(),
        hilal: KastnerOptics::default(),
    })?;
    println!("\nKastner {} {} H, {}, {}, ghurub {}:", k.nama_bulan, k.thn_h, k.lokasi, k.masehi, k.sunset_str);
    for (i, langit) in ["bersih (k=0.2)", "moderat (k=0.4)", "kotor (k=0.6)"].iter().enumerate() {
        let dm_maks = k.dm[i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        println!("  langit {langit:<16} Dm maks {}, pertama terlihat {}", f(dm_maks, 2), k.first_str[i]);
    }

    // 4) Jarak geodesik Vincenty (WGS84).
    let d = Vincenty::vincenty_distance(-6.2088, 106.8456, -6.9175, 107.6191); // Jakarta → Bandung
    println!("\nJakarta → Bandung: {} km, azimut {}°", f(d.jarak_km, 2), f(d.azimut_awal, 2));

    // 5) Hari raya berikutnya & malam Ramadhan (kalender "mabims" | "turki" | "ummulqura").
    for key in ["mabims", "turki"] {
        let h = HariRaya::hari_raya_berikutnya(key, TanggalSipil::new(2026, 12, 2));
        let iso =
            |t: &Option<persis_times::TanggalHariRaya>| t.as_ref().map_or("-".into(), |t| t.iso[..10].to_string());
        println!(
            "Hari raya ({key:<6}): 1 Ramadhan {}, Idulfitri {}, Iduladha {}",
            iso(&h.ramadan),
            iso(&h.fitri),
            iso(&h.adha)
        );
    }
    let mut rh = RamadanHelper::default();
    println!(
        "Malam 7 Feb 2027 sudah Ramadhan? {}; malam 6 Feb? {}",
        rh.is_ramadan_malam(7, 2, 2027, "mabims"),
        rh.is_ramadan_malam(6, 2, 2027, "mabims")
    );

    // 6) Fase Bulan setahun (waktu lokal).
    println!("\nFase Bulan Januari–Februari 2027 (WIB):");
    for e in FaseBulan::fase_bulan_setahun(2027, 7.0).iter().filter(|e| e.bulan <= 2) {
        println!(
            "  {:02}-{:02}-{} {}  {}",
            e.tanggal,
            e.bulan,
            e.tahun,
            mf.dhhm(e.hour, "HH:MM", 0, ""),
            NAMA_FASE_BULAN[e.kind as usize]
        );
    }
    Ok(())
}
