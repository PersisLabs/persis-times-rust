use crate::dart::parse_float;
use crate::extras_internal::{extras_ci_word_at, extras_ws_len};
use crate::{MathFunction, VincentyResult};

const MF: MathFunction = MathFunction;

/// Huruf arah mata angin yang dikenali parser DMS (urutan alternasi regex aslinya).
const VINCENTY_ARAH: [&str; 8] = ["LU", "LS", "BT", "BB", "N", "S", "E", "W"];

/// Port `extras/vincenty.ts` (rumus jarak dari `jarak_safar_page.dart`, aplikasi PERSIS TIMES,
/// lib/pages/lainnya_page/): Vincenty inverse pada ellipsoid WGS84 (pola `arahQiblaVincenty` persis_times dengan
/// titik acuan = lokasi 1), jarak km, dan parser koordinat teks (DMS / desimal).
///
/// ```
/// use persis_times::Vincenty;
/// let r = Vincenty::vincenty_distance(-6.917464, 107.619123, -6.971087, 107.517437);
/// assert!((r.jarak_km - 12.7059).abs() < 1e-3);
/// assert_eq!(Vincenty::parse_koordinat("6° LS 107° BT"), Some([-6.0, 107.0]));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct Vincenty;

impl Vincenty {
    /// Port 1:1 `_vincentyLokasi1(gLon, gLat, lat1, lon1, optResult)`. (g_lat, g_lon) = lokasi 2 (tujuan),
    /// (lat1, lon1) = lokasi 1 (asal).
    ///
    /// `opt_result`: `"Dist"` (default Dart) = jarak meter; `"QtoP"` = azimut awal di lokasi 1 menuju lokasi 2;
    /// `"PtoQ"` = azimut di lokasi 2 menuju lokasi 1 (back azimuth); lainnya = jarak meter. Titik identik → 0.
    pub fn vincenty_lokasi1(g_lon: f64, g_lat: f64, lat1: f64, lon1: f64, opt_result: &str) -> f64 {
        let g_lat_lokasi1 = lat1;
        let g_lon_lokasi1 = lon1;

        let f = 1.0 / 298.257223563;
        let ae: f64 = 6378137.0;
        let be: f64 = 6356752.31424518;

        let u1 = ((1.0 - f) * MF.rad(g_lat_lokasi1).tan()).atan();
        let u2 = ((1.0 - f) * MF.rad(g_lat).tan()).atan();
        let l0 = MF.rad(g_lon - g_lon_lokasi1);

        // Titik identik → jarak 0 (hindari NaN dari pembagian oleh sSigma = 0)
        if g_lat == g_lat_lokasi1 && g_lon == g_lon_lokasi1 {
            return 0.0;
        }

        let mut lambda = l0;
        let mut sigma;
        let mut c2_alpha;
        let mut c2_sigma_m;
        let mut c_sigma;
        let mut s_sigma;
        let mut iterlimit = 0;

        loop {
            iterlimit += 1;
            let lambda0 = lambda;
            c_sigma = u1.sin() * u2.sin() + u1.cos() * u2.cos() * lambda.cos();
            s_sigma = ((u2.cos() * lambda.sin()).powf(2.0)
                + (u1.cos() * u2.sin() - u1.sin() * u2.cos() * lambda.cos()).powf(2.0))
            .sqrt();
            sigma = s_sigma.atan2(c_sigma);
            let s_alpha = (u1.cos() * u2.cos() * lambda.sin()) / s_sigma;
            c2_alpha = 1.0 - s_alpha.powf(2.0);
            c2_sigma_m = c_sigma - (2.0 * u1.sin() * u2.sin()) / c2_alpha;
            let c = (f / 16.0) * c2_alpha * (4.0 + f * (4.0 - 3.0 * c2_alpha));
            lambda = l0
                + (1.0 - c)
                    * f
                    * s_alpha
                    * (sigma + c * s_sigma * (c2_sigma_m + c * c_sigma * (-1.0 + 2.0 * c2_sigma_m.powf(2.0))));
            if !((lambda - lambda0).abs() > 1e-12 && iterlimit < 100) {
                break;
            }
        }

        let alpha1 = (u2.cos() * lambda.sin()).atan2(u1.cos() * u2.sin() - u1.sin() * u2.cos() * lambda.cos());
        let alpha2 = (u1.cos() * lambda.sin()).atan2(-u1.sin() * u2.cos() + u1.cos() * u2.sin() * lambda.cos());

        let up2 = (c2_alpha * (ae.powf(2.0) - be.powf(2.0))) / be.powf(2.0);
        let a = 1.0 + (up2 / 16384.0) * (4096.0 + up2 * (-768.0 + up2 * (320.0 - 175.0 * up2)));
        let b = (up2 / 1024.0) * (256.0 + up2 * (-128.0 + up2 * (74.0 - 47.0 * up2)));

        let d_sigma = b
            * s_sigma
            * (c2_sigma_m
                + 0.25
                    * b
                    * (c_sigma * (-1.0 + 2.0 * c2_sigma_m.powf(2.0))
                        - (1.0 / 6.0)
                            * b
                            * c2_sigma_m
                            * (-3.0 + 4.0 * s_sigma.powf(2.0))
                            * (-3.0 + 4.0 * c2_sigma_m.powf(2.0))));
        let s = be * a * (sigma - d_sigma);

        match opt_result {
            "PtoQ" => MF.modulo(180.0 + MF.deg(alpha2), 360.0),
            "QtoP" => MF.modulo(MF.deg(alpha1), 360.0),
            _ => s,
        }
    }

    /// Vincenty inverse WGS84 dari titik 1 (lat1, lon1) ke titik 2 (lat2, lon2). Nilai identik dengan
    /// `_vincentyLokasi1` aplikasi (opsi `"Dist"`, `"QtoP"`, `"PtoQ"`).
    pub fn vincenty_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> VincentyResult {
        let jarak_meter = Self::vincenty_lokasi1(lon2, lat2, lat1, lon1, "Dist");
        VincentyResult {
            jarak_meter,
            jarak_km: jarak_meter / 1000.0,
            azimut_awal: Self::vincenty_lokasi1(lon2, lat2, lat1, lon1, "QtoP"),
            azimut_balik: Self::vincenty_lokasi1(lon2, lat2, lat1, lon1, "PtoQ"),
        }
    }

    /// Jarak lokasi 1 → lokasi 2 dalam km (`_hitungKm`); `None` bila hasil NaN/∞ (mis. titik antipodal tak
    /// konvergen).
    pub fn hitung_jarak_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> Option<f64> {
        let meter = Self::vincenty_lokasi1(lon2, lat2, lat1, lon1, "Dist");
        if !meter.is_finite() {
            return None;
        }
        Some(meter / 1000.0)
    }

    /// Baca koordinat dari teks (`_parseKoordinat`): format DMS (`6° 58′ 15.87″ LS | 107° 31′ 2.77″ BT`, juga
    /// N/S/E/W) atau desimal (`-6.971087, 107.517437`). Hasil `[lintang, bujur]` atau `None`. Rentang tidak
    /// divalidasi (aplikasi memeriksa |lat| ≤ 90, |lon| ≤ 180 terpisah).
    pub fn parse_koordinat(teks: &str) -> Option<[f64; 2]> {
        let dms = vincenty_cari_dms(teks);

        if dms.len() >= 2 {
            let mut lat: Option<f64> = None;
            let mut lon: Option<f64> = None;
            for m in &dms {
                let d = parse_float(m.derajat);
                let mn = m.menit.map_or(0.0, parse_float);
                let sc = m.detik.map_or(0.0, parse_float);
                let h = m.arah.to_ascii_uppercase();
                let mut v = d + mn / 60.0 + sc / 3600.0;
                if h == "S" || h == "LS" || h == "W" || h == "BB" {
                    v = -v;
                }
                let is_lat = h == "N" || h == "S" || h == "LU" || h == "LS";
                if is_lat && lat.is_none() {
                    lat = Some(v);
                } else if !is_lat && lon.is_none() {
                    lon = Some(v);
                }
            }
            if let (Some(lat), Some(lon)) = (lat, lon) {
                return Some([lat, lon]);
            }
        }

        let angka: Vec<f64> = vincenty_cari_angka(teks).into_iter().map(parse_float).collect();
        if angka.len() < 2 {
            return None;
        }
        Some([angka[0], angka[1]])
    }
}

/// Satu cocokan pola DMS.
struct VincentyDms<'a> {
    derajat: &'a str,
    menit: Option<&'a str>,
    detik: Option<&'a str>,
    arah: &'a str,
}

/// Panjang (byte) bilangan `[0-9]+(?:\.[0-9]+)?` di `s[p..]` (0 bila tidak ada). Bagian desimal hanya diambil bila
/// diikuti digit; versi tanpa desimal tidak pernah membuat pola DMS cocok (sisa "." bukan spasi/simbol), jadi
/// pencocokan serakah ini setara dengan backtracking regex.
fn vincenty_num_len(s: &str, p: usize) -> usize {
    let b = s.as_bytes();
    let mut i = p;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == p {
        return 0;
    }
    if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    i - p
}

/// Bagian opsional `num \s* [simbol] \s*` mulai `p`: (bilangan, posisi setelahnya) bila cocok.
fn vincenty_bagian<'a>(s: &'a str, p: usize, simbol: &[char]) -> Option<(&'a str, usize)> {
    let n = vincenty_num_len(s, p);
    if n == 0 {
        return None;
    }
    let q = p + n + extras_ws_len(s, p + n);
    let c = s[q..].chars().next()?;
    if !simbol.contains(&c) {
        return None;
    }
    let r = q + c.len_utf8();
    Some((&s[p..p + n], r + extras_ws_len(s, r)))
}

/// Coba cocokkan pola DMS tepat di `p` (semantik leftmost-first RE2/JS): bilangan `°` [menit `'′`] [detik `"″`]
/// arah (LU|LS|BT|BB|N|S|E|W, tanpa membedakan huruf besar/kecil ASCII). Bagian opsional dicoba "ada" dulu.
fn vincenty_dms_at(s: &str, p: usize) -> Option<(VincentyDms<'_>, usize)> {
    let n = vincenty_num_len(s, p);
    if n == 0 {
        return None;
    }
    let q = p + n + extras_ws_len(s, p + n);
    if !s[q..].starts_with('°') {
        return None;
    }
    let q = q + '°'.len_utf8();
    let q = q + extras_ws_len(s, q);

    for menit in vincenty_opsi(vincenty_bagian(s, q, &['\'', '′'])) {
        let q2 = menit.map_or(q, |(_, e)| e);
        for detik in vincenty_opsi(vincenty_bagian(s, q2, &['"', '″'])) {
            let q3 = detik.map_or(q2, |(_, e)| e);
            if let Some(w) = VINCENTY_ARAH.iter().find(|w| extras_ci_word_at(s, q3, w)) {
                let akhir = q3 + w.len();
                return Some((
                    VincentyDms {
                        derajat: &s[p..p + n],
                        menit: menit.map(|(m, _)| m),
                        detik: detik.map(|(d, _)| d),
                        arah: &s[q3..akhir],
                    },
                    akhir,
                ));
            }
        }
    }
    None
}

/// Urutan percobaan grup opsional serakah `(...)?`: "ada" (bila cocok) lalu "tidak ada".
fn vincenty_opsi<T: Copy>(cocok: Option<T>) -> Vec<Option<T>> {
    let mut v = Vec::with_capacity(2);
    if cocok.is_some() {
        v.push(cocok);
    }
    v.push(None);
    v
}

/// `FindAll` pola DMS (tidak tumpang tindih, kiri ke kanan).
fn vincenty_cari_dms(s: &str) -> Vec<VincentyDms<'_>> {
    let mut out = Vec::new();
    let mut p = 0;
    while p < s.len() {
        if let Some((m, akhir)) = vincenty_dms_at(s, p) {
            out.push(m);
            p = akhir;
            continue;
        }
        p += s[p..].chars().next().map_or(1, char::len_utf8);
    }
    out
}

/// `FindAll` pola `-?[0-9]+(?:\.[0-9]+)?`.
fn vincenty_cari_angka(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut p = 0;
    while p < s.len() {
        let mulai_angka = if b[p] == b'-' { p + 1 } else { p };
        let n = vincenty_num_len(s, mulai_angka);
        if n > 0 {
            out.push(&s[p..mulai_angka + n]);
            p = mulai_angka + n;
            continue;
        }
        p += s[p..].chars().next().map_or(1, char::len_utf8);
    }
    out
}
