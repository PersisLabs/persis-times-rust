use crate::{DynamicalTime, JulianDay, SunFunction, SunResult};

const JULIAN_DAY: JulianDay = JulianDay;
const DYNAMICAL_TIME: DynamicalTime = DynamicalTime;

/// Port `SunService` (persis_times/lib/src/service/sun_service.dart): ephemeris Matahari.
///
/// `Default` siap dipakai. Menyimpan [`SunFunction`] bercache (cache disimpan per nilai), jadi
/// [`calculate`](SunService::calculate) memakai `&mut self`.
#[derive(Debug, Default, Clone)]
pub struct SunService {
    sun_data: SunFunction,
}

impl SunService {
    /// Ephemeris Matahari pada waktu lokal tertentu.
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
    ) -> SunResult {
        let jam_des = f64::from(jam) + f64::from(menit) / 60.0 + f64::from(detik) / 3600.0;

        let jd = JULIAN_DAY.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), jam_des, tm_zn);
        let dt = delta_t_override.unwrap_or_else(|| DYNAMICAL_TIME.delta_t(jd));
        let s = &mut self.sun_data;

        // Urutan evaluasi mengikuti TS (equationOfTime terakhir); urutan field struct mengikuti interface.
        let geo_longitude_true = s.sun_geocentric_longitude(jd, dt, "True");
        let geo_longitude_apparent = s.sun_geocentric_longitude(jd, dt, "Appa");
        let geo_latitude_true = s.sun_geocentric_latitude(jd, dt);
        // CATATAN: Dart mengisi lintang apparent dengan nilai yang sama dengan lintang true.
        let geo_latitude_apparent = s.sun_geocentric_latitude(jd, dt);
        let geo_distance_km = s.sun_geocentric_distance(jd, dt, "KM");
        let geo_distance_au = s.sun_geocentric_distance(jd, dt, "AU");
        let geo_distance_er = s.sun_geocentric_distance(jd, dt, "ER");
        let geo_right_ascension_apparent = s.sun_geocentric_right_ascension(jd, dt);
        let geo_declination_apparent = s.sun_geocentric_declination(jd, dt);
        let geo_greenwich_hour_angle_apparent = s.sun_geocentric_greenwich_hour_angle(jd, dt);
        let geo_local_hour_angle_apparent = s.sun_geocentric_local_hour_angle(jd, dt, g_lon);
        let geo_azimuth_apparent = s.sun_geocentric_azimuth(jd, dt, g_lon, g_lat);
        let geo_altitude_apparent = s.sun_geocentric_altitude(jd, dt, g_lon, g_lat);
        let geo_horizontal_parallax = s.sun_equatorial_horizontal_parallax(jd, dt);
        let geo_semidiameter = s.sun_geocentric_semidiameter(jd, dt);

        // ── TOPOSENTRIK ──
        let topo_longitude_apparent = s.sun_topocentric_longitude(jd, dt, g_lon, g_lat, elev);
        let topo_latitude_apparent = s.sun_topocentric_latitude(jd, dt, g_lon, g_lat, elev);
        let topo_right_ascension_apparent = s.sun_topocentric_right_ascension(jd, dt, g_lon, g_lat, elev);
        let topo_declination_apparent = s.sun_topocentric_declination(jd, dt, g_lon, g_lat, elev);
        let topo_greenwich_hour_angle_apparent = s.sun_topocentric_greenwich_hour_angle(jd, dt, g_lon, g_lat, elev);
        let topo_local_hour_angle_apparent = s.sun_topocentric_local_hour_angel(jd, dt, g_lon, g_lat, elev);
        let topo_semidiameter_apparent = s.sun_topocentric_semidiameter(jd, dt, g_lon, g_lat, elev);
        let topo_azimuth_apparent = s.sun_topocentric_azimuth(jd, dt, g_lon, g_lat, elev);

        // Tanpa atmosfer
        let topo_altitude_upper_airless = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htu");
        let topo_altitude_center_airless = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htc");
        let topo_altitude_lower_airless = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htl");

        // Apparent
        let topo_altitude_upper_apparent = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htau");
        let topo_altitude_center_apparent = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htac");
        let topo_altitude_lower_apparent = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htal");

        // Observed
        let topo_altitude_upper_observed = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htou");
        let topo_altitude_center_observed = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htoc");
        let topo_altitude_lower_observed = s.sun_topocentric_altitude(jd, dt, g_lon, g_lat, elev, pres, temp, "htol");

        let equation_of_time = s.equation_of_time(jd, dt);

        SunResult {
            jd,
            delta_t: dt,
            geo_longitude_true,
            geo_longitude_apparent,
            geo_latitude_true,
            geo_latitude_apparent,
            geo_distance_km,
            geo_distance_au,
            geo_distance_er,
            geo_right_ascension_apparent,
            geo_declination_apparent,
            geo_greenwich_hour_angle_apparent,
            geo_local_hour_angle_apparent,
            geo_azimuth_apparent,
            geo_altitude_apparent,
            geo_horizontal_parallax,
            geo_semidiameter,
            equation_of_time,
            topo_longitude_apparent,
            topo_latitude_apparent,
            topo_right_ascension_apparent,
            topo_declination_apparent,
            topo_greenwich_hour_angle_apparent,
            topo_local_hour_angle_apparent,
            topo_semidiameter_apparent,
            topo_azimuth_apparent,
            topo_altitude_upper_airless,
            topo_altitude_center_airless,
            topo_altitude_lower_airless,
            topo_altitude_upper_apparent,
            topo_altitude_center_apparent,
            topo_altitude_lower_apparent,
            topo_altitude_upper_observed,
            topo_altitude_center_observed,
            topo_altitude_lower_observed,
        }
    }
}
