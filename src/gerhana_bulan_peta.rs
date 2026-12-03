use crate::dart::{dart_mod, is_finite_num};
use crate::{ContactCircle, DynamicalTime, MoonCalculator, SunCalculator, TitikPeta};

const DT: DynamicalTime = DynamicalTime;

/// Port `extras/gerhana-bulan-peta.ts` (`lunar_eclipse_map_service.dart`, aplikasi PERSIS TIMES,
/// lib/pages/gerhana_page/services/) — lingkaran kontak gerhana Bulan pada peta: batas wilayah tempat Bulan berada
/// di atas ufuk pada saat tiap kontak (P1, U1, U2, Mx, U3, U4, P4). Setiap pemanggilan
/// [`GerhanaBulanPeta::contact_circle`] membuat [`MoonCalculator`] sendiri.
///
/// ```
/// use persis_times::GerhanaBulanPeta;
/// let c = GerhanaBulanPeta::generate_spherical_circle(0.0, 0.0, 10.0, 36);
/// assert_eq!(c.len(), 37);
/// assert!((c[0].lat - 10.0).abs() < 1e-9);
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct GerhanaBulanPeta;

impl GerhanaBulanPeta {
    /// Urutan kunci kontak (Java: `K_CONTACT_KEYS`).
    pub const CONTACT_KEYS: [&'static str; 7] = ["p1", "u1", "u2", "mx", "u3", "u4", "p4"];

    /// Lingkaran kecil berpusat (lat_deg, lon_deg) dengan jari-jari sudut `rho_deg`, `steps` + 1 titik (titik pertama =
    /// terakhir). Bujur dinormalkan ke [−180, 180). Default Dart: steps 360.
    pub fn generate_spherical_circle(lat_deg: f64, lon_deg: f64, rho_deg: f64, steps: i32) -> Vec<TitikPeta> {
        let pi = std::f64::consts::PI;
        let lat0 = (lat_deg * pi) / 180.0;
        let lon0 = (lon_deg * pi) / 180.0;
        let rho = (rho_deg * pi) / 180.0;
        let mut pts = Vec::new();

        for i in 0..=steps {
            let bearing = (((f64::from(i) * 360.0) / f64::from(steps)) * pi) / 180.0;
            let lat = (lat0.sin() * rho.cos() + lat0.cos() * rho.sin() * bearing.cos()).asin();
            let lon = lon0 + (bearing.sin() * rho.sin() * lat0.cos()).atan2(rho.cos() - lat0.sin() * lat.sin());
            let mut lon_out = (lon * 180.0) / pi;
            lon_out = dart_mod(lon_out + 540.0, 360.0) - 180.0;
            pts.push(TitikPeta { lat: (lat * 180.0) / pi, lon: lon_out });
        }
        pts
    }

    /// Lingkaran kontak pada JD (UT) `jd_ut`: pusat = titik sub-Bulan, jari-jari = 90° − h0 dengan
    /// h0 = −34′ + 0,7275·HP (tinggi baku Bulan). Memakai [`MoonCalculator`] (Meeus). Default Dart: steps 720.
    pub fn contact_circle(jd_ut: f64, steps: i32) -> Vec<TitikPeta> {
        let mut mc = MoonCalculator::default();
        let delta_t = DT.delta_t(jd_ut);
        let jde = jd_ut + delta_t / 86400.0;

        let ra = mc.moon_geocentric_right_ascension(jde, delta_t);
        let dec = mc.moon_geocentric_declination(jde, delta_t);
        let hp = mc.moon_equatorial_horizontal_parallax(jde, delta_t);
        // CATATAN Rust: Go memakai mc.Sn (SunCalculator milik MoonCalculator); GAST tidak memakai cache, jadi
        // SunCalculator baru memberi nilai yang sama.
        let gast = SunCalculator::default().greenwich_apparent_siderial_time(jde, delta_t);

        let sub_lat = dec;
        let mut sub_lon = ra - gast;
        sub_lon = dart_mod(dart_mod(sub_lon + 180.0, 360.0) + 360.0, 360.0) - 180.0;

        let h0 = -(34.0 / 60.0) + 0.7275 * hp;
        let rho = 90.0 - h0;

        Self::generate_spherical_circle(sub_lat, sub_lon, rho, steps)
    }

    /// Bangun lingkaran untuk semua kontak (`buildContactCircles`). `get_jd_ut(key)` mengembalikan JD (UT) kontak
    /// itu atau `None`/NaN bila tidak ada (mis. U2/U3 pada gerhana sebagian).
    pub fn build_contact_circles(get_jd_ut: impl Fn(&str) -> Option<f64>) -> Vec<ContactCircle> {
        let mut result = Vec::new();
        for key in Self::CONTACT_KEYS {
            let jd_ut = get_jd_ut(key);
            if !is_finite_num(jd_ut) {
                continue;
            }
            let jd_ut = jd_ut.expect("berhingga");
            result.push(ContactCircle { key: key.to_string(), points: Self::contact_circle(jd_ut, 720) });
        }
        result
    }

    /// Pecah polyline di garis 180° (lompatan bujur > 180°) agar tidak ada garis yang melintang peta. `circle`
    /// kosong → panic (Java: `IndexOutOfBoundsException`).
    pub fn split_at_antimeridian(circle: &[TitikPeta]) -> Vec<Vec<TitikPeta>> {
        let mut segments = Vec::new();
        let mut current = vec![circle[0].clone()];
        for i in 1..circle.len() {
            if (circle[i].lon - circle[i - 1].lon).abs() > 180.0 {
                segments.push(std::mem::take(&mut current));
            }
            current.push(circle[i].clone());
        }
        segments.push(current);
        segments
    }
}
