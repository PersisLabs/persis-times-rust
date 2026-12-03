use crate::{DynamicalTime, JulianDay, MoonDistance, MoonFunction, MoonLatitude, MoonLongitude, MoonResult};

const JULIAN_DAY: JulianDay = JulianDay;
const DYNAMICAL_TIME: DynamicalTime = DynamicalTime;

/// Port `MoonService` (persis_times/lib/src/service/moon_service.dart): ephemeris Bulan.
///
/// `Default` siap dipakai. Menyimpan class bercache ([`MoonLongitude`], [`MoonFunction`], ...; cache disimpan per
/// nilai), jadi [`calculate`](MoonService::calculate) memakai `&mut self`.
#[derive(Debug, Default, Clone)]
pub struct MoonService {
    moon_lon: MoonLongitude,
    moon_lat: MoonLatitude,
    moon_dis: MoonDistance,
    moon_data: MoonFunction,
}

impl MoonService {
    /// Ephemeris Bulan pada waktu lokal tertentu.
    ///
    /// `temp` = suhu (°C), `pres` = tekanan udara (mbar), `delta_t_override` = ΔT (detik) pengganti; bila `None`
    /// dihitung dari [`DynamicalTime::delta_t`] (default Dart).
    #[allow(clippy::too_many_arguments)]
    pub fn calculate(
        &mut self,
        tgl_m: i32,
        bln_m: i32,
        thn_m: i32,
        jam: i32,
        menit: i32,
        detik: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        tm_zn: f64,
        temp: f64,
        pres: f64,
        delta_t_override: Option<f64>,
    ) -> MoonResult {
        let jam_des = f64::from(jam) + f64::from(menit) / 60.0 + f64::from(detik) / 3600.0;

        let jd = JULIAN_DAY.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), jam_des, tm_zn);
        let dt = delta_t_override.unwrap_or_else(|| DYNAMICAL_TIME.delta_t(jd));
        let m = &mut self.moon_data;

        let moon_set = m.moon_transit_rise_set(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn, "SET", 2);
        let moon_rise = m.moon_transit_rise_set(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn, "RISE", 2);
        let moon_transit = m.moon_transit_rise_set(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn, "TRANSIT", 2);

        let jd0 = || JULIAN_DAY.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), 0.0, 0.0);

        let moon_rise_jd = (moon_rise != 0.0).then(|| jd0() + (moon_rise - tm_zn) / 24.0);
        let moon_transit_jd = (moon_transit != 0.0).then(|| jd0() + (moon_transit - tm_zn) / 24.0);
        let moon_set_jd = (moon_set != 0.0).then(|| jd0() + (moon_set - tm_zn) / 24.0);

        let ml = &mut self.moon_lon;
        let mb = &mut self.moon_lat;
        let md = &mut self.moon_dis;

        // Urutan evaluasi literal struct kiri-ke-kanan, sama dengan Go dan argumen constructor Java.
        MoonResult {
            jd,
            delta_t: dt,

            // ── GEOSENTRIK ──
            geo_longitude_true: ml.moon_geocentric_longitude(jd, dt, "True"),
            geo_longitude_apparent: ml.moon_geocentric_longitude(jd, dt, "Appa"),
            geo_latitude_true: mb.moon_geocentric_latitude(jd, dt, "True"),
            geo_latitude_apparent: mb.moon_geocentric_latitude(jd, dt, "Appa"),
            geo_distance_km: md.moon_geocentric_distance(jd, dt, "KM"),
            geo_distance_au: md.moon_geocentric_distance(jd, dt, "AU"),
            geo_distance_er: md.moon_geocentric_distance(jd, dt, "ER"),
            geo_right_ascension_apparent: m.moon_geocentric_right_ascension(jd, dt),
            geo_declination_apparent: m.moon_geocentric_declination(jd, dt),
            geo_greenwich_hour_angle_apparent: m.moon_geocentric_greenwich_hour_angle(jd, dt),
            geo_local_hour_angle_apparent: m.moon_geocentric_local_hour_angel(jd, dt, g_lon),
            geo_azimuth_apparent: m.moon_geocentric_azimuth(jd, dt, g_lon, g_lat),
            geo_altitude_apparent: m.moon_geocentric_altitude(jd, dt, g_lon, g_lat),
            geo_horizontal_parallax: m.moon_equatorial_horizontal_parallax(jd, dt),
            geo_semidiameter: m.moon_geocentric_semidiameter(jd, dt),
            geo_phase_angle: m.moon_geocentric_phase_angle(jd, dt),
            geo_illuminated_fraction: m.moon_geocentric_disk_illuminated_fraction(jd, dt),
            geo_bright_limb_angle: m.moon_geocentric_bright_limb_angle(jd, dt),
            geo_sun_elongation: m.moon_sun_geocentric_elongation(jd, dt),

            // ── TOPOSENTRIK ──
            topo_longitude_apparent: m.moon_topocentric_longitude(jd, dt, g_lon, g_lat, elev),
            topo_latitude_apparent: m.moon_topocentric_latitude(jd, dt, g_lon, g_lat, elev),
            topo_right_ascension_apparent: m.moon_topocentric_right_ascension(jd, dt, g_lon, g_lat, elev),
            topo_declination_apparent: m.moon_topocentric_declination(jd, dt, g_lon, g_lat, elev),
            topo_greenwich_hour_angle_apparent: m.moon_topocentric_greenwich_hour_angle(jd, dt, g_lon, g_lat, elev),
            topo_local_hour_angle_apparent: m.moon_topocentric_local_hour_angel(jd, dt, g_lon, g_lat, elev),
            topo_semidiameter_apparent: m.moon_topocentric_semidiameter(jd, dt, g_lon, g_lat, elev),
            topo_phase_angle_apparent: m.moon_topocentric_phase_angle(jd, dt, g_lon, g_lat, elev),
            topo_illuminated_fraction_apparent: m
                .moon_topocentric_disk_illuminated_fraction(jd, dt, g_lon, g_lat, elev),
            topo_bright_limb_angle_apparent: m.moon_topocentric_bright_limb_angle(jd, dt, g_lon, g_lat, elev),
            topo_azimuth_apparent: m.moon_topocentric_azimuth(jd, dt, g_lon, g_lat, elev),

            // Tanpa atmosfer
            topo_altitude_upper_airless: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htu"),
            topo_altitude_center_airless: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htc"),
            topo_altitude_lower_airless: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htl"),

            // Apparent
            topo_altitude_upper_apparent: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htau"),
            topo_altitude_center_apparent: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htac"),
            topo_altitude_lower_apparent: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htal"),

            // Observed
            topo_altitude_upper_observed: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htou"),
            topo_altitude_center_observed: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htoc"),
            topo_altitude_lower_observed: m.moon_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htol"),

            topo_sun_elongation_apparent: m.moon_sun_topocentric_elongation(jd, dt, g_lon, g_lat, elev),

            jd_moon_rise: moon_rise_jd,
            jd_moon_transit: moon_transit_jd,
            jd_moon_set: moon_set_jd,
        }
    }
}
