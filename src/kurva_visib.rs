use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::dart::{js_max, parse_float};
use crate::extras_internal::extras_dclamp;
use crate::{
    DynamicalTime, JulianDay, KurvaKriteria, KurvaMeta, KurvaPoint, KurvaRefs, KurvaVisibParams, KurvaVisibResult,
    MathFunction, MoonFunction, SunFunction, ZonaOdeh,
};

const MF: MathFunction = MathFunction;
const JDC: JulianDay = JulianDay;
const DT: DynamicalTime = DynamicalTime;

/// Nilai bawaan diagram bila belum dihitung: sun_alt −0,8333, sun_mari (tinggi mar'i pusat Matahari saat ghurub)
/// −0,27, delta (paralaks tinggi Bulan) 0,9, moon_sd 0,259, sun_sd 0,267 (Go: `KurvaDefault`).
pub const KURVA_DEFAULT: KurvaRefs =
    KurvaRefs { sun_alt: -0.8333, sun_mari: -0.27, delta: 0.9, moon_sd: 0.259, sun_sd: 0.267 };

/// Port `extras/kurva-visib.ts` (rumus dari `kurva_visib_tab.dart`, aplikasi PERSIS TIMES,
/// lib/pages/almanak_page/tabs/) — diagram "Kurva Visibilitas" gaya RHI: posisi hilal saat ghurub di beberapa
/// lokasi (beda azimut vs tinggi mar'i) beserta kurva kriteria (Odeh, MABIMS, Turki, Danjon, QRNU).
///
/// Hanya bagian komputasi; widget/painter tidak diport. Fungsi bantu painter yang murni
/// ([`KurvaVisib::from_mari`], [`KurvaVisib::batas_zona_odeh`], [`KurvaVisib::daz_pada_tinggi`]) diekspor agar
/// pemakai bisa menggambar kurva sendiri.
///
/// ```
/// use persis_times::{KurvaVisib, ZonaOdeh};
/// assert_eq!(KurvaVisib::zona_odeh_dari_q(3.0), ZonaOdeh::B);
/// let h = KurvaVisib::from_mari(KurvaVisib::to_mari(2.0));
/// assert!((h - 2.0).abs() < 1e-9);
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct KurvaVisib;

impl KurvaVisib {
    /// MABIMS-238T: tinggi mar'i 2°.
    pub const MABIMS238_ALT_MARI: f64 = 2.0;
    /// MABIMS-238T: elongasi toposentris 3°.
    pub const MABIMS238_ELONG: f64 = 3.0;
    /// MABIMS-364: tinggi mar'i 3°.
    pub const MABIMS364_ALT_MARI: f64 = 3.0;
    /// MABIMS-364: elongasi 6,4° (T / G).
    pub const MABIMS364_ELONG: f64 = 6.4;
    /// TURKI-58G: tinggi 5° (sumbu tinggi mar'i).
    pub const ISTANBUL_ALT: f64 = 5.0;
    /// TURKI-58G: elongasi geosentris 8°.
    pub const ISTANBUL_ELONG: f64 = 8.0;
    /// DANJON-7T: elongasi toposentris 7°.
    pub const DANJON_ELONG: f64 = 7.0;
    /// QRNU-99G: elongasi geosentris 9,9°.
    pub const QRNU_ELONG: f64 = 9.9;
    /// Refraksi ufuk baku (34′): ufuk hakiki +0,5667° di atas ufuk mar'i.
    pub const REFRAKSI_UFUK: f64 = 0.5667;

    /// Nama bulan Hijriah versi tab Kurva Visib (Java: `K_KURVA_MONTHS`).
    pub const MONTHS: [&'static str; 12] = [
        "al-Muharram",
        "Shafar",
        "Rabiul Awwal",
        "Rabiul Akhir",
        "Jumadal Ula",
        "Jumadal Akhirah",
        "Rajab",
        "Syaban",
        "Ramadhan",
        "Syawwal",
        "Zulqadah",
        "Zulhijjah",
    ];

    /// Daftar kriteria yang digambar diagram (`_kCrits`; Java: `K_KURVA_KRITERIA`).
    pub fn kriteria() -> Vec<KurvaKriteria> {
        let k = |id: &str, label: &str, short: &str, alt_mari: Option<f64>, elong: f64, geo_elong: bool| {
            KurvaKriteria { id: id.into(), label: label.into(), short_label: short.into(), alt_mari, elong, geo_elong }
        };
        vec![
            k("qrnu", "QRNU-99G (2022)", "QRNU-99G", None, Self::QRNU_ELONG, true),
            k("danjon", "DANJON-7T (1932)", "DANJON-7T", None, Self::DANJON_ELONG, false),
            k("istanbul", "TURKI-58G (2016)", "TURKI-58G", Some(Self::ISTANBUL_ALT), Self::ISTANBUL_ELONG, true),
            k(
                "m364t",
                "MABIMS-364T (2021)",
                "MABIMS-364T",
                Some(Self::MABIMS364_ALT_MARI),
                Self::MABIMS364_ELONG,
                false,
            ),
            k(
                "m364g",
                "MABIMS/PERSIS/IRNU-364G (2023)",
                "MABIMS/PERSIS/IRNU-364G",
                Some(Self::MABIMS364_ALT_MARI),
                Self::MABIMS364_ELONG,
                true,
            ),
            k(
                "m238",
                "MABIMS-238T (1992)",
                "MABIMS-238T",
                Some(Self::MABIMS238_ALT_MARI),
                Self::MABIMS238_ELONG,
                false,
            ),
        ]
    }

    /// Tinggi hakiki → tinggi mar'i memakai refraksi library (P = 1010, T = 10 °C). Di bawah −1° nilai refraksi pada
    /// −1° dipakai konstan.
    pub fn to_mari(h: f64) -> f64 {
        let sun_ref = SunFunction::default();
        h + sun_ref.atmospheric_refraction_from_airless_altitude(js_max(h, -1.0), 1010.0, 10.0)
    }

    /// q Odeh dari tinggi hakiki Bulan `h`, beda azimut `daz`, tinggi Matahari `sun_alt` (semua derajat) dan
    /// semidiameter Bulan `moon_sd` (derajat). Elongasi dihitung dari segitiga bola.
    pub fn odeh_q(h: f64, daz: f64, sun_alt: f64, moon_sd: f64) -> f64 {
        let cos_e = kurva_visib_rad(h).sin() * kurva_visib_rad(sun_alt).sin()
            + kurva_visib_rad(h).cos() * kurva_visib_rad(sun_alt).cos() * kurva_visib_rad(daz).cos();
        let w = moon_sd * (1.0 - cos_e) * 60.0;
        let f = -0.1018 * w * w * w + 0.7319 * w * w - 6.3226 * w + 7.1651;
        h - sun_alt - f
    }

    /// Kebalikan [`KurvaVisib::to_mari`] (bisection 40 langkah di [−3, 60]): tinggi mar'i → tinggi hakiki.
    pub fn from_mari(m: f64) -> f64 {
        let mut lo = -3.0;
        let mut hi = 60.0;
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            if Self::to_mari(mid) < m {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    }

    /// Beda azimut pada tinggi hakiki `h` untuk lingkaran elongasi `elong` yang berpusat di Matahari (tinggi hakiki
    /// `sun_alt`). Semua dalam bingkai tinggi hakiki.
    pub fn daz_pada_tinggi(h: f64, elong: f64, sun_alt: f64) -> f64 {
        let v = (kurva_visib_rad(elong).cos() - kurva_visib_rad(h).sin() * kurva_visib_rad(sun_alt).sin())
            / (kurva_visib_rad(h).cos() * kurva_visib_rad(sun_alt).cos());
        kurva_visib_deg(extras_dclamp(v, -1.0, 1.0).acos())
    }

    /// Batas zona Odeh (tinggi hakiki) pada beda azimut `daz` untuk ambang q = `thr`. `None` = tidak ada (di atas
    /// 40°).
    pub fn batas_zona_odeh(daz: f64, thr: f64, sun_alt: f64, moon_sd: f64) -> Option<f64> {
        let q = |h: f64| Self::odeh_q(h, daz, sun_alt, moon_sd);
        let mut lo = -6.0;
        let mut hi = 40.0;
        if q(lo) >= thr {
            return Some(lo);
        }
        if q(hi) < thr {
            return None;
        }
        for _ in 0..40 {
            let m = (lo + hi) / 2.0;
            if q(m) >= thr {
                hi = m;
            } else {
                lo = m;
            }
        }
        Some((lo + hi) / 2.0)
    }

    /// Memenuhi MABIMS-364G (tinggi mar'i ≥ 3° dan elongasi geosentris ≥ 6,4°, sudah ijtimak).
    pub fn memenuhi_mabims364_g(p: &KurvaPoint) -> bool {
        !p.belum && p.alt_mari >= Self::MABIMS364_ALT_MARI && p.elo_geo >= Self::MABIMS364_ELONG
    }

    /// Zona Odeh dari nilai q: A (≥ 5,65), B (≥ 2), C (≥ −0,96), D.
    pub fn zona_odeh_dari_q(q: f64) -> ZonaOdeh {
        if q >= 5.65 {
            return ZonaOdeh::A;
        }
        if q >= 2.0 {
            return ZonaOdeh::B;
        }
        if q >= -0.96 {
            return ZonaOdeh::C;
        }
        ZonaOdeh::D
    }

    /// Zona Odeh lokasi (A–D) atau `None` bila belum ijtimak.
    pub fn zona_odeh(p: &KurvaPoint) -> Option<ZonaOdeh> {
        if p.belum {
            return None;
        }
        Some(Self::zona_odeh_dari_q(Self::odeh_q(p.alt_topo, p.daz, p.sun_alt, p.moon_sd)))
    }

    /// Nilai acuan diagram (`_refsFor`): rata-rata tinggi Matahari hakiki & mar'i, semidiameter, dan paralaks Bulan
    /// (hanya lokasi yang sudah ijtimak).
    pub fn refs_for(pts: &[KurvaPoint]) -> KurvaRefs {
        if pts.is_empty() {
            return KURVA_DEFAULT;
        }
        let mut s = 0.0;
        let mut sm = 0.0;
        let mut sd = 0.0;
        let mut ssd = 0.0;
        for p in pts {
            s += p.sun_alt;
            sm += p.sun_mari;
            sd += p.moon_sd;
            ssd += p.sun_sd;
        }
        let mut ok_n = 0;
        let mut dl = 0.0;
        for p in pts {
            if !p.belum {
                dl += p.par;
                ok_n += 1;
            }
        }
        let n = pts.len() as f64;
        let delta = if ok_n != 0 { dl / f64::from(ok_n) } else { KURVA_DEFAULT.delta };
        KurvaRefs { sun_alt: s / n, sun_mari: sm / n, delta, moon_sd: sd / n, sun_sd: ssd / n }
    }

    /// Hitung posisi hilal saat ghurub untuk tiap lokasi. Tanggal acuan = tanggal sipil WIB (ijtimak + `tbh_hari`);
    /// `tbh_hari` tiap lokasi disesuaikan agar tanggal sipil lokalnya sama.
    ///
    /// CATATAN: aslinya memanggil `HisabAwalBulanService.hitung()` hanya untuk `sunsetJD` (=
    /// `jdGhurubSyams(ijtimak[ΔT=0] + tbhKota, …)`) dan `geojdIjtimak` (ijtimak dengan ΔT); di sini kedua nilai itu
    /// dihitung langsung dengan rumus yang sama (jauh lebih ringan). Lokasi yang gagal (panic) dilewati, sama seperti
    /// aslinya (`recover` Go → `std::panic::catch_unwind`; panic hook bawaan tetap mencetak pesannya ke stderr).
    pub fn compute_kurva_visib(p: &KurvaVisibParams) -> KurvaVisibResult {
        let bln_h = p.bln_h;
        let thn_h = p.thn_h;
        let tbh_hari = p.tbh_hari;

        let tz = 7.0; // tanggal sipil WIB
        let mut moon_fn = MoonFunction::default();
        let mut sun_fn = SunFunction::default();

        let approx_ijt = moon_fn.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtima");
        let d_t0 = DT.delta_t(approx_ijt.floor() + 0.5);
        let jd_ijt_ref = moon_fn.geocentric_conjunction(bln_h, thn_h, d_t0, "Ijtima");
        let ref_day = kurva_visib_civil_day(jd_ijt_ref, tz, tbh_hari);

        let mut points = Vec::new();
        let mut meta: Option<KurvaMeta> = None;

        for c in &p.cities {
            // lokasi yang gagal dihitung dilewati
            let _ = catch_unwind(AssertUnwindSafe(|| {
                let lat = c.lat;
                let lon = c.lon;
                let elev = c.elev.unwrap_or(0.0);
                let ctz = c.tz.unwrap_or(tz);
                let tbh_kota = f64::from(tbh_hari) + (ref_day - kurva_visib_civil_day(jd_ijt_ref, ctz, tbh_hari));

                // = HisabAwalBulanService.hitung(...).sunsetJD / .geojdIjtimak
                let jd_sunset = sun_fn.jd_ghurub_syams(approx_ijt + tbh_kota, lat, lon, elev, ctz);
                let jd_ijt = jd_ijt_ref;

                let d_t = DT.delta_t(jd_sunset);
                let pres = 1010.0;
                let temp = 10.0;

                let m_topo = moon_fn.moon_topocentric_altitude(jd_sunset, d_t, lon, lat, elev, pres, temp, "htc");
                let mut m_mari = moon_fn.moon_topocentric_altitude(jd_sunset, d_t, lon, lat, elev, pres, temp, "htoc");
                let s_topo = sun_fn.sun_topocentric_altitude(jd_sunset, d_t, lon, lat, elev, pres, temp, "htc");
                let mut s_mari = sun_fn.sun_topocentric_altitude(jd_sunset, d_t, lon, lat, elev, pres, temp, "htoc");
                if !m_mari.is_finite() || m_topo < -1.0 {
                    m_mari = m_topo;
                }
                if !s_mari.is_finite() {
                    s_mari = s_topo;
                }

                let elo_geo = moon_fn.moon_sun_geocentric_elongation(jd_sunset, d_t);
                let elo_topo = moon_fn.moon_sun_topocentric_elongation(jd_sunset, d_t, lon, lat, elev);
                let par = moon_fn.parallax_in_the_moon_altitude(jd_sunset, d_t, lon, lat, elev);

                let mut daz = moon_fn.moon_topocentric_azimuth(jd_sunset, d_t, lon, lat, elev)
                    - sun_fn.sun_topocentric_azimuth(jd_sunset, d_t, lon, lat, elev);
                while daz > 180.0 {
                    daz -= 360.0;
                }
                while daz < -180.0 {
                    daz += 360.0;
                }

                let sd = moon_fn.moon_topocentric_semidiameter(jd_sunset, d_t, lon, lat, elev);
                let sun_sd = sun_fn.sun_topocentric_semidiameter(jd_sunset, d_t, lon, lat, elev);

                points.push(KurvaPoint {
                    key: c.key.clone(),
                    name: c.name.clone(),
                    prov: c.prov.clone(),
                    daz,
                    alt_topo: m_topo,
                    alt_mari: m_mari,
                    elo_geo,
                    elo_topo,
                    sun_alt: s_topo,
                    sun_mari: s_mari,
                    moon_sd: sd,
                    sun_sd,
                    par,
                    belum: jd_sunset < jd_ijt,
                });

                if meta.is_none() {
                    let jd_hitung = jd_ijt + f64::from(tbh_hari);
                    meta = Some(KurvaMeta {
                        bulan: format!("{} {thn_h} H", Self::MONTHS[(bln_h - 1) as usize]),
                        ijtimak_date: JDC.jdkm(jd_ijt, tz, "THNMHYNS"),
                        ijtimak_time: MF.dhhms(parse_float(&JDC.jdkm(jd_ijt, tz, "JAMDES")), "HH:MM:SS", 0, ""),
                        hitung_date: JDC.jdkm(jd_hitung, tz, "THNMHYNS"),
                    });
                }
            }));
        }

        KurvaVisibResult { points, meta }
    }
}

fn kurva_visib_rad(d: f64) -> f64 {
    (d * std::f64::consts::PI) / 180.0
}

fn kurva_visib_deg(r: f64) -> f64 {
    (r * 180.0) / std::f64::consts::PI
}

fn kurva_visib_civil_day(jd: f64, zone: f64, tbh_hari: i32) -> f64 {
    (jd + f64::from(tbh_hari) + zone / 24.0 + 0.5).floor()
}
