use crate::{SunCalculator, SunFunction};

/// Port interface `SunLike` (extras/visibility-engine.ts): kontrak minimum objek Matahari yang dipakai
/// [`VisibilityEngine`](crate::VisibilityEngine). Diimplementasikan oleh [`SunCalculator`] (Meeus) dan
/// [`SunFunction`] (VSOP87). Implementasinya bercache, jadi method memakai `&mut self`.
pub trait SunLike: std::fmt::Debug {
    /// Deklinasi geosentris (derajat).
    fn sun_geocentric_declination(&mut self, jd: f64, delta_t: f64) -> f64;
    /// Semidiameter geosentris (derajat).
    fn sun_geocentric_semidiameter(&mut self, jd: f64, delta_t: f64) -> f64;
    /// Perata waktu (jam).
    fn equation_of_time(&mut self, jd: f64, delta_t: f64) -> f64;
    /// Tinggi geosentris (derajat).
    fn sun_geocentric_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64;
    /// Azimut toposentris (derajat).
    fn sun_topocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64;
    /// Tinggi toposentris (derajat); `opt` sama dengan method aslinya (`"htc"`, `"htoc"`, ...).
    #[allow(clippy::too_many_arguments)]
    fn sun_topocentric_altitude(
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
}

macro_rules! impl_sun_like {
    ($t:ty) => {
        impl SunLike for $t {
            fn sun_geocentric_declination(&mut self, jd: f64, delta_t: f64) -> f64 {
                <$t>::sun_geocentric_declination(self, jd, delta_t)
            }
            fn sun_geocentric_semidiameter(&mut self, jd: f64, delta_t: f64) -> f64 {
                <$t>::sun_geocentric_semidiameter(self, jd, delta_t)
            }
            fn equation_of_time(&mut self, jd: f64, delta_t: f64) -> f64 {
                <$t>::equation_of_time(self, jd, delta_t)
            }
            fn sun_geocentric_altitude(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64) -> f64 {
                <$t>::sun_geocentric_altitude(self, jd, delta_t, g_lon, g_lat)
            }
            fn sun_topocentric_azimuth(&mut self, jd: f64, delta_t: f64, g_lon: f64, g_lat: f64, elev: f64) -> f64 {
                <$t>::sun_topocentric_azimuth(self, jd, delta_t, g_lon, g_lat, elev)
            }
            fn sun_topocentric_altitude(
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
                <$t>::sun_topocentric_altitude(self, jd, delta_t, g_lon, g_lat, elev, pres, temp, opt)
            }
        }
    };
}

impl_sun_like!(SunCalculator);
impl_sun_like!(SunFunction);
