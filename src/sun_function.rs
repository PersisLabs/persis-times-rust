use std::sync::LazyLock;

use crate::data_store::{Table, data_table};
use crate::{DynamicalTime, JulianDay, MathFunction, NutationAndObliquity};

const MF: MathFunction = MathFunction;
const JULIAN_DAY: JulianDay = JulianDay;
const NT: NutationAndObliquity = NutationAndObliquity;
const DT: DynamicalTime = DynamicalTime;

/// Posisi Matahari VSOP87D, koreksi FK5, nutasi, aberasi, paralaks, refraksi, dan ghurub (port `SunFunction`
/// Dart).
///
/// Seperti Dart/Go, `SunFunction` menyimpan cache 1-slot (hasil terakhir L, B, R per jde) **per nilai**, sehingga
/// method-nya memakai `&mut self`. `SunFunction::default()` siap dipakai.
///
/// ```
/// use persis_times::SunFunction;
/// let mut sf = SunFunction::default();
/// let dec = sf.sun_geocentric_declination(2451545.0, 64.0);
/// assert!((dec + 23.0).abs() < 0.1);
/// ```
#[derive(Debug, Default, Clone)]
pub struct SunFunction {
    // Cache hanya menyimpan hasil TERAKHIR per method (L, B, R), di-key berdasarkan jde = jd + deltaT/86400.
    cache_jde_l: f64,
    cache_l: Option<f64>,
    cache_jde_b: f64,
    cache_b: Option<f64>,
    cache_jde_r: f64,
    cache_r: Option<f64>,
}

/// Tabel deret VSOP87D (dimuat malas sekali).
struct SunFunctionData {
    l00: &'static Table,
    l01: &'static Table,
    l02: &'static Table,
    l03: &'static Table,
    l04: &'static Table,
    l05: &'static Table,
    b00: &'static Table,
    b01: &'static Table,
    b02: &'static Table,
    b03: &'static Table,
    b04: &'static Table,
    r00: &'static Table,
    r01: &'static Table,
    r02: &'static Table,
    r03: &'static Table,
    r04: &'static Table,
    r05: &'static Table,
}

static SUN_FUNCTION_TABLES: LazyLock<SunFunctionData> = LazyLock::new(|| SunFunctionData {
    l00: data_table("SunDataL00", "vsop87MtL0"),
    l01: data_table("SunDataL01", "vsop87MtL1"),
    l02: data_table("SunDataL02", "vsop87MtL2"),
    l03: data_table("SunDataL03", "vsop87MtL3"),
    l04: data_table("SunDataL04", "vsop87MtL4"),
    l05: data_table("SunDataL05", "vsop87MtL5"),
    b00: data_table("SunDataB00", "vsop87MtB0"),
    b01: data_table("SunDataB01", "vsop87MtB1"),
    b02: data_table("SunDataB02", "vsop87MtB2"),
    b03: data_table("SunDataB03", "vsop87MtB3"),
    b04: data_table("SunDataB04", "vsop87MtB4"),
    r00: data_table("SunDataR00", "vsop87MtR0"),
    r01: data_table("SunDataR01", "vsop87MtR1"),
    r02: data_table("SunDataR02", "vsop87MtR2"),
    r03: data_table("SunDataR03", "vsop87MtR3"),
    r04: data_table("SunDataR04", "vsop87MtR4"),
    r05: data_table("SunDataR05", "vsop87MtR5"),
});

/// Σ A·cos(B + C·τ) untuk `n` suku pertama tabel.
fn vsop_sum(tb: &Table, n: usize, tau: f64) -> f64 {
    let mut sum = 0.0;
    for row in &tb[..n] {
        sum += row[0] * (row[1] + row[2] * tau).cos();
    }
    sum
}

impl SunFunction {
    /// Bujur heliosentrik Bumi (derajat), dengan cache.
    pub fn earth_heliocentric_longitude(&mut self, jd: f64, delta_t: f64) -> f64 {
        let tb = &*SUN_FUNCTION_TABLES;
        let jde = jd + delta_t / 86400.0; // waktu dalam Dynamical Time (TD)

        // ✅ Cek cache dulu
        if let Some(l) = self.cache_l.filter(|_| self.cache_jde_l == jde) {
            return l;
        }

        let t = JULIAN_DAY.jc(jde);
        let tau = JULIAN_DAY.jm(t);

        let l000sum = vsop_sum(tb.l00, 559, tau); // L0 = 559 suku
        let l001sum = vsop_sum(tb.l01, 341, tau); // L1 = 341 suku
        let l002sum = vsop_sum(tb.l02, 142, tau); // L2 = 142 suku
        let l003sum = vsop_sum(tb.l03, 22, tau); // L3 = 22 suku
        let l004sum = vsop_sum(tb.l04, 11, tau); // L4 = 11 suku
        let l005sum = vsop_sum(tb.l05, 5, tau); // L5 = 5 suku

        let l = MF.modulo(
            MF.deg(
                l000sum
                    + l001sum * tau
                    + l002sum * tau.powf(2.0)
                    + l003sum * tau.powf(3.0)
                    + l004sum * tau.powf(4.0)
                    + l005sum * tau.powf(5.0),
            ),
            360.0,
        );

        self.cache_jde_l = jde;
        self.cache_l = Some(l);
        l
    }

    /// Lintang heliosentrik Bumi (derajat), dengan cache.
    pub fn earth_heliocentric_latitude(&mut self, jd: f64, delta_t: f64) -> f64 {
        let tb = &*SUN_FUNCTION_TABLES;
        let jde = jd + delta_t / 86400.0;

        // ✅ Cek cache dulu
        if let Some(b) = self.cache_b.filter(|_| self.cache_jde_b == jde) {
            return b;
        }

        let t = JULIAN_DAY.jc(jde);
        let tau = JULIAN_DAY.jm(t);

        let b00sum = vsop_sum(tb.b00, 184, tau); // B0 = 184 suku
        let b01sum = vsop_sum(tb.b01, 99, tau); // B1 = 99 suku
        let b02sum = vsop_sum(tb.b02, 49, tau); // B2 = 49 suku
        let b03sum = vsop_sum(tb.b03, 11, tau); // B3 = 11 suku
        let b04sum = vsop_sum(tb.b04, 5, tau); // B4 = 5 suku

        let b =
            MF.deg(b00sum + b01sum * tau + b02sum * tau.powf(2.0) + b03sum * tau.powf(3.0) + b04sum * tau.powf(4.0));

        self.cache_jde_b = jde;
        self.cache_b = Some(b);
        b
    }

    /// Radius vektor Bumi (AU), dengan cache.
    pub fn earth_radius_vector(&mut self, jd: f64, delta_t: f64) -> f64 {
        let tb = &*SUN_FUNCTION_TABLES;
        let jde = jd + delta_t / 86400.0;

        // ✅ Cek cache dulu
        if let Some(r) = self.cache_r.filter(|_| self.cache_jde_r == jde) {
            return r;
        }

        let t = JULIAN_DAY.jc(jde);
        let tau = JULIAN_DAY.jm(t);

        let r000sum = vsop_sum(tb.r00, 526, tau); // R0 = 526 suku
        let r001sum = vsop_sum(tb.r01, 292, tau); // R1 = 292 suku
        let r002sum = vsop_sum(tb.r02, 139, tau); // R2 = 139 suku
        let r003sum = vsop_sum(tb.r03, 27, tau); // R3 = 27 suku
        let r004sum = vsop_sum(tb.r04, 10, tau); // R4 = 10 suku
        let r005sum = vsop_sum(tb.r05, 3, tau); // R5 = 3 suku

        let r = r000sum
            + r001sum * tau
            + r002sum * tau.powf(2.0)
            + r003sum * tau.powf(3.0)
            + r004sum * tau.powf(4.0)
            + r005sum * tau.powf(5.0);

        self.cache_jde_r = jde;
        self.cache_r = Some(r);
        r
    }

    /// Bujur geosentrik Matahari (derajat). `optional`: "True" (FK5 tanpa nutasi & aberasi) atau "Appa" (default).
    pub fn sun_geocentric_longitude(&mut self, jd: f64, delta_t: f64, optional: &str) -> f64 {
        let l = self.earth_heliocentric_longitude(jd, delta_t);
        let b = self.earth_heliocentric_latitude(jd, delta_t);
        let theta = MF.modulo(l + 180.0, 360.0);
        let beta = -b;

        let jde = jd + delta_t / 86400.0;
        let t = JULIAN_DAY.jc(jde);

        let lmbd_p = MF.modulo(theta - 1.397 * t - 0.00031 * t * t, 360.0);
        let dlt_th = (-0.09033 + 0.03916 * (MF.rad(lmbd_p).cos() + MF.rad(lmbd_p).sin()) * MF.rad(beta).tan()) / 3600.0;
        let thta_fk5 = theta + dlt_th;

        let dlt_psi = NT.nutation_in_longitude(jd, delta_t);
        let aberr = self.sun_aberration(jd, delta_t) / 3600.0;
        let lambd = MF.modulo(thta_fk5 + dlt_psi + aberr, 360.0);

        match optional {
            "True" => thta_fk5,
            _ => lambd,
        }
    }

    /// Lintang geosentrik Matahari (FK5, derajat).
    pub fn sun_geocentric_latitude(&mut self, jd: f64, delta_t: f64) -> f64 {
        let l = self.earth_heliocentric_longitude(jd, delta_t);
        let b = self.earth_heliocentric_latitude(jd, delta_t);
        let theta = MF.modulo(l + 180.0, 360.0);
        let beta = -b;

        let jde = jd + delta_t / 86400.0;
        let t = JULIAN_DAY.jce(jde);

        let lambd_p = theta - 1.397 * t - 0.00031 * t * t;
        let dlt_bta = (0.03916 * (MF.rad(lambd_p).cos() - MF.rad(lambd_p).sin())) / 3600.0;

        beta + dlt_bta
    }

    /// Jarak geosentrik Matahari. `opt`: "AU" (default), "KM", "ER".
    pub fn sun_geocentric_distance(&mut self, jd: f64, delta_t: f64, opt: &str) -> f64 {
        let r = self.earth_radius_vector(jd, delta_t);
        let r_au = r;
        let r_km = r * 149597870.7;
        let r_er = r * 149597870.7 / 6371.0;

        match opt {
            "KM" => r_km,
            "ER" => r_er,
            _ => r_au,
        }
    }

    /// Aberasi Matahari (detik busur).
    pub fn sun_aberration(&mut self, jd: f64, delta_t: f64) -> f64 {
        let jde = jd + delta_t / 86400.0;
        let t = JULIAN_DAY.jc(jde);
        let tau = JULIAN_DAY.jm(t);

        // dL (Δλ) dari VSOP87D, satuan detik busur
        let d_l = 3548.330
            + 118.568 * MF.rad(87.5287 + 359993.7286 * tau).sin()
            + 2.476 * MF.rad(85.0561 + 719987.4571 * tau).sin()
            + 1.376 * MF.rad(27.8502 + 4452671.1152 * tau).sin()
            + 0.119 * MF.rad(73.1375 + 450368.8564 * tau).sin()
            + 0.114 * MF.rad(337.2264 + 329644.6718 * tau).sin()
            + 0.086 * MF.rad(222.5400 + 659289.3436 * tau).sin()
            + 0.078 * MF.rad(162.8136 + 9224659.7915 * tau).sin()
            + 0.054 * MF.rad(82.5823 + 1079981.1857 * tau).sin()
            + 0.052 * MF.rad(171.5189 + 225184.4282 * tau).sin()
            + 0.034 * MF.rad(30.3214 + 4092677.3866 * tau).sin()
            + 0.033 * MF.rad(119.8105 + 337181.4711 * tau).sin()
            + 0.023 * MF.rad(247.5418 + 299295.6151 * tau).sin()
            + 0.023 * MF.rad(325.1526 + 315559.5560 * tau).sin()
            + 0.021 * MF.rad(155.1241 + 675553.2846 * tau).sin()
            + 7.311 * tau * MF.rad(333.4515 + 359993.7286 * tau).sin()
            + 0.305 * tau * MF.rad(330.9814 + 719987.4571 * tau).sin()
            + 0.010 * tau * MF.rad(328.5170 + 1079981.1857 * tau).sin()
            + 0.309 * tau * tau * MF.rad(241.4518 + 359993.7286 * tau).sin()
            + 0.021 * tau * tau * MF.rad(205.0482 + 719987.4571 * tau).sin()
            + 0.004 * tau * tau * MF.rad(297.8610 + 4452671.1152 * tau).sin()
            + 0.010 * tau * tau * tau * MF.rad(154.7066 + 359993.7286 * tau).sin();

        // jarak Matahari (AU)
        let r = self.sun_geocentric_distance(jd, delta_t, "AU");

        // hasil dalam detik busur (bagi 3600 untuk derajat)
        -0.005775518 * r * d_l
    }

    /// Asensiorekta geosentrik Matahari (FK5, derajat).
    pub fn sun_geocentric_right_ascension(&mut self, jd: f64, delta_t: f64) -> f64 {
        let lambda = self.sun_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.sun_geocentric_latitude(jd, delta_t);
        let epsilon = NT.true_obliquity_of_ecliptic(jd, delta_t);

        MF.modulo(
            MF.deg(
                (MF.rad(lambda).sin() * MF.rad(epsilon).cos() - MF.rad(beta).tan() * MF.rad(epsilon).sin())
                    .atan2(MF.rad(lambda).cos()),
            ),
            360.0,
        )
    }

    /// Deklinasi geosentrik Matahari (FK5, derajat).
    pub fn sun_geocentric_declination(&mut self, jd: f64, delta_t: f64) -> f64 {
        let lambda = self.sun_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.sun_geocentric_latitude(jd, delta_t);
        let epsilon = NT.true_obliquity_of_ecliptic(jd, delta_t);

        MF.deg(
            (MF.rad(beta).sin() * MF.rad(epsilon).cos()
                + MF.rad(beta).cos() * MF.rad(epsilon).sin() * MF.rad(lambda).sin())
            .asin(),
        )
    }

    /// Waktu sideris rata-rata Greenwich (derajat).
    pub fn greenwich_mean_siderial_time(&self, jd: f64) -> f64 {
        let t = JULIAN_DAY.jc(jd);
        MF.modulo(
            280.46061837 + 360.98564736629 * (jd - 2451545.0) + 0.000387933 * t.powf(2.0) - (t.powf(3.0) / 38710000.0),
            360.0,
        )
    }

    /// Waktu sideris semu Greenwich (derajat).
    pub fn greenwich_apparent_siderial_time(&self, jd: f64, delta_t: f64) -> f64 {
        let gmst = self.greenwich_mean_siderial_time(jd);
        let d_psi = NT.nutation_in_longitude(jd, delta_t);
        let eps = NT.true_obliquity_of_ecliptic(jd, delta_t);
        MF.modulo(gmst + d_psi * MF.rad(eps).cos(), 360.0)
    }

    /// Waktu sideris semu lokal (derajat).
    pub fn local_apparent_siderial_time(&self, jd: f64, delta_t: f64, g_lon: f64) -> f64 {
        let gast = self.greenwich_apparent_siderial_time(jd, delta_t);
        MF.modulo(gast + g_lon, 360.0)
    }

    /// Sudut jam Greenwich geosentrik Matahari (derajat).
    pub fn sun_geocentric_greenwich_hour_angle(&mut self, jd: f64, delta_t: f64) -> f64 {
        let gast = self.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.sun_geocentric_right_ascension(jd, delta_t);
        MF.modulo(gast - alpha, 360.0)
    }

    /// Sudut jam lokal geosentrik Matahari (derajat).
    pub fn sun_geocentric_local_hour_angle(&mut self, jd: f64, delta_t: f64, g_lon: f64) -> f64 {
        let gast = self.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.sun_geocentric_right_ascension(jd, delta_t);
        MF.modulo(gast + g_lon - alpha, 360.0)
    }

    /// Azimut geosentrik Matahari (derajat dari utara).
    pub fn sun_geocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
        let lha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);
        let dec = self.sun_geocentric_declination(jd, delta_t);
        MF.modulo(
            MF.deg(
                MF.rad(lha)
                    .sin()
                    .atan2(MF.rad(lha).cos() * MF.rad(g_lat).sin() - MF.rad(dec).tan() * MF.rad(g_lat).cos()),
            ) + 180.0,
            360.0,
        )
    }

    /// Tinggi geosentrik Matahari (derajat).
    pub fn sun_geocentric_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
        let lha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);
        let dec = self.sun_geocentric_declination(jd, delta_t);
        MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(dec).sin() + MF.rad(g_lat).cos() * MF.rad(dec).cos() * MF.rad(lha).cos())
                .asin(),
        )
    }

    /// Semidiameter geosentrik Matahari (derajat).
    pub fn sun_geocentric_semidiameter(&mut self, jd: f64, delta_t: f64) -> f64 {
        let r = self.earth_radius_vector(jd, delta_t);
        let s0 = 15.0 + 59.63 / 60.0; // 15'59.63" dalam menit
        (s0 / r) / 60.0 // hasil dalam derajat
    }

    /// Paralaks horizontal ekuatorial Matahari (derajat).
    pub fn sun_equatorial_horizontal_parallax(&mut self, jd: f64, delta_t: f64) -> f64 {
        let er = self.earth_radius_vector(jd, delta_t);
        8.794 / (er * 3600.0) // hasil dalam derajat
    }

    /// Suku u (radian) untuk koreksi paralaks.
    pub fn term_u(&self, g_lat: f64) -> f64 {
        (0.99664719 * MF.rad(g_lat).tan()).atan()
    }

    /// Suku ρ·cos φ' untuk koreksi paralaks; `elev` dalam meter.
    pub fn term_x(&self, g_lat: f64, elev: f64) -> f64 {
        let u = self.term_u(g_lat);
        u.cos() + (elev / 6378140.0) * MF.rad(g_lat).cos()
    }

    /// Suku ρ·sin φ' untuk koreksi paralaks; `elev` dalam meter.
    pub fn term_y(&self, g_lat: f64, elev: f64) -> f64 {
        let u = self.term_u(g_lat);
        0.99664719 * u.sin() + (elev / 6378140.0) * MF.rad(g_lat).sin()
    }

    /// Suku N untuk koordinat ekliptika toposentrik.
    pub fn term_n(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lambda = self.sun_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.sun_geocentric_latitude(jd, delta_t);
        let theta = self.local_apparent_siderial_time(jd, delta_t, g_lon);
        let x = self.term_x(g_lat, elev);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        MF.rad(lambda).cos() * MF.rad(beta).cos() - x * MF.rad(phi).sin() * MF.rad(theta).cos()
    }

    /// Paralaks dalam asensiorekta Matahari (derajat).
    pub fn parallax_in_the_sun_right_ascension(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let x = self.term_x(g_lat, elev);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        let ha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);
        let dec = self.sun_geocentric_declination(jd, delta_t);
        MF.deg(
            (-x * MF.rad(phi).sin() * MF.rad(ha).sin())
                .atan2(MF.rad(dec).cos() - x * MF.rad(phi).sin() * MF.rad(ha).cos()),
        )
    }

    /// Paralaks dalam tinggi Matahari (derajat).
    pub fn parallax_in_the_sun_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let h = self.sun_geocentric_altitude(jd, delta_t, g_lon, g_lat);
        let y = self.term_y(g_lat, elev);
        let x = self.term_x(g_lat, elev);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        // CATATAN: Dart memakai `math.sin` (bukan `asin` seperti versi Bulan); dipertahankan demi paritas.
        MF.deg(((y * y + x * x).sqrt() * MF.rad(phi).sin() * MF.rad(h).cos()).sin())
    }

    /// Refraksi atmosfer (derajat) dari tinggi tanpa atmosfer (Sæmundsson). `pressure` mbar, `temperature` °C.
    pub fn atmospheric_refraction_from_airless_altitude(
        &self,
        airless_altitude: f64,
        pressure: f64,
        temperature: f64,
    ) -> f64 {
        let h = airless_altitude;
        let p = pressure;
        let t = temperature;
        (1.02 / MF.rad(h + 10.3 / (h + 5.11)).tan() * p / 1010.0 * 283.0 / (273.0 + t) + 0.0019279204034639303) / 60.0
    }

    /// Bujur toposentrik Matahari (derajat).
    pub fn sun_topocentric_longitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lambda = self.sun_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.sun_geocentric_latitude(jd, delta_t);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        let theta = self.local_apparent_siderial_time(jd, delta_t, g_lon);
        let eps = NT.true_obliquity_of_ecliptic(jd, delta_t);
        let x = self.term_x(g_lat, elev);
        let y = self.term_y(g_lat, elev);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg(
                (MF.rad(lambda).sin() * MF.rad(beta).cos()
                    - MF.rad(phi).sin() * (y * MF.rad(eps).sin() + x * MF.rad(eps).cos() * MF.rad(theta).sin()))
                .atan2(n),
            ),
            360.0,
        )
    }

    /// Lintang toposentrik Matahari (derajat).
    pub fn sun_topocentric_latitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd_p = self.sun_topocentric_longitude(jd, delta_t, g_lon, g_lat, elev);
        let beta = self.sun_geocentric_latitude(jd, delta_t);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        let theta = self.local_apparent_siderial_time(jd, delta_t, g_lon);
        let eps = NT.true_obliquity_of_ecliptic(jd, delta_t);
        let x = self.term_x(g_lat, elev);
        let y = self.term_y(g_lat, elev);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.deg(
            (MF.rad(lmbd_p).cos()
                * (MF.rad(beta).sin()
                    - MF.rad(phi).sin() * (y * MF.rad(eps).cos() - x * MF.rad(eps).sin() * MF.rad(theta).sin()))
                / n)
                .atan(),
        )
    }

    /// Asensiorekta toposentrik Matahari (derajat).
    pub fn sun_topocentric_right_ascension(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let alpha = self.sun_geocentric_right_ascension(jd, delta_t);
        let d_alpha = self.parallax_in_the_sun_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        alpha + d_alpha
    }

    /// Deklinasi toposentrik Matahari (derajat).
    pub fn sun_topocentric_declination(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let dec = self.sun_geocentric_declination(jd, delta_t);
        let y = self.term_y(g_lat, elev);
        let x = self.term_x(g_lat, elev);
        let phi = self.sun_equatorial_horizontal_parallax(jd, delta_t);
        let d_alph = self.parallax_in_the_sun_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        let ha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);

        MF.deg(
            ((MF.rad(dec).sin() - y * MF.rad(phi).sin()) * MF.rad(d_alph).cos())
                .atan2(MF.rad(dec).cos() - x * MF.rad(phi).sin() * MF.rad(ha).cos()),
        )
    }

    /// Sudut jam Greenwich toposentrik Matahari (derajat).
    pub fn sun_topocentric_greenwich_hour_angle(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let gast = self.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.sun_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        MF.modulo(gast - alpha, 360.0)
    }

    /// Sudut jam lokal toposentrik Matahari (derajat). Ejaan "Angel" dipertahankan sesuai Dart.
    pub fn sun_topocentric_local_hour_angel(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let lha = self.sun_geocentric_local_hour_angle(jd, delta_t, g_lon);
        let d_alph = self.parallax_in_the_sun_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        lha - d_alph
    }

    /// Azimut toposentrik Matahari (derajat dari utara).
    pub fn sun_topocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lha_p = self.sun_topocentric_local_hour_angel(jd, delta_t, g_lon, g_lat, elev);
        let dlt_p = self.sun_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg(
                MF.rad(lha_p)
                    .sin()
                    .atan2(MF.rad(lha_p).cos() * MF.rad(g_lat).sin() - MF.rad(dlt_p).tan() * MF.rad(g_lat).cos()),
            ) + 180.0,
            360.0,
        )
    }

    /// Tinggi toposentrik Matahari (derajat). `pres` mbar, `temp` °C.
    ///
    /// `opt`: tanpa atmosfer "htu"/"htc"/"htl" (piringan atas/tengah/bawah), apparent "htau"/"htac"/"htal",
    /// observed "htou"/"htoc"/"htol"; selain itu "htc".
    #[allow(clippy::too_many_arguments)]
    pub fn sun_topocentric_altitude(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        opt: &str,
    ) -> f64 {
        let dec = self.sun_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let lha = self.sun_topocentric_local_hour_angel(jd, delta_t, g_lon, g_lat, elev);
        let dip = 1.75 / 60.0 * elev.sqrt();
        let sdm = self.sun_topocentric_semidiameter(jd, delta_t, g_lon, g_lat, elev);

        // Tinggi tanpa atmosfer (pusat)
        let htc = MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(dec).sin() + MF.rad(g_lat).cos() * MF.rad(dec).cos() * MF.rad(lha).cos())
                .asin(),
        );

        let htu = htc + sdm; // atas
        let htl = htc - sdm; // bawah

        // Refraksi atas, tengah, bawah
        let rhtu = self.atmospheric_refraction_from_airless_altitude(htu, pres, temp);
        let rhtc = self.atmospheric_refraction_from_airless_altitude(htc, pres, temp);
        let rhtl = self.atmospheric_refraction_from_airless_altitude(htl, pres, temp);

        // Tinggi apparent
        let htau = htu + rhtu;
        let htac = htc + rhtc;
        let htal = htl + rhtl;

        // Tinggi observed
        let htou = htau + dip;
        let htoc = htac + dip;
        let htol = htal + dip;

        match opt {
            "htu" => htu,
            "htl" => htl,
            "htau" => htau,
            "htac" => htac,
            "htal" => htal,
            "htou" => htou,
            "htoc" => htoc,
            "htol" => htol,
            _ => htc,
        }
    }

    /// Semidiameter toposentrik Matahari (derajat).
    pub fn sun_topocentric_semidiameter(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd_p = self.sun_topocentric_longitude(jd, delta_t, g_lon, g_lat, elev);
        let beta_p = self.sun_topocentric_latitude(jd, delta_t, g_lon, g_lat, elev);
        let s = self.sun_geocentric_semidiameter(jd, delta_t);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.deg((MF.rad(lmbd_p).cos() * MF.rad(beta_p).cos() * MF.rad(s).sin() / n).asin())
    }

    /// Perata waktu (jam).
    pub fn equation_of_time(&mut self, jd: f64, delta_t: f64) -> f64 {
        let jde = jd + delta_t / 86400.0;
        let t = JULIAN_DAY.jc(jde);
        let tau = JULIAN_DAY.jm(t);

        let alpha = self.sun_geocentric_right_ascension(jd, delta_t);
        let d_psi = NT.nutation_in_longitude(jd, delta_t);
        let epsln = NT.true_obliquity_of_ecliptic(jd, delta_t);

        let lo = MF.modulo(
            280.4664567 + 360007.6982779 * tau + 0.03032028 * tau.powf(2.0) + tau.powf(3.0) / 49931.0
                - tau.powf(4.0) / 15300.0
                - tau.powf(5.0) / 2000000.0,
            360.0,
        );

        let mut e = lo - 0.0057183 - alpha + d_psi * MF.rad(epsln).cos();

        if (e.abs() * 4.0) < 20.0 {
            e /= 15.0;
        } else if (e.abs() * 4.0 >= 20.0) && (e > 0.0) {
            e = e / 15.0 - 24.0;
        } else if (e.abs() * 4.0 >= 20.0) && (e < 0.0) {
            e = e / 15.0 + 24.0;
        } else {
            e /= 15.0;
        }

        e
    }

    /// JD ghurub (terbenam) Matahari pada hari kalender lokal dari `jd_nm`; 0 bila Matahari tidak terbenam.
    /// `g_alt` dalam meter, `tm_zn` zona waktu (jam).
    pub fn jd_ghurub_syams(&mut self, jd_nm: f64, g_lat: f64, g_lon: f64, g_alt: f64, tm_zn: f64) -> f64 {
        // ✅ FIX: Konversi jdNM ke hari kalender lokal
        let cjdn = (jd_nm + 0.5 + tm_zn / 24.0).floor();
        self.ghurub_iter(cjdn, g_lat, g_lon, g_alt, tm_zn)
    }

    /// Seperti [`SunFunction::jd_ghurub_syams`], tetapi hari kalender diambil dari `jd_nm` tanpa zona waktu.
    pub fn jd_ghurub_syams2(&mut self, jd_nm: f64, g_lat: f64, g_lon: f64, g_alt: f64, tm_zn: f64) -> f64 {
        let cjdn = (jd_nm + 0.5 + 0.0 / 24.0).floor();
        self.ghurub_iter(cjdn, g_lat, g_lon, g_alt, tm_zn)
    }

    /// Iterasi bersama `jd_ghurub_syams`/`jd_ghurub_syams2` (badan loop di Dart/Go identik).
    fn ghurub_iter(&mut self, cjdn: f64, g_lat: f64, g_lon: f64, g_alt: f64, tm_zn: f64) -> f64 {
        let mut jd_gs = 0.0;
        let mut j_sun_set = 17.0;

        for _itr in 1..=2 {
            // jdGS tetap dalam UT: LCT - tmZn
            jd_gs = cjdn - 0.5 + (j_sun_set - tm_zn) / 24.0;
            let jd_egs = jd_gs + DT.delta_t(jd_gs) / 86400.0;

            let dlt_s = self.sun_geocentric_declination(jd_egs, 0.0);
            let sd_s = self.sun_geocentric_semidiameter(jd_egs, 0.0);
            let eot = self.equation_of_time(jd_egs, 0.0);

            let rf_s = 34.16 / 60.0;
            let dip = 2.1 * g_alt.sqrt() / 60.0;
            let alt_ts = -(sd_s + rf_s + dip - 0.0024);

            let cosha_s = (MF.rad(alt_ts).sin() - MF.rad(g_lat).sin() * MF.rad(dlt_s).sin())
                / (MF.rad(g_lat).cos() * MF.rad(dlt_s).cos());

            if cosha_s.abs() < 1.0 {
                let ha_s = MF.deg(cosha_s.acos());
                let kwd = g_lon / 15.0 - tm_zn;
                j_sun_set = ha_s / 15.0 + 12.0 - eot - kwd;
                jd_gs = cjdn - 0.5 + (j_sun_set - tm_zn) / 24.0;
            } else {
                jd_gs = 0.0;
            }
        }

        jd_gs
    }
}
