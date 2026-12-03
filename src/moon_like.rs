use crate::{MoonCalculator, MoonFunction};

/// Port interface `MoonLike` (extras/visibility-engine.ts): kontrak minimum objek Bulan yang dipakai
/// [`VisibilityEngine`](crate::VisibilityEngine). Diimplementasikan oleh [`MoonCalculator`] (Meeus) dan
/// [`MoonFunction`] (ELPMPP02). Implementasinya bercache, jadi method memakai `&mut self`.
pub trait MoonLike: std::fmt::Debug {
    /// Tinggi toposentris (derajat); `opt` sama dengan method aslinya (`"htc"`, `"htoc"`, ...).
    #[allow(clippy::too_many_arguments)]
    fn moon_topocentric_altitude(
        &mut self,
        jd: f64,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        opt: &str,
    ) -> f64;
    /// Tinggi geosentris (derajat).
    fn moon_geocentric_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64;
    /// Azimut toposentris (derajat).
    fn moon_topocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64;
    /// Elongasi geosentris Bulan–Matahari (derajat).
    fn moon_sun_geocentric_elongation(&mut self, jd: f64, delta_t: f64) -> f64;
    /// Elongasi toposentris Bulan–Matahari (derajat).
    fn moon_sun_topocentric_elongation(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64;
    /// Semidiameter toposentris Bulan (derajat).
    fn moon_topocentric_semidiameter(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64;
    /// JD ijtimak toposentris.
    #[allow(clippy::too_many_arguments)]
    fn topocentric_conjunction(
        &mut self,
        hijri_month: i32,
        hijri_year: i32,
        delta_t: f64,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        opt_r: &str,
    ) -> f64;
}

macro_rules! impl_moon_like {
    ($t:ty) => {
        impl MoonLike for $t {
            fn moon_topocentric_altitude(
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
                <$t>::moon_topocentric_altitude(self, jd, delta_t, g_lon, g_lat, elev, pres, temp, opt)
            }
            fn moon_geocentric_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
                <$t>::moon_geocentric_altitude(self, jd, delta_t, g_lon, g_lat)
            }
            fn moon_topocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
                <$t>::moon_topocentric_azimuth(self, jd, delta_t, g_lon, g_lat, elev)
            }
            fn moon_sun_geocentric_elongation(&mut self, jd: f64, delta_t: f64) -> f64 {
                <$t>::moon_sun_geocentric_elongation(self, jd, delta_t)
            }
            fn moon_sun_topocentric_elongation(
                &mut self,
                jd: f64,
                delta_t: f64,
                g_lon: f64,
                g_lat: f64,
                elev: f64,
            ) -> f64 {
                <$t>::moon_sun_topocentric_elongation(self, jd, delta_t, g_lon, g_lat, elev)
            }
            fn moon_topocentric_semidiameter(
                &mut self,
                jd: f64,
                delta_t: f64,
                g_lon: f64,
                g_lat: f64,
                elev: f64,
            ) -> f64 {
                <$t>::moon_topocentric_semidiameter(self, jd, delta_t, g_lon, g_lat, elev)
            }
            fn topocentric_conjunction(
                &mut self,
                hijri_month: i32,
                hijri_year: i32,
                delta_t: f64,
                g_lon: f64,
                g_lat: f64,
                elev: f64,
                opt_r: &str,
            ) -> f64 {
                <$t>::topocentric_conjunction(self, hijri_month, hijri_year, delta_t, g_lon, g_lat, elev, opt_r)
            }
        }
    };
}

impl_moon_like!(MoonCalculator);
impl_moon_like!(MoonFunction);
