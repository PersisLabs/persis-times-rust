//! Arah kiblat, jarak ke Ka'bah, bayangan kiblat, dan rashdul kiblat.
use persis_times::{ArahKiblat, JulianDay, MathFunction, QiblaEventResult, QiblaService};

fn main() {
    let mf = MathFunction;
    let jd = JulianDay;

    let mut qs = QiblaService::default();
    let q = qs.get_qibla(2, 12, 2026, 106.8456, -6.2088, 7.0, "spherical");
    println!("Kiblat dari Jakarta:");
    println!("  arah (bola)      {}", mf.dddms(q.arah_spherical, "", Some(2), ""));
    println!("  arah (ellipsoid) {}", mf.dddms(q.arah_ellipsoid, "", Some(2), ""));
    println!(
        "  arah (Vincenty)  {}  = {}° dari utara",
        mf.dddms(q.arah_vincenty, "", Some(2), ""),
        mf.round_double(q.arah_vincenty, 4)
    );
    println!("  jarak (Vincenty) {} km", mf.round_double(q.jarak_vincenty_km, 1));
    let bayangan = q.bayangan1.map_or("-".to_string(), |b| mf.dhhms(b, "HH:MM:SS", 0, ""));
    println!("  bayangan kiblat 2 Des 2026: {bayangan} WIB");

    // Rashdul kiblat: Matahari tepat di atas Ka'bah (bayangan benda tegak mengarah kiblat).
    // jdkm(..., "JAMDES") mengembalikan String, jadi diurai dulu ke f64.
    let waktu = |e: &QiblaEventResult| {
        let j: f64 = jd.jdkm(e.jd, 7.0, "JAMDES").parse().expect("jam desimal");
        format!("{} pukul {} WIB", jd.jdkm(e.jd, 7.0, ""), mf.dhhms(j, "HH:MM:SS", 0, ""))
    };
    println!("\nRashdul kiblat 2026 (tahun dari thnM):");
    println!("  {}", waktu(&q.rashdul1));
    println!("  {}", waktu(&q.rashdul2));

    // Kota lain, langsung lewat ArahKiblat.
    let ak = ArahKiblat::default();
    println!("\nArah kiblat (Vincenty) & jarak:");
    for (nama, lon, lat) in [("London", -0.1276, 51.5072), ("New York", -74.006, 40.7128), ("Tokyo", 139.6917, 35.6895)]
    {
        let arah = ak.arah_qibla_vincenty(lon, lat, "PtoQ");
        let jarak = ak.arah_qibla_vincenty(lon, lat, "Dist") / 1000.0;
        println!("  {nama:<9} {:>6}°  {} km", mf.round_double(arah, 2), mf.round_double(jarak, 0));
    }
}
