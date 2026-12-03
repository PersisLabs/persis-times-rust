use crate::dart::parse_float;
use crate::extras_internal::{extras_ci_word_at, extras_is_js_ws, extras_is_word_byte, extras_js_trim, extras_ws_len};
use crate::{
    DynamicalTime, Error, JulianDay, KastnerInput, KastnerMode, KastnerResult, MathFunction, MoonFunction, SunFunction,
};

const MF: MathFunction = MathFunction;
const JDC: JulianDay = JulianDay;
const DT: DynamicalTime = DynamicalTime;

/// `Math.LN10` JavaScript / `math.ln10` Dart (= 2.302585092994046).
const KASTNER_LN10: f64 = std::f64::consts::LN_10;

const KASTNER_TIDAK_DIDUKUNG: &str = "Format kalimat tidak didukung.";

/// Kata wilayah yang dibuang dari judul lokasi (urutan alternasi regex aslinya).
const KASTNER_WILAYAH: [&str; 5] = ["KECAMATAN", "KELURAHAN", "DESA", "KABUPATEN", "KOTA"];

/// Port `extras/kastner.ts` (`kastner_calculator.dart`, aplikasi PERSIS TIMES, lib/pages/almanak_page/services/) —
/// Visibilitas Hilal Model Kastner (port Form32 VB.NET), dengan koreksi optik Schaefer untuk binokular/teleskop.
/// Dm > 0 berarti hilal lebih terang dari ambang kontras.
///
/// ```
/// use persis_times::Kastner;
/// assert_eq!(Kastner::gabungkan_kata("INDONESIA Bandung"), "BANDUNG, INDONESIA");
/// assert_eq!(Kastner::lokasi_untuk_judul("INDONESIA Kota Bandar Lampung"), "Bandar Lampung, INDONESIA");
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct Kastner;

impl Kastner {
    /// Nama bulan Hijriah (ejaan kanonik library; Java: `K_BULAN_HIJRI`).
    pub const BULAN_HIJRI: [&'static str; 12] = [
        "Al-Muharram",
        "Shafar",
        "Rabiul Awwal",
        "Rabiul Akhir",
        "Jumadal Ula",
        "Jumadal Akhirah",
        "Rajab",
        "Syaban",
        "Ramadhan",
        "Syawal",
        "Zulqadah",
        "Zulhijjah",
    ];

    /// Ambang "hilal pertama terlihat" (VB memakai Dm ≥ 1).
    pub const AMBANG_DM: f64 = 1.0;

    /// Label tampilan mode (`KastnerModeX.label`); sama dengan [`KastnerMode::label`].
    pub fn kastner_mode_label(mode: KastnerMode) -> &'static str {
        mode.label()
    }

    /// Port persis VB `GabungkanKata`: `"INDONESIA Bandung"` → `"BANDUNG, INDONESIA"`.
    ///
    /// CATATAN Rust: `to_uppercase` memakai special casing (ß → SS) seperti Java/JS `toUpperCase` (Go tidak).
    pub fn gabungkan_kata(kalimat: &str) -> String {
        let kata: Vec<&str> = kalimat.split(' ').collect();
        match kata.len() {
            2 => format!("{}, {}", kata[1].to_uppercase(), kata[0]),
            3 => format!("{} {}, {}", kata[1].to_uppercase(), kata[2], kata[0]),
            4 => format!("{} {} {}, {}", kata[1].to_uppercase(), kata[2], kata[3], kata[0]),
            _ => KASTNER_TIDAK_DIDUKUNG.to_string(),
        }
    }

    /// Judul grafik: pakai [`Kastner::gabungkan_kata`], tetapi bila format tidak didukung tampilkan nama aslinya.
    /// Kata wilayah (KECAMATAN, KELURAHAN, DESA, KABUPATEN, KOTA; tanpa membedakan huruf besar/kecil), koma ganda,
    /// spasi ganda, serta koma/spasi di tepi dibuang.
    pub fn lokasi_untuk_judul(raw: &str) -> String {
        let mut out = extras_js_trim(raw).to_string();
        if !out.contains(',') {
            let r = Self::gabungkan_kata(&out);
            if r != KASTNER_TIDAK_DIDUKUNG {
                out = r;
            }
        }
        let out = kastner_hapus_wilayah(&out);
        let out = kastner_rapikan_koma(&out);
        let out = kastner_rapikan_spasi(&out);
        let out = out.trim_matches(|c: char| c == ',' || extras_is_js_ws(c));
        extras_js_trim(out).to_string()
    }

    /// Hitung kurva Dm Kastner per menit sejak ghurub. [`Error::State`] bila Matahari tidak terbenam pada
    /// tanggal/lokasi itu.
    pub fn hitung_kastner(inp: &KastnerInput) -> Result<KastnerResult, Error> {
        let obs = &inp.obs;
        let lat = obs.lat;
        let lon = obs.lon;
        let elev = obs.elev;
        let pres = obs.pres;
        let temp = obs.temp;

        let mut mo = MoonFunction::default();
        let mut sn = SunFunction::default();

        // Ijtimak geosentris & ghurub (urutan sama dengan VB)
        let jd_nm = mo.geocentric_conjunction(inp.bln_h, inp.thn_h, 0.0, "Ijtima");
        let dlt_t = DT.delta_t(jd_nm.floor() + 0.5);
        let jd_nm2 = mo.geocentric_conjunction(inp.bln_h, inp.thn_h, dlt_t, "Ijtima");
        let jd_gs = sn.jd_ghurub_syams(jd_nm2 + f64::from(inp.tambah_hari), lat, lon, elev, obs.tz);
        if jd_gs == 0.0 {
            return Err(Error::State("Matahari tidak terbenam pada tanggal/lokasi ini.".into()));
        }
        let jam_grb = parse_float(&JDC.jdkm(jd_gs, obs.tz, "JAMDES"));
        let masehi = JDC.jdkm(jd_gs, obs.tz, "THNMHYNS");

        // Fb: teleskop = √2, binokular = 2 (saling meniadakan di Dm).
        let fb = if inp.mode == KastnerMode::Binokular { 2.0 } else { 2f64.sqrt() };

        let step_hari = 1.0 / 1440.0; // 1 menit
        let mut jd = jd_gs;

        let mut tw_sipil = -1;
        let mut tw_naut = -1;
        let mut tw_astro = -1;
        let mut first_min = [-1i32; 3];
        let mut max_min = [-1i32; 3];
        let mut max_dm = [-f64::MAX; 3];
        let mut turun = [false; 3];
        let mut found90 = false;

        let mut menit = Vec::new();
        let mut dm_list: Vec<Vec<f64>> = vec![Vec::new(), Vec::new(), Vec::new()];

        for i in 0..=inp.jumlah_menit {
            // CATATAN: opsi altitude 'htac' tidak dikenal library → diam-diam jatuh ke 'htc' (tanpa refraksi).
            let alt_m = mo.moon_topocentric_altitude(jd, dlt_t, lon, lat, elev, pres, temp, "htac");
            let mz = 90.0 - alt_m;
            let sun_alt_v = sn.sun_topocentric_altitude(jd, dlt_t, lon, lat, elev, pres, temp, "htac");
            let sun_dep = -sun_alt_v; // = -1 * sunAltV
            let rel_azm = (mo.moon_topocentric_azimuth(jd, dlt_t, lon, lat, elev)
                - sn.sun_topocentric_azimuth(jd, dlt_t, lon, lat, elev))
            .abs();

            // Kecerahan langit latar: interpolasi Log L pada z = 90 dan z = 30
            let log_l1 = kastner_log_l_at(90.0, rel_azm, sun_dep);
            let log_l2 = kastner_log_l_at(30.0, rel_azm, sun_dep);
            let log_lp = ((mz - 60.0) / 30.0) * log_l1 + ((90.0 - mz) / 30.0) * log_l2;
            let ls = 290.0 * 10f64.powf(log_lp + 2.5);

            // Kecerahan Bulan di luar atmosfer
            let mpa = mo.moon_topocentric_phase_angle(jd, dlt_t, lon, lat, elev);
            let el_tp = mo.moon_sun_topocentric_elongation(jd, dlt_t, lon, lat, elev);
            let mvis_m = -12.73 + 1.49 * kastner_rad(mpa).abs() + 0.043 * kastner_rad(mpa).powf(4.0);
            let sdm = mo.moon_topocentric_semidiameter(jd, dlt_t, lon, lat, elev);
            // VB & workbook memakai 22/7 (bukan π); dipertahankan.
            let ac_deg = 0.5 * (22.0 / 7.0) * (sdm * sdm) * (1.0 + kastner_rad(180.0 - el_tp).cos());
            let l_moon = (1.0 / ac_deg) * 2.51f64.powf(10.0 - mvis_m);

            // Massa udara
            let first = kastner_rad(mz).cos();
            let second = 0.025 * (-11.0 * kastner_rad(mz).cos()).exp();
            let x_raw = 1.0 / (first + second);
            let x_final = if x_raw < 0.0 { f64::NAN } else { x_raw };

            // Akhir senja
            let sun_depth = -sun_dep;
            if tw_sipil == -1 && sun_depth <= -6.0 {
                tw_sipil = i;
            }
            if tw_naut == -1 && sun_depth <= -12.0 {
                tw_naut = i;
            }
            if tw_astro == -1 && sun_depth <= -18.0 {
                tw_astro = i;
            }

            // Redaman atmosfer: k = 0,2 / 0,4 / 0,6
            let l_moon2 =
                [l_moon * (-0.2 * x_final).exp(), l_moon * (-0.4 * x_final).exp(), l_moon * (-0.6 * x_final).exp()];

            let la1 = 290.0 + 105.0 * (-(90.0 - mz).powf(2.0) / 1600.0).exp();

            let mut dm = [f64::NAN; 3];
            if inp.mode == KastnerMode::KasatMata {
                for k in 0..3 {
                    dm[k] = 2.5 * kastner_log10(l_moon2[k] / (ls + la1));
                }
            } else {
                // Binokular / Teleskop (Schaefer): langit latar memakai Fp — sesuai workbook.
                let sky = &inp.sky;
                let hil = &inp.hilal;
                let log_t2 = (ls + la1) / (fb * sky.ft() * sky.fp() * sky.fa() * sky.fm());
                let div_h = fb * hil.ft() * hil.fp() * hil.fa() * hil.fr();
                for k in 0..3 {
                    dm[k] = 2.5 * kastner_log10(l_moon2[k] / div_h / log_t2);
                }
            }

            // Deteksi penurunan setelah puncak → hentikan jika naik lagi
            for k in 0..3 {
                if dm[k] < max_dm[k] - 0.1 {
                    turun[k] = true;
                }
            }
            if (0..3).any(|k| turun[k] && dm[k] > max_dm[k]) {
                break;
            }

            // Simpan titik sampai ada Dm ≤ −90
            if !found90 && dm.iter().all(|d| d.is_finite()) {
                if dm[0] <= -90.0 || dm[1] <= -90.0 || dm[2] <= -90.0 {
                    found90 = true;
                } else {
                    menit.push(i);
                    for k in 0..3 {
                        dm_list[k].push(dm[k]);
                    }
                }
            }

            // Jam pertama terlihat & puncak
            for k in 0..3 {
                if first_min[k] < 0 && dm[k] >= Self::AMBANG_DM {
                    first_min[k] = i;
                }
            }
            for k in 0..3 {
                if dm[k] > max_dm[k] {
                    max_dm[k] = dm[k];
                    max_min[k] = i;
                }
            }

            jd += step_hari;
        }

        let first_str = (0..3)
            .map(|k| {
                if first_min[k] >= 0 {
                    kastner_hhmmss(jam_grb + f64::from(first_min[k]) / 60.0)
                } else {
                    "-".to_string()
                }
            })
            .collect();
        let max_str = (0..3)
            .map(|k| {
                if max_dm[k] >= 0.0 && max_min[k] >= 0 {
                    kastner_hhmmss(jam_grb + f64::from(max_min[k]) / 60.0)
                } else {
                    "-".to_string()
                }
            })
            .collect();

        Ok(KastnerResult {
            mode: inp.mode,
            nama_bulan: Self::BULAN_HIJRI[(inp.bln_h - 1) as usize].to_string(),
            thn_h: inp.thn_h,
            lokasi: Self::lokasi_untuk_judul(&obs.name),
            masehi,
            sunset_str: kastner_hhmmss(jam_grb),
            menit,
            dm: dm_list,
            tw_sipil,
            tw_naut,
            tw_astro,
            first_str,
            max_str,
        })
    }
}

fn kastner_log10(x: f64) -> f64 {
    x.ln() / KASTNER_LN10
}

fn kastner_rad(deg: f64) -> f64 {
    (deg * std::f64::consts::PI) / 180.0
}

/// Kecerahan langit latar Log L pada jarak zenit z.
fn kastner_log_l_at(z: f64, rel_azm: f64, sun_dep: f64) -> f64 {
    -(7.5e-5 * z + 5.05e-3) * rel_azm + (3.67e-4 * z - 0.458) * sun_dep + 9.17e-3 * z + 3.525
}

fn kastner_hhmmss(jam: f64) -> String {
    MF.dhhms(jam, "HH:MM:SS", 0, "")
}

/// Regex Go `\b(KECAMATAN|KELURAHAN|DESA|KABUPATEN|KOTA)\b\s*` (tanpa membedakan huruf besar/kecil, hanya ASCII) →
/// "" (ReplaceAll).
fn kastner_hapus_wilayah(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut p = 0;
    while p < s.len() {
        if p == 0 || !extras_is_word_byte(b[p - 1]) {
            let cocok = KASTNER_WILAYAH.iter().find(|w| {
                extras_ci_word_at(s, p, w) && (p + w.len() == s.len() || !extras_is_word_byte(b[p + w.len()]))
            });
            if let Some(w) = cocok {
                let akhir = p + w.len();
                p = akhir + extras_ws_len(s, akhir);
                continue;
            }
        }
        let c = s[p..].chars().next().expect("batas karakter");
        out.push(c);
        p += c.len_utf8();
    }
    out
}

/// Regex Go `\s*,(\s*,)+` → "," (ReplaceAll, leftmost-first, serakah).
fn kastner_rapikan_koma(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut p = 0;
    while p < s.len() {
        let mut j = p + extras_ws_len(s, p);
        if j < b.len() && b[j] == b',' {
            j += 1;
            let mut ulang = 0;
            loop {
                let k = j + extras_ws_len(s, j);
                if k < b.len() && b[k] == b',' {
                    j = k + 1;
                    ulang += 1;
                } else {
                    break;
                }
            }
            if ulang >= 1 {
                out.push(',');
                p = j;
                continue;
            }
        }
        let c = s[p..].chars().next().expect("batas karakter");
        out.push(c);
        p += c.len_utf8();
    }
    out
}

/// Regex Go `\s{2,}` → " " (ReplaceAll).
fn kastner_rapikan_spasi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut deret = String::new();
    for c in s.chars() {
        if extras_is_js_ws(c) {
            deret.push(c);
            continue;
        }
        kastner_tutup_deret(&mut out, &mut deret);
        out.push(c);
    }
    kastner_tutup_deret(&mut out, &mut deret);
    out
}

fn kastner_tutup_deret(out: &mut String, deret: &mut String) {
    if deret.chars().count() >= 2 {
        out.push(' ');
    } else {
        out.push_str(deret);
    }
    deret.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regex_manual() {
        assert_eq!(kastner_hapus_wilayah("KOTA Bandung, kabupaten  X, KOTAMADYA, desa"), "Bandung, X, KOTAMADYA, ");
        assert_eq!(kastner_hapus_wilayah("XKOTA KOTA_ KOTA"), "XKOTA KOTA_ ");
        assert_eq!(kastner_rapikan_koma("a ,  , ,b,c,,"), "a,b,c,");
        assert_eq!(kastner_rapikan_spasi("a  b \u{00A0}c d"), "a b c d");
        assert_eq!(Kastner::lokasi_untuk_judul("  KABUPATEN Bandung,  , Jawa Barat ,"), "Bandung, Jawa Barat");
    }
}
