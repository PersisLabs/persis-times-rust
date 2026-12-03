//! Kalender Hijriah: konversi Masehi ↔ Hijriah dengan 4 kriteria + kalender aritmetik.
use persis_times::{CalendarService, JulianDay};

fn main() {
    let mut cal = CalendarService::default();
    let jd = JulianDay;

    // 1) Masehi → Hijriah (tanggal sipil, Hijriah berganti saat ghurub tidak diperhitungkan di sini).
    println!("2 Desember 2026 menurut tiap kriteria:");
    println!("  MABIMS         {}", cal.service_kalender_hijriah_mabims(2, 12, 2026));
    println!("  Wujudul Hilal  {}", cal.service_kalender_hijriah_wh(2, 12, 2026));
    println!("  Ummul Qura     {}", cal.service_kalender_hijriah_uq(2, 12, 2026));
    println!("  Turki / KHGT   {}", cal.service_kalender_hijriah_turki(2, 12, 2026));

    // 2) Hijriah → Masehi: abq_*(bulan, tahun) = JD tanggal 1 bulan Hijriah tersebut.
    println!("\nAwal bulan penting 1448 H:");
    type Abq = fn(&mut CalendarService, i32, i32) -> f64;
    let kriteria: [(&str, Abq); 4] = [
        ("MABIMS", CalendarService::abq_mabims),
        ("Wujudul Hilal", CalendarService::abq_wujudul_hilal),
        ("Ummul Qura", CalendarService::abq_ummul_qura),
        ("Turki/KHGT", CalendarService::abq_turki),
    ];
    for (nama, bulan) in [("1 Ramadhan", 9), ("1 Syawal", 10), ("1 Zulhijjah", 12)] {
        println!("  {nama}");
        for (k, abq) in kriteria {
            println!("    {k:<14} {}", jd.jdkm(abq(&mut cal, bulan, 1448), 7.0, ""));
        }
    }

    // 3) Julian Day & kalender aritmetik (urfi).
    let jd_now = jd.kmjd(2.0, 12.0, 2026.0, 19.5, 7.0); // 2 Des 2026 pukul 19.30 WIB
    println!("\nJD 2 Des 2026 19:30 WIB = {jd_now}");
    println!("Kembali ke Masehi       = {} (jam {})", jd.jdkm(jd_now, 7.0, ""), jd.jdkm(jd_now, 7.0, "JAMDES"));
    let h = jd.jd_ke_hijriah(jd_now, 7.0); // TanggalHijriah { tanggal, bulan, tahun, nama_bulan, nama_hari, pasaran }
    println!("Hijriah aritmetik       = {h}");
    println!("Hari pasaran            = {} {}", h.nama_hari, h.pasaran);
}
