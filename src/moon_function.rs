use crate::dart::parse_float;
use crate::{
    DynamicalTime, JulianDay, MathFunction, MoonDistance, MoonLatitude, MoonLongitude, NutationAndObliquity,
    SunFunction,
};

const MF: MathFunction = MathFunction;
const NT: NutationAndObliquity = NutationAndObliquity;
const JD: JulianDay = JulianDay;
const DT: DynamicalTime = DynamicalTime;

/// Posisi Bulan geosentrik/toposentrik, fase, iluminasi, ijtimak, dan terbit/transit/terbenam (port
/// `MoonFunction` Dart).
///
/// Menyimpan [`MoonLongitude`], [`MoonLatitude`], [`MoonDistance`], dan [`SunFunction`] yang masing-masing bercache
/// 1-slot **per nilai**, sehingga method-nya memakai `&mut self`. `MoonFunction::default()` siap dipakai.
///
/// ```
/// use persis_times::MoonFunction;
/// let mut mo = MoonFunction::default();
/// let jd = mo.geocentric_conjunction(9, 1447, 69.0, "Ijtima");
/// assert!(jd > 2461000.0);
/// ```
#[derive(Debug, Default, Clone)]
pub struct MoonFunction {
    ml: MoonLongitude,
    mb: MoonLatitude,
    md: MoonDistance,
    sn: SunFunction,
}

impl MoonFunction {
    /// Asensiorekta geosentrik Bulan (derajat).
    pub fn moon_geocentric_right_ascension(&mut self, jd: f64, delta_t: f64) -> f64 {
        let lmbd = self.ml.moon_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.mb.moon_geocentric_latitude(jd, delta_t, "Appa");
        let epsln = NT.true_obliquity_of_ecliptic(jd, delta_t);

        MF.modulo(
            MF.deg(
                (MF.rad(lmbd).sin() * MF.rad(epsln).cos() - MF.rad(beta).tan() * MF.rad(epsln).sin())
                    .atan2(MF.rad(lmbd).cos()),
            ),
            360.0,
        )
    }

    /// Deklinasi geosentrik Bulan (derajat).
    pub fn moon_geocentric_declination(&mut self, jd: f64, delta_t: f64) -> f64 {
        let lmbd = self.ml.moon_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.mb.moon_geocentric_latitude(jd, delta_t, "Appa");
        let epsln = NT.true_obliquity_of_ecliptic(jd, delta_t);

        MF.deg(
            (MF.rad(beta).sin() * MF.rad(epsln).cos() + MF.rad(beta).cos() * MF.rad(epsln).sin() * MF.rad(lmbd).sin())
                .asin(),
        )
    }

    /// Sudut jam Greenwich geosentrik Bulan (derajat).
    pub fn moon_geocentric_greenwich_hour_angle(&mut self, jd: f64, delta_t: f64) -> f64 {
        let gast = self.sn.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.moon_geocentric_right_ascension(jd, delta_t);
        MF.modulo(gast - alpha, 360.0)
    }

    /// Sudut jam lokal geosentrik Bulan (derajat). Ejaan "Angel" dipertahankan sesuai Dart.
    pub fn moon_geocentric_local_hour_angel(&mut self, jd: f64, delta_t: f64, g_lon: f64) -> f64 {
        let gast = self.sn.greenwich_apparent_siderial_time(jd, delta_t);
        let alpha = self.moon_geocentric_right_ascension(jd, delta_t);
        MF.modulo(gast + g_lon - alpha, 360.0)
    }

    /// Azimut geosentrik Bulan (derajat dari utara).
    pub fn moon_geocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
        let lha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);
        let dec = self.moon_geocentric_declination(jd, delta_t);
        MF.modulo(
            MF.deg(
                MF.rad(lha)
                    .sin()
                    .atan2(MF.rad(lha).cos() * MF.rad(g_lat).sin() - MF.rad(dec).tan() * MF.rad(g_lat).cos()),
            ) + 180.0,
            360.0,
        )
    }

    /// Tinggi geosentrik Bulan (derajat).
    pub fn moon_geocentric_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
        let lha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);
        let dec = self.moon_geocentric_declination(jd, delta_t);
        MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(dec).sin() + MF.rad(g_lat).cos() * MF.rad(dec).cos() * MF.rad(lha).cos())
                .asin(),
        )
    }

    /// Paralaks horizontal ekuatorial Bulan (derajat).
    pub fn moon_equatorial_horizontal_parallax(&mut self, jd: f64, delta_t: f64) -> f64 {
        let distance = self.md.moon_geocentric_distance(jd, delta_t, "KM");
        MF.deg((6378.14 / distance).asin())
    }

    /// Semidiameter geosentrik Bulan (derajat).
    pub fn moon_geocentric_semidiameter(&mut self, jd: f64, delta_t: f64) -> f64 {
        let k = 0.272481;
        let pi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        MF.deg((k * MF.rad(pi).sin()).asin())
    }

    /// Elongasi geosentrik Bulan–Matahari (derajat).
    pub fn moon_sun_geocentric_elongation(&mut self, jd: f64, delta_t: f64) -> f64 {
        let delta_sun = self.sn.sun_geocentric_declination(jd, delta_t);
        let alpha_sun = self.sn.sun_geocentric_right_ascension(jd, delta_t);
        let delta_moon = self.moon_geocentric_declination(jd, delta_t);
        let alpha_moon = self.moon_geocentric_right_ascension(jd, delta_t);

        MF.deg(
            (MF.rad(delta_sun).sin() * MF.rad(delta_moon).sin()
                + MF.rad(delta_sun).cos() * MF.rad(delta_moon).cos() * MF.rad(alpha_sun - alpha_moon).cos())
            .acos(),
        )
    }

    /// Sudut fase geosentrik Bulan (derajat).
    pub fn moon_geocentric_phase_angle(&mut self, jd: f64, delta_t: f64) -> f64 {
        let r_sun = self.sn.sun_geocentric_distance(jd, delta_t, "KM");
        let r_moon = self.md.moon_geocentric_distance(jd, delta_t, "KM");
        let d = self.moon_sun_geocentric_elongation(jd, delta_t);
        MF.deg((r_sun * MF.rad(d).sin()).atan2(r_moon - r_sun * MF.rad(d).cos()))
    }

    /// Fraksi iluminasi piringan Bulan geosentrik (persen).
    pub fn moon_geocentric_disk_illuminated_fraction(&mut self, jd: f64, delta_t: f64) -> f64 {
        let r_sun = self.sn.sun_geocentric_distance(jd, delta_t, "KM");
        let r_moon = self.md.moon_geocentric_distance(jd, delta_t, "KM");
        let d = self.moon_sun_geocentric_elongation(jd, delta_t);
        let i = MF.deg((r_sun * MF.rad(d).sin()).atan2(r_moon - r_sun * MF.rad(d).cos()));
        ((1.0 + MF.rad(i).cos()) / 2.0) * 100.0
    }

    /// Sudut posisi tepi terang Bulan geosentrik (derajat).
    pub fn moon_geocentric_bright_limb_angle(&mut self, jd: f64, delta_t: f64) -> f64 {
        let delta_sun = self.sn.sun_geocentric_declination(jd, delta_t);
        let alpha_sun = self.sn.sun_geocentric_right_ascension(jd, delta_t);
        let delta_moon = self.moon_geocentric_declination(jd, delta_t);
        let alpha_moon = self.moon_geocentric_right_ascension(jd, delta_t);

        MF.modulo(
            MF.deg((MF.rad(delta_sun).cos() * MF.rad(alpha_sun - alpha_moon).sin()).atan2(
                MF.rad(delta_sun).sin() * MF.rad(delta_moon).cos()
                    - MF.rad(delta_sun).cos() * MF.rad(delta_moon).sin() * MF.rad(alpha_sun - alpha_moon).cos(),
            )),
            360.0,
        )
    }

    /// Suku N untuk koordinat ekliptika toposentrik Bulan.
    pub fn term_n(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lambda = self.ml.moon_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.mb.moon_geocentric_latitude(jd, delta_t, "Appa");
        let thta = self.sn.local_apparent_siderial_time(jd, delta_t, g_lon);
        let x = self.sn.term_x(g_lat, elev);
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);

        MF.rad(lambda).cos() * MF.rad(beta).cos() - x * MF.rad(phi).sin() * MF.rad(thta).cos()
    }

    /// Paralaks dalam asensiorekta Bulan (derajat).
    pub fn parallax_in_the_moon_right_ascension(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let x = self.sn.term_x(g_lat, elev);
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        let ha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);
        let dec = self.moon_geocentric_declination(jd, delta_t);

        MF.deg(
            (-x * MF.rad(phi).sin() * MF.rad(ha).sin())
                .atan2(MF.rad(dec).cos() - x * MF.rad(phi).sin() * MF.rad(ha).cos()),
        )
    }

    /// Refraksi atmosfer (derajat) dari tinggi semu (Bennett). `pres` mbar, `temp` °C.
    pub fn atmospheric_refraction_from_apparent_altitude(&self, apparent_altitude: f64, pres: f64, temp: f64) -> f64 {
        let h = apparent_altitude;
        let p = pres;
        let t = temp;

        (1.0 / MF.rad(h + 7.31 / (h + 4.4)).tan() * p / 1010.0 * 283.0 / (273.0 + t) + 0.0013515216737560731) / 60.0
    }

    /// Paralaks dalam tinggi Bulan (derajat).
    pub fn parallax_in_the_moon_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let h = self.moon_geocentric_altitude(jd, delta_t, g_lon, g_lat);
        let y = self.sn.term_y(g_lat, elev);
        let x = self.sn.term_x(g_lat, elev);
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);

        MF.deg(((y * y + x * x).sqrt() * MF.rad(phi).sin() * MF.rad(h).cos()).asin())
    }

    /// Bujur toposentrik Bulan (derajat).
    pub fn moon_topocentric_longitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd = self.ml.moon_geocentric_longitude(jd, delta_t, "Appa");
        let beta = self.mb.moon_geocentric_latitude(jd, delta_t, "Appa");
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        let thta = self.sn.local_apparent_siderial_time(jd, delta_t, g_lon);
        let eps = NT.true_obliquity_of_ecliptic(jd, delta_t);
        let x = self.sn.term_x(g_lat, elev);
        let y = self.sn.term_y(g_lat, elev);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg(
                (MF.rad(lmbd).sin() * MF.rad(beta).cos()
                    - MF.rad(phi).sin() * (y * MF.rad(eps).sin() + x * MF.rad(eps).cos() * MF.rad(thta).sin()))
                .atan2(n),
            ),
            360.0,
        )
    }

    /// Lintang toposentrik Bulan (derajat).
    pub fn moon_topocentric_latitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd_p = self.moon_topocentric_longitude(jd, delta_t, g_lon, g_lat, elev);
        let beta = self.mb.moon_geocentric_latitude(jd, delta_t, "Appa");
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        let thta = self.sn.local_apparent_siderial_time(jd, delta_t, g_lon);
        let eps = NT.true_obliquity_of_ecliptic(jd, delta_t);
        let x = self.sn.term_x(g_lat, elev);
        let y = self.sn.term_y(g_lat, elev);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.deg(
            (MF.rad(lmbd_p).cos()
                * (MF.rad(beta).sin()
                    - MF.rad(phi).sin() * (y * MF.rad(eps).cos() - x * MF.rad(eps).sin() * MF.rad(thta).sin()))
                / n)
                .atan(),
        )
    }

    /// Asensiorekta toposentrik Bulan (derajat).
    pub fn moon_topocentric_right_ascension(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let alpha = self.moon_geocentric_right_ascension(jd, delta_t);
        let d_alph = self.parallax_in_the_moon_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        alpha + d_alph
    }

    /// Deklinasi toposentrik Bulan (derajat).
    pub fn moon_topocentric_declination(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let dec = self.moon_geocentric_declination(jd, delta_t);
        let y = self.sn.term_y(g_lat, elev);
        let x = self.sn.term_x(g_lat, elev);
        let phi = self.moon_equatorial_horizontal_parallax(jd, delta_t);
        let d_alph = self.parallax_in_the_moon_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        let ha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);

        MF.deg(
            ((MF.rad(dec).sin() - y * MF.rad(phi).sin()) * MF.rad(d_alph).cos())
                .atan2(MF.rad(dec).cos() - x * MF.rad(phi).sin() * MF.rad(ha).cos()),
        )
    }

    /// Sudut jam Greenwich toposentrik Bulan (derajat).
    pub fn moon_topocentric_greenwich_hour_angle(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let gast = self.sn.greenwich_apparent_siderial_time(jd, delta_t);
        let alph = self.moon_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        MF.modulo(gast - alph, 360.0)
    }

    /// Sudut jam lokal toposentrik Bulan (derajat). Ejaan "Angel" dipertahankan sesuai Dart.
    pub fn moon_topocentric_local_hour_angel(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let lha = self.moon_geocentric_local_hour_angel(jd, delta_t, g_lon);
        let d_alph = self.parallax_in_the_moon_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        lha - d_alph
    }

    /// Semidiameter toposentrik Bulan (derajat).
    pub fn moon_topocentric_semidiameter(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lmbd_p = self.moon_topocentric_longitude(jd, delta_t, g_lon, g_lat, elev);
        let beta_p = self.moon_topocentric_latitude(jd, delta_t, g_lon, g_lat, elev);
        let s = self.moon_geocentric_semidiameter(jd, delta_t);
        let n = self.term_n(jd, delta_t, g_lon, g_lat, elev);

        MF.deg((MF.rad(lmbd_p).cos() * MF.rad(beta_p).cos() * MF.rad(s).sin() / n).asin())
    }

    /// Azimut toposentrik Bulan (derajat dari utara).
    pub fn moon_topocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let lha_p = self.moon_topocentric_local_hour_angel(jd, delta_t, g_lon, g_lat, elev);
        let dlt_p = self.moon_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg(
                MF.rad(lha_p)
                    .sin()
                    .atan2(MF.rad(lha_p).cos() * MF.rad(g_lat).sin() - MF.rad(dlt_p).tan() * MF.rad(g_lat).cos()),
            ) + 180.0,
            360.0,
        )
    }

    /// Tinggi toposentrik Bulan (derajat). `pres` mbar, `temp` °C.
    ///
    /// `opt`: tanpa atmosfer "htu"/"htc"/"htl" (piringan atas/tengah/bawah), apparent "htau"/"htac"/"htal",
    /// observed "htou"/"htoc"/"htol", refraksi "Rhtu"/"Rhtc"/"Rhtl", kerendahan ufuk "Dip"; selain itu "htc".
    #[allow(clippy::too_many_arguments)]
    pub fn moon_topocentric_altitude(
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
        let dec = self.moon_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let l_ha = self.moon_topocentric_local_hour_angel(jd, delta_t, g_lon, g_lat, elev);

        let htc = MF.deg(
            (MF.rad(g_lat).sin() * MF.rad(dec).sin() + MF.rad(g_lat).cos() * MF.rad(dec).cos() * MF.rad(l_ha).cos())
                .asin(),
        );

        let dip = 1.75 / 60.0 * elev.sqrt();
        let sdc = self.moon_topocentric_semidiameter(jd, delta_t, g_lon, g_lat, elev);

        let htu = htc + sdc;
        let htl = htc - sdc;

        let rhtu = self.sn.atmospheric_refraction_from_airless_altitude(htu, pres, temp);
        let rhtc = self.sn.atmospheric_refraction_from_airless_altitude(htc, pres, temp);
        let rhtl = self.sn.atmospheric_refraction_from_airless_altitude(htl, pres, temp);

        let htau = htu + rhtu;
        let htac = htc + rhtc;
        let htal = htl + rhtl;

        let htoc = htac + dip;
        let htou = htau + dip;
        let htol = htal + dip;

        match opt {
            // Tinggi tanpa atmosfer
            "htu" => htu,
            "htl" => htl,
            // Tinggi apparent
            "htau" => htau,
            "htac" => htac,
            "htal" => htal,
            // Tinggi observed
            "htou" => htou,
            "htoc" => htoc,
            "htol" => htol,
            // Refraksi
            "Rhtc" => rhtc,
            "Rhtu" => rhtu,
            "Rhtl" => rhtl,
            // Kerendahan ufuk
            "Dip" => dip,
            _ => htc,
        }
    }

    /// Elongasi toposentrik Bulan–Matahari (derajat).
    pub fn moon_sun_topocentric_elongation(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let dlta_s = self.sn.sun_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let alph_s = self.sn.sun_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        let dlta_m = self.moon_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let alph_m = self.moon_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        MF.deg(
            (MF.rad(dlta_s).sin() * MF.rad(dlta_m).sin()
                + MF.rad(dlta_s).cos() * MF.rad(dlta_m).cos() * MF.rad(alph_s - alph_m).cos())
            .acos(),
        )
    }

    /// Sudut fase toposentrik Bulan (derajat).
    pub fn moon_topocentric_phase_angle(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
        let r_sn = self.sn.sun_geocentric_distance(jd, delta_t, "KM");
        let r_mn = self.md.moon_geocentric_distance(jd, delta_t, "KM");
        let d = self.moon_sun_topocentric_elongation(jd, delta_t, g_lon, g_lat, elev);

        MF.deg((r_sn * MF.rad(d).sin()).atan2(r_mn - r_sn * MF.rad(d).cos()))
    }

    /// Fraksi iluminasi piringan Bulan toposentrik (persen).
    pub fn moon_topocentric_disk_illuminated_fraction(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let r_sn = self.sn.sun_geocentric_distance(jd, delta_t, "KM");
        let r_mn = self.md.moon_geocentric_distance(jd, delta_t, "KM");
        let d = self.moon_sun_topocentric_elongation(jd, delta_t, g_lon, g_lat, elev);

        let i = MF.deg((r_sn * MF.rad(d).sin()).atan2(r_mn - r_sn * MF.rad(d).cos()));
        ((1.0 + MF.rad(i).cos()) / 2.0) * 100.0
    }

    /// Sudut posisi tepi terang Bulan toposentrik (derajat).
    pub fn moon_topocentric_bright_limb_angle(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
    ) -> f64 {
        let dlta_sn = self.sn.sun_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let alph_sn = self.sn.sun_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);
        let dlta_mn = self.moon_topocentric_declination(jd, delta_t, g_lon, g_lat, elev);
        let alph_mn = self.moon_topocentric_right_ascension(jd, delta_t, g_lon, g_lat, elev);

        MF.modulo(
            MF.deg((MF.rad(dlta_sn).cos() * MF.rad(alph_sn - alph_mn).sin()).atan2(
                MF.rad(dlta_sn).sin() * MF.rad(dlta_mn).cos()
                    - MF.rad(dlta_sn).cos() * MF.rad(dlta_mn).sin() * MF.rad(alph_sn - alph_mn).cos(),
            )),
            360.0,
        )
    }

    /// JDE fase Bulan (Meeus bab 49) untuk bulan Hijriah. `moon_phase_kind`: 1 bulan baru, 2 kuartal pertama,
    /// 3 purnama, 4 kuartal akhir (lainnya diperlakukan seperti 1 tanpa koreksi periodik).
    pub fn moon_phases_modified(&self, hijri_month: i32, hijri_year: i32, moon_phase_kind: i32) -> f64 {
        let mut k = f64::from(hijri_month + 12 * hijri_year - 17050);

        let k_ii = match moon_phase_kind {
            2 => 0.25,
            3 => 0.5,
            4 => 0.75,
            _ => 0.0,
        };

        k = MF.floor(k) + k_ii;

        let t = k / 1236.85;
        let t2 = t * t;
        let t3 = t2 * t;
        let t4 = t3 * t;

        let jde_mmp = 2451550.09766 + 29.530588861 * k + 0.00015437 * t2 - 0.00000015 * t3 + 0.00000000073 * t4;

        let e = 1.0 - 0.002516 * t - 0.0000074 * t2;

        let m = 2.5534 + 29.1053567 * k - 0.0000014 * t2 - 0.00000011 * t3;
        let m = MF.rad(MF.modulo(m, 360.0));

        let mp = 201.5643 + 385.81693528 * k + 0.0107582 * t2 + 0.00001238 * t3 - 0.000000058 * t4;
        let mp = MF.rad(MF.modulo(mp, 360.0));

        let f = 160.7108 + 390.67050284 * k - 0.0016118 * t2 - 0.00000227 * t3 + 0.000000011 * t4;
        let f = MF.rad(MF.modulo(f, 360.0));

        let om = 124.7746 - 1.56375588 * k + 0.0020672 * t2 + 0.00000215 * t3;
        let om = MF.rad(MF.modulo(om, 360.0));

        let a1 = MF.rad(MF.modulo(299.77 + 0.107408 * k - 0.009173 * t * t, 360.0));
        let a2 = MF.rad(MF.modulo(251.88 + 0.016321 * k, 360.0));
        let a3 = MF.rad(MF.modulo(251.83 + 26.651886 * k, 360.0));
        let a4 = MF.rad(MF.modulo(349.42 + 36.412478 * k, 360.0));
        let a5 = MF.rad(MF.modulo(84.66 + 18.206239 * k, 360.0));
        let a6 = MF.rad(MF.modulo(141.74 + 53.303771 * k, 360.0));
        let a7 = MF.rad(MF.modulo(207.14 + 2.453732 * k, 360.0));
        let a8 = MF.rad(MF.modulo(154.84 + 7.30686 * k, 360.0));
        let a9 = MF.rad(MF.modulo(34.52 + 27.261239 * k, 360.0));
        let a10 = MF.rad(MF.modulo(207.19 + 0.121824 * k, 360.0));
        let a11 = MF.rad(MF.modulo(291.34 + 1.844379 * k, 360.0));
        let a12 = MF.rad(MF.modulo(161.72 + 24.198154 * k, 360.0));
        let a13 = MF.rad(MF.modulo(239.56 + 25.513099 * k, 360.0));
        let a14 = MF.rad(MF.modulo(331.55 + 3.592518 * k, 360.0));

        let mut jde_corr1 = match moon_phase_kind {
            1 => {
                -0.4072 * mp.sin()
                    + 0.17241 * e * m.sin()
                    + 0.01608 * (2.0 * mp).sin()
                    + 0.01039 * (2.0 * f).sin()
                    + 0.00739 * e * (mp - m).sin()
                    - 0.00514 * e * (mp + m).sin()
                    + 0.00208 * e * e * (2.0 * m).sin()
                    - 0.00111 * (mp - 2.0 * f).sin()
                    - 0.00057 * (mp + 2.0 * f).sin()
                    + 0.00056 * e * (2.0 * mp + m).sin()
                    - 0.00042 * (3.0 * mp).sin()
                    + 0.00042 * e * (m + 2.0 * f).sin()
                    + 0.00038 * e * (m - 2.0 * f).sin()
                    - 0.00024 * e * (2.0 * mp - m).sin()
                    - 0.00017 * om.sin()
                    - 0.00007 * (mp + 2.0 * m).sin()
                    + 0.00004 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00004 * (3.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00003 * (mp + m + 2.0 * f).sin()
                    + 0.00003 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (mp - m - 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin()
                    + 0.00002 * (4.0 * mp).sin()
            }
            3 => {
                -0.40614 * mp.sin()
                    + 0.17302 * e * m.sin()
                    + 0.01614 * (2.0 * mp).sin()
                    + 0.01043 * (2.0 * f).sin()
                    + 0.00734 * e * (mp - m).sin()
                    - 0.00514 * e * (mp + m).sin()
                    + 0.00209 * e * e * (2.0 * m).sin()
                    - 0.00111 * (mp - 2.0 * f).sin()
                    - 0.00057 * (mp + 2.0 * f).sin()
                    + 0.00056 * e * (2.0 * mp + m).sin()
                    - 0.00042 * (3.0 * mp).sin()
                    + 0.00042 * e * (m + 2.0 * f).sin()
                    + 0.00038 * e * (m - 2.0 * f).sin()
                    - 0.00024 * e * (2.0 * mp - m).sin()
                    - 0.00017 * om.sin()
                    - 0.00007 * (mp + 2.0 * m).sin()
                    + 0.00004 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00004 * (3.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00003 * (mp + m + 2.0 * f).sin()
                    + 0.00003 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (mp - m - 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin()
                    + 0.00002 * (4.0 * mp).sin()
            }
            2 | 4 => {
                -0.62801 * mp.sin() + 0.17172 * e * m.sin() - 0.01183 * e * (mp + m).sin()
                    + 0.00862 * (2.0 * mp).sin()
                    + 0.00804 * (2.0 * f).sin()
                    + 0.00454 * e * (mp - m).sin()
                    + 0.00204 * e * e * (2.0 * m).sin()
                    - 0.0018 * (mp - 2.0 * f).sin()
                    - 0.0007 * (mp + 2.0 * f).sin()
                    - 0.0004 * (3.0 * mp).sin()
                    - 0.00034 * e * (2.0 * mp - m).sin()
                    + 0.00032 * e * (m + 2.0 * f).sin()
                    + 0.00032 * e * (m - 2.0 * f).sin()
                    - 0.00028 * e * e * (mp + 2.0 * m).sin()
                    + 0.00027 * e * (2.0 * mp + m).sin()
                    - 0.00017 * om.sin()
                    - 0.00005 * (mp - m - 2.0 * f).sin()
                    + 0.00004 * (2.0 * mp + 2.0 * f).sin()
                    - 0.00004 * (mp + m + 2.0 * f).sin()
                    + 0.00004 * (mp - 2.0 * m).sin()
                    + 0.00003 * (mp + m - 2.0 * f).sin()
                    + 0.00003 * (3.0 * m).sin()
                    + 0.00002 * (2.0 * mp - 2.0 * f).sin()
                    + 0.00002 * (mp - m + 2.0 * f).sin()
                    - 0.00002 * (3.0 * mp + m).sin()
            }
            _ => 0.0,
        };

        // Koreksi tambahan untuk fase kuartal
        if moon_phase_kind == 2 || moon_phase_kind == 4 {
            let w = 0.00306 - 0.00038 * e * m.cos() + 0.00026 * mp.cos() - 0.00002 * (mp - m).cos()
                + 0.00002 * (mp + m).cos()
                + 0.00002 * (2.0 * f).cos();
            if moon_phase_kind == 2 {
                jde_corr1 += w;
            } else {
                jde_corr1 -= w;
            }
        }

        let jde_corr2 = 0.000325 * a1.sin()
            + 0.000165 * a2.sin()
            + 0.000164 * a3.sin()
            + 0.000126 * a4.sin()
            + 0.00011 * a5.sin()
            + 0.000062 * a6.sin()
            + 0.00006 * a7.sin()
            + 0.000056 * a8.sin()
            + 0.000047 * a9.sin()
            + 0.000042 * a10.sin()
            + 0.00004 * a11.sin()
            + 0.000037 * a12.sin()
            + 0.000035 * a13.sin()
            + 0.000023 * a14.sin();

        jde_mmp + jde_corr1 + jde_corr2
    }

    /// JDE gerhana (Meeus bab 54) untuk bulan Hijriah; 0 bila tidak ada gerhana. `eclipse_kind`: 1 gerhana
    /// Matahari (bulan baru, default), 2 gerhana Bulan (purnama).
    pub fn jde_eclipse_modified(&self, hijri_month: i32, hijri_year: i32, eclipse_kind: i32) -> f64 {
        let k = match eclipse_kind {
            2 => (f64::from(hijri_month + 12 * hijri_year) - 17049.5).floor() + 0.5,
            _ => MF.floor(f64::from(hijri_month + 12 * hijri_year) - 17048.5) + 0.0,
        };

        let t = k / 1236.85;
        let t2 = t * t;
        let t3 = t2 * t;
        let t4 = t3 * t;

        let jde_mmp = 2451550.09766 + 29.530588861 * k + 0.00015437 * t2 - 0.000000150 * t3 + 0.00000000073 * t4;

        let e = 1.0 - 0.002516 * t - 0.0000074 * t2;

        let m = 2.5534 + 29.1053567 * k - 0.0000014 * t2 - 0.00000011 * t3;
        let m = MF.rad(MF.modulo(m, 360.0));

        let mp = 201.5643 + 385.81693528 * k + 0.0107582 * t2 + 0.00001238 * t3 - 0.000000058 * t4;
        let mp = MF.rad(MF.modulo(mp, 360.0));

        let f = 160.7108 + 390.67050284 * k - 0.0016118 * t2 - 0.00000227 * t3 + 0.000000011 * t4;
        let f = MF.rad(MF.modulo(f, 360.0));

        let omg = 124.7746 - 1.56375588 * k + 0.0020672 * t2 + 0.00000215 * t3;
        let omg = MF.rad(MF.modulo(omg, 360.0));

        if MF.abs(f.sin()) > 0.36 {
            return 0.0;
        }

        let f1 = MF.deg(f) - 0.02665 * omg.sin();
        let f1 = MF.rad(MF.modulo(f1, 360.0));

        let a1 = 299.77 + 0.107408 * k - 0.009173 * t2;
        let a1 = MF.rad(MF.modulo(a1, 360.0));

        let mut jde_corr = match eclipse_kind {
            2 => -0.4065 * mp.sin() + 0.1727 * e * m.sin(),
            _ => -0.4075 * mp.sin() + 0.1721 * e * m.sin(),
        };

        jde_corr = jde_corr + 0.0161 * (2.0 * mp).sin() - 0.0097 * (2.0 * f1).sin() + 0.0073 * e * (mp - m).sin()
            - 0.0050 * e * (mp + m).sin()
            - 0.0023 * (mp - 2.0 * f1).sin()
            + 0.0021 * e * (2.0 * m).sin()
            + 0.0012 * (mp + 2.0 * f1).sin()
            + 0.0006 * e * (2.0 * mp + m).sin()
            - 0.0004 * (3.0 * mp).sin()
            - 0.0003 * e * (m + 2.0 * f1).sin()
            + 0.0003 * a1.sin()
            - 0.0002 * e * (m - 2.0 * f1).sin()
            - 0.0002 * e * (2.0 * mp - m).sin()
            - 0.0002 * omg.sin();

        jde_mmp + jde_corr
    }

    /// Ijtimak geosentrik. `opt_r`: "Ijtima" (default: JD ijtimak) atau "Bujur" (bujur Matahari saat ijtimak).
    pub fn geocentric_conjunction(&mut self, hijri_month: i32, hijri_year: i32, delta_t: f64, opt_r: &str) -> f64 {
        let mut jd_nm_geo = 0.0;
        let jd_nm = self.moon_phases_modified(hijri_month, hijri_year, 1);

        let x1 = jd_nm - 1.0 / 24.0;
        let x2 = jd_nm;
        let x3 = jd_nm + 1.0 / 24.0;

        let y1 = self.sn.sun_geocentric_longitude(x1, delta_t, "Appa")
            - self.ml.moon_geocentric_longitude(x1, delta_t, "Appa");
        let y2 = self.sn.sun_geocentric_longitude(x2, delta_t, "Appa")
            - self.ml.moon_geocentric_longitude(x2, delta_t, "Appa");
        let y3 = self.sn.sun_geocentric_longitude(x3, delta_t, "Appa")
            - self.ml.moon_geocentric_longitude(x3, delta_t, "Appa");

        let a = y2 - y1;
        let b = y3 - y2;
        let c = b - a;

        let mut n0 = 0.0;

        for _ in 1..=2 {
            n0 = -2.0 * y2 / (a + b + c * n0);
            jd_nm_geo = jd_nm + n0 / 24.0;
        }

        let lon_g = self.sn.sun_geocentric_longitude(jd_nm_geo, delta_t, "Appa");

        match opt_r {
            "Bujur" => lon_g,
            _ => jd_nm_geo,
        }
    }

    /// Ijtimak toposentrik. `opt_r`: "Ijtima" (default: JD ijtimak) atau "Bujur" (bujur toposentrik Matahari).
    #[allow(clippy::too_many_arguments)]
    pub fn topocentric_conjunction(
        &mut self,
        hijri_month: i32,
        hijri_year: i32,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        opt_r: &str,
    ) -> f64 {
        let mut jd_nm_topo = 0.0;
        let jd_nm = self.moon_phases_modified(hijri_month, hijri_year, 1);

        let x1 = jd_nm - 1.0 / 24.0;
        let x2 = jd_nm;
        let x3 = jd_nm + 1.0 / 24.0;

        let y1 = self.sn.sun_topocentric_longitude(x1, delta_t, g_lon, g_lat, elev)
            - self.moon_topocentric_longitude(x1, delta_t, g_lon, g_lat, elev);
        let y2 = self.sn.sun_topocentric_longitude(x2, delta_t, g_lon, g_lat, elev)
            - self.moon_topocentric_longitude(x2, delta_t, g_lon, g_lat, elev);
        let y3 = self.sn.sun_topocentric_longitude(x3, delta_t, g_lon, g_lat, elev)
            - self.moon_topocentric_longitude(x3, delta_t, g_lon, g_lat, elev);

        let a = y2 - y1;
        let b = y3 - y2;
        let c = b - a;

        let mut n0 = 0.0;
        // CATATAN: iterasi tambahan di luar loop (total 4×) — sesuai Dart, berbeda dari geocentricConjunction (2×).
        n0 = -2.0 * y2 / (a + b + c * n0);

        for _ in 1..=3 {
            n0 = -2.0 * y2 / (a + b + c * n0);
            jd_nm_topo = jd_nm + n0 / 24.0;
        }

        let lon_t = self.sn.sun_topocentric_longitude(jd_nm_topo, delta_t, g_lon, g_lat, elev);

        match opt_r {
            "Bujur" => lon_t,
            _ => jd_nm_topo,
        }
    }

    /// Jam (desimal, waktu lokal) transit/terbit/terbenam Bulan pada tanggal Masehi; 0 bila tidak terjadi pada
    /// tanggal itu. `trs_type`: "TRANSIT", "RISE", "SET". `max_itr`: jumlah iterasi koreksi.
    #[allow(clippy::too_many_arguments)]
    pub fn moon_transit_rise_set(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        trs_type: &str,
        max_itr: i32,
    ) -> f64 {
        let mut ttrs = 0.0;

        let mut jd00_ut = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), tm_zn, tm_zn) + -1.0;

        for _d_itr in 1..=3 {
            let jde00_ut = jd00_ut + DT.delta_t(jd00_ut) / 86400.0;
            let alpha_mm1d = self.moon_geocentric_right_ascension(jde00_ut - 1.0, 0.0);
            let alpha_m00d = self.moon_geocentric_right_ascension(jde00_ut - 0.0, 0.0);
            let alpha_mp1d = self.moon_geocentric_right_ascension(jde00_ut + 1.0, 0.0);

            let (delta_mm1d, delta_m00d, delta_mp1d) = if trs_type == "TRANSIT" {
                (0.0, 0.0, 0.0)
            } else {
                (
                    self.moon_geocentric_declination(jde00_ut - 1.0, 0.0),
                    self.moon_geocentric_declination(jde00_ut - 0.0, 0.0),
                    self.moon_geocentric_declination(jde00_ut + 1.0, 0.0),
                )
            };

            let pi = self.moon_equatorial_horizontal_parallax(jde00_ut, 0.0);

            let h0 = -(34.0 / 60.0) + 0.7275 * pi - 0.0353 * elev.sqrt();
            let cos_ha0 = (MF.rad(h0).sin() - MF.rad(g_lat).sin() * MF.rad(delta_m00d).sin())
                / (MF.rad(g_lat).cos() * MF.rad(delta_m00d).cos());

            let ha0 = if cos_ha0.abs() <= 1.0 { MF.deg(cos_ha0.acos()) } else { 0.0 };

            let t = (jde00_ut - 2451545.0) / 36525.0;

            let mut theta0 = (100.46061837) + (36000.770053608 * t) + (0.000387933 * t * t)
                - (t.powf(3.0) / 38710000.0)
                + (NT.nutation_in_longitude(jde00_ut, 0.0)
                    * MF.rad(NT.true_obliquity_of_ecliptic(jde00_ut, 0.0)).cos());

            theta0 = MF.modulo(theta0, 360.0);

            let mut m = (alpha_m00d - g_lon - theta0) / 360.0;

            match trs_type {
                "RISE" => m -= ha0 / 360.0,
                "SET" => m += ha0 / 360.0,
                // "TRANSIT" (Java/Dart: m = m, tanpa efek) dan lainnya.
                _ => {}
            }

            m = MF.modulo(m, 1.0);

            for _itr in 1..=max_itr {
                let mut s_theta0 = theta0 + 360.985647 * m;
                s_theta0 = MF.modulo(s_theta0, 360.0);
                let n_t = m;
                let alpha_m = MF.modulo(
                    alpha_m00d
                        + n_t / 2.0
                            * (MF.modulo(alpha_m00d - alpha_mm1d, 360.0)
                                + MF.modulo(alpha_mp1d - alpha_m00d, 360.0)
                                + n_t
                                    * (MF.modulo(alpha_mp1d - alpha_m00d, 360.0)
                                        - MF.modulo(alpha_m00d - alpha_mm1d, 360.0))),
                    360.0,
                );

                let delta_m = if trs_type == "TRANSIT" {
                    0.0
                } else {
                    delta_m00d
                        + n_t / 2.0
                            * ((delta_m00d - delta_mm1d)
                                + (delta_mp1d - delta_m00d)
                                + n_t * ((delta_mp1d - delta_m00d) - (delta_m00d - delta_mm1d)))
                };

                let mut ha = s_theta0 + g_lon - alpha_m;

                ha = if MF.modulo(ha, 360.0) > 180.0 { MF.modulo(ha, 360.0) - 360.0 } else { MF.modulo(ha, 360.0) };

                let h = MF.deg(
                    (MF.rad(g_lat).sin() * MF.rad(delta_m).sin()
                        + MF.rad(g_lat).cos() * MF.rad(delta_m).cos() * MF.rad(ha).cos())
                    .asin(),
                );

                let dltm = match trs_type {
                    "TRANSIT" => -ha / 360.0,
                    "RISE" | "SET" => {
                        (h - h0) / (360.0 * MF.rad(delta_m).cos() * MF.rad(g_lat).cos() * MF.rad(ha).sin())
                    }
                    // Go: dltm tetap bernilai dari iterasi sebelumnya (awal 0); trs_type tetap sepanjang fungsi,
                    // jadi selalu 0 di sini.
                    _ => 0.0,
                };

                m = MF.modulo(m + dltm, 1.0);
            }

            let jd_trs = jd00_ut + m;
            let jd00_lt = JD.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), 0.0, tm_zn);

            // Dart/Go menghitung jam ini sebelum pemeriksaan rentang lalu mengulanginya di cabang pertama.
            let ttrs_jd = parse_float(&JD.jdkm(jd_trs, tm_zn, "JAMDES"));

            if (jd_trs >= (jd00_lt + 0.0)) && (jd_trs <= (jd00_lt + 1.0)) {
                ttrs = ttrs_jd;
            } else {
                jd00_ut += 1.0;
                ttrs = 0.0;
            }
        }
        ttrs
    }
}
