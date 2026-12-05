use crate::dart::{atoi, parse_float};
use crate::{
    DynamicalTime, HilalData, HisabAwalBulanResult, JulianDay, MathFunction, MoonDataGeo, MoonDataTopo, MoonDistance,
    MoonFunction, MoonLatitude, MoonLongitude, SunDataGeo, SunDataTopo, SunFunction,
};

/// Port `HisabAwalBulanService` Dart (`service/hisab_awal_bulan_service.dart`). Data Matahari/Bulan (geo & topo) saat
/// ghurub setelah ijtimak, serta parameter & kriteria hilal.
///
/// Tanpa state: setiap panggilan [`HisabAwalBulanService::hitung`] membuat objek astronomi sendiri (seperti
/// Java/Dart). `HisabAwalBulanService` (unit struct) siap dipakai.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HisabAwalBulanService;

impl HisabAwalBulanService {
    /// Hisab awal bulan Hijriah `bln_h`/`thn_h` di lokasi pengamat. `tbh_hari`: tambahan hari dari JD ijtimak
    /// sebelum mencari ghurub. `opt_kriteria` tidak dipakai (sama dengan Dart).
    #[allow(clippy::too_many_arguments)]
    pub fn hitung(
        &self,
        bln_h: i32,
        thn_h: i32,
        g_lon: f64,
        g_lat: f64,
        tm_zn: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        tbh_hari: i32,
        opt_kriteria: i32,
    ) -> HisabAwalBulanResult {
        self.hitung_opsi(bln_h, thn_h, g_lon, g_lat, tm_zn, elev, pres, temp, tbh_hari, opt_kriteria, false)
    }

    /// Sama dengan [`hitung`](Self::hitung), dengan opsi koreksi (opt-in).
    ///
    /// `koreksi_true = true`: `moon_geo.longitude_true`/`latitude_true` berisi nilai geometris (tanpa nutasi
    /// Δψ/aberasi), sesuai Meeus bab 47. `false` = identik dengan Dart, yang mengisinya dengan nilai apparent.
    #[allow(clippy::too_many_arguments)]
    pub fn hitung_opsi(
        &self,
        bln_h: i32,
        thn_h: i32,
        g_lon: f64,
        g_lat: f64,
        tm_zn: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        tbh_hari: i32,
        opt_kriteria: i32,
        koreksi_true: bool,
    ) -> HisabAwalBulanResult {
        // CATATAN: parameter opt_kriteria tidak dipakai di Dart (kode awalBulanJD dikomentari).
        let _ = opt_kriteria;
        let mut mo = MoonFunction::default();
        let mut ml = MoonLongitude::default();
        let mut mb = MoonLatitude::default();
        let mut md = MoonDistance::default();
        let mut sn = SunFunction::default();
        let dt = DynamicalTime;
        let jd = JulianDay;
        let mf = MathFunction;

        let geojd_ijtimak = mo.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtima");

        let delta_t = dt.delta_t(geojd_ijtimak.floor() + 0.5);

        let geojd_ijtimak2 = mo.geocentric_conjunction(bln_h, thn_h, delta_t, "Ijtima");

        let topojd_ijtimak = mo.topocentric_conjunction(bln_h, thn_h, delta_t, g_lon, g_lat, elev, "Ijtima");

        // CATATAN: ghurub dicari dari ijtimak tanpa ΔT (geojd_ijtimak), bukan geojd_ijtimak2 — sama dengan Dart.
        let sunset_jd = sn.jd_ghurub_syams(geojd_ijtimak + f64::from(tbh_hari), g_lat, g_lon, elev, tm_zn);

        let tgl_m = atoi(&jd.jdkm(sunset_jd, tm_zn, "TglM")) as i32;
        let bln_m = atoi(&jd.jdkm(sunset_jd, tm_zn, "BlnM")) as i32;
        let thn_m = atoi(&jd.jdkm(sunset_jd, tm_zn, "ThnM")) as i32;

        let m_set = mo.moon_transit_rise_set(tgl_m, bln_m, thn_m, g_lon, g_lat, elev, tm_zn, "SET", 2);

        let moonset_jd = if m_set != 0.0 {
            Some(jd.kmjd(f64::from(tgl_m), f64::from(bln_m), f64::from(thn_m), 0.0, 0.0) + (m_set - tm_zn) / 24.0)
        } else {
            None
        };

        // Data Matahari Geosentris
        let sun_geocentric_longitude_true = sn.sun_geocentric_longitude(sunset_jd, delta_t, "True");
        let sun_geocentric_longitude_apparent = sn.sun_geocentric_longitude(sunset_jd, delta_t, "Appa");
        let sun_geocentric_latitude_true = sn.sun_geocentric_latitude(sunset_jd, delta_t);
        let sun_geocentric_latitude_apparent = sn.sun_geocentric_latitude(sunset_jd, delta_t);

        let sun_geocentric_right_ascension = sn.sun_geocentric_right_ascension(sunset_jd, delta_t);
        let sun_geocentric_declination = sn.sun_geocentric_declination(sunset_jd, delta_t);

        let sun_geocentric_azimuth = sn.sun_geocentric_azimuth(sunset_jd, delta_t, g_lon, g_lat);
        let sun_geocentric_altitude = sn.sun_geocentric_altitude(sunset_jd, delta_t, g_lon, g_lat);

        let sun_geocentric_semidiameter = sn.sun_geocentric_semidiameter(sunset_jd, delta_t);
        let sun_equatorial_horizontal_parallax = sn.sun_equatorial_horizontal_parallax(sunset_jd, delta_t);

        let sun_geocentric_distance_au = sn.sun_geocentric_distance(sunset_jd, delta_t, "AU");
        let sun_geocentric_distance_km = sn.sun_geocentric_distance(sunset_jd, delta_t, "KM");
        let sun_geocentric_distance_er = sn.sun_geocentric_distance(sunset_jd, delta_t, "ER");

        let greenwich_apparent_sidereal_time = sn.greenwich_apparent_siderial_time(sunset_jd, delta_t);

        let local_apparent_sidereal_time = sn.local_apparent_siderial_time(sunset_jd, delta_t, g_lon);

        let sun_geocentric_greenwich_hour_angle = sn.sun_geocentric_greenwich_hour_angle(sunset_jd, delta_t);
        let sun_geocentric_local_hour_angle = sn.sun_geocentric_local_hour_angle(sunset_jd, delta_t, g_lon);

        // Data Matahari Toposentris
        let sun_topocentric_longitude_apparent = sn.sun_topocentric_longitude(sunset_jd, delta_t, g_lon, g_lat, elev);
        let sun_topocentric_latitude_true = sn.sun_topocentric_latitude(sunset_jd, delta_t, g_lon, g_lat, elev);

        let sun_topocentric_right_ascension =
            sn.sun_topocentric_right_ascension(sunset_jd, delta_t, g_lon, g_lat, elev);
        let sun_topocentric_declination = sn.sun_topocentric_declination(sunset_jd, delta_t, g_lon, g_lat, elev);

        let sun_topocentric_azimuth = sn.sun_topocentric_azimuth(sunset_jd, delta_t, g_lon, g_lat, elev);

        let sun_topocentric_altitude_airless_upper =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htu");
        let sun_topocentric_altitude_airless_center =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htc");
        let sun_topocentric_altitude_airless_lower =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htl");
        let sun_topocentric_altitude_apparents_upper =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htau");
        let sun_topocentric_altitude_apparent_center =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htac");
        let sun_topocentric_altitude_apparent_lower =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htal");
        let sun_topocentric_altitude_observered_upper =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htou");
        let sun_topocentric_altitude_observered_center =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htoc");
        let sun_topocentric_altitude_observered_lower =
            sn.sun_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htol");

        let sun_topocentric_semidiameter = sn.sun_topocentric_semidiameter(sunset_jd, delta_t, g_lon, g_lat, elev);

        let sun_topocentric_greenwich_hour_angle =
            sn.sun_topocentric_greenwich_hour_angle(sunset_jd, delta_t, g_lon, g_lat, elev);
        let sun_topocentric_local_hour_angle =
            sn.sun_topocentric_local_hour_angel(sunset_jd, delta_t, g_lon, g_lat, elev);

        // Data Bulan Geosentris
        // CATATAN: opsi "true"/"apparent" (huruf kecil) tidak cocok dengan "True"/"Appa" di MoonLongitude/MoonLatitude,
        // sehingga longitudeTrue & latitudeTrue sebenarnya bernilai apparent (cabang default) — sama dengan Dart.
        // Opsi `koreksi_true` memakai "True" agar nilainya geometris.
        let opt_true = if koreksi_true { "True" } else { "true" };
        let moon_geocentric_longitude_true = ml.moon_geocentric_longitude(sunset_jd, delta_t, opt_true);
        let moon_geocentric_longitude_apparent = ml.moon_geocentric_longitude(sunset_jd, delta_t, "apparent");
        let moon_geocentric_latitude_true = mb.moon_geocentric_latitude(sunset_jd, delta_t, opt_true);
        let moon_geocentric_latitude_apparent = mb.moon_geocentric_latitude(sunset_jd, delta_t, "apparent");

        let moon_geocentric_right_ascension = mo.moon_geocentric_right_ascension(sunset_jd, delta_t);
        let moon_geocentric_declination = mo.moon_geocentric_declination(sunset_jd, delta_t);

        let moon_geocentric_greenwich_hour_angle = mo.moon_geocentric_greenwich_hour_angle(sunset_jd, delta_t);

        let moon_geocentric_local_hour_angle = mo.moon_geocentric_local_hour_angel(sunset_jd, delta_t, g_lon);

        let moon_geocentric_azimuth = mo.moon_geocentric_azimuth(sunset_jd, delta_t, g_lon, g_lat);
        let moon_geocentric_altitude = mo.moon_geocentric_altitude(sunset_jd, delta_t, g_lon, g_lat);

        let moon_geocentric_distance_au = md.moon_geocentric_distance(sunset_jd, delta_t, "AU");
        let moon_geocentric_distance_km = md.moon_geocentric_distance(sunset_jd, delta_t, "KM");
        let moon_geocentric_distance_er = md.moon_geocentric_distance(sunset_jd, delta_t, "ER");

        let moon_geocentric_semidiameter = mo.moon_geocentric_semidiameter(sunset_jd, delta_t);
        let moon_equatorial_horizontal_parallax = mo.moon_equatorial_horizontal_parallax(sunset_jd, delta_t);

        let moon_geocentric_phase_angle = mo.moon_geocentric_phase_angle(sunset_jd, delta_t);
        let moon_geocentric_disk_illuminated_fraction =
            mo.moon_geocentric_disk_illuminated_fraction(sunset_jd, delta_t);

        let moon_geocentric_bright_limb_angle = mo.moon_geocentric_bright_limb_angle(sunset_jd, delta_t);

        // Data Bulan Toposentris
        let moon_topocentric_longitude_apparent = mo.moon_topocentric_longitude(sunset_jd, delta_t, g_lon, g_lat, elev);
        let moon_topocentric_latitude_apparent = mo.moon_topocentric_latitude(sunset_jd, delta_t, g_lon, g_lat, elev);

        let moon_topocentric_right_ascension =
            mo.moon_topocentric_right_ascension(sunset_jd, delta_t, g_lon, g_lat, elev);

        let moon_topocentric_declination = mo.moon_topocentric_declination(sunset_jd, delta_t, g_lon, g_lat, elev);

        let moon_topocentric_greenwich_hour_angle =
            mo.moon_topocentric_greenwich_hour_angle(sunset_jd, delta_t, g_lon, g_lat, elev);

        let moon_topocentric_local_hour_angle =
            mo.moon_topocentric_local_hour_angel(sunset_jd, delta_t, g_lon, g_lat, elev);

        let moon_topocentric_semidiameter = mo.moon_topocentric_semidiameter(sunset_jd, delta_t, g_lon, g_lat, elev);

        let moon_topocentric_phase_angle = mo.moon_topocentric_phase_angle(sunset_jd, delta_t, g_lon, g_lat, elev);
        let moon_topocentric_disk_illuminated_fraction =
            mo.moon_topocentric_disk_illuminated_fraction(sunset_jd, delta_t, g_lon, g_lat, elev);
        let moon_topocentric_bright_limb_angle =
            mo.moon_topocentric_bright_limb_angle(sunset_jd, delta_t, g_lon, g_lat, elev);

        let moon_topocentric_azimuth = mo.moon_topocentric_azimuth(sunset_jd, delta_t, g_lon, g_lat, elev);

        let moon_topocentric_altitude_airless_upper =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htu");
        let moon_topocentric_altitude_airless_center =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htc");
        let moon_topocentric_altitude_airless_lower =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htl");
        let moon_topocentric_altitude_apparents_upper =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htau");
        let moon_topocentric_altitude_apparent_center =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htac");
        let moon_topocentric_altitude_apparent_lower =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htal");
        let moon_topocentric_altitude_observered_upper =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htou");
        let moon_topocentric_altitude_observered_center =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htoc");
        let moon_topocentric_altitude_observered_lower =
            mo.moon_topocentric_altitude(sunset_jd, delta_t, g_lon, g_lat, elev, pres, temp, "htol");

        let elong_geo = mo.moon_sun_geocentric_elongation(sunset_jd, delta_t);

        let elong_topo = mo.moon_sun_topocentric_elongation(sunset_jd, delta_t, g_lon, g_lat, elev);

        let rel_alt_geo = moon_geocentric_altitude + sun_geocentric_altitude.abs();

        let rel_alt_topo = moon_topocentric_altitude_airless_center + sun_topocentric_altitude_airless_center.abs();

        let crescent_geo = mo.moon_geocentric_semidiameter(sunset_jd, delta_t) * (1.0 - mf.rad(elong_geo).cos());

        let crescent_topo =
            mo.moon_topocentric_semidiameter(sunset_jd, delta_t, g_lon, g_lat, elev) * (1.0 - mf.rad(elong_topo).cos());

        let q_odeh = rel_alt_topo
            - (-0.1018 * (crescent_topo * 60.0).powf(3.0) + 0.7319 * (crescent_topo * 60.0).powf(2.0)
                - 6.3226 * (crescent_topo * 60.0)
                + 7.1651);

        let best_time = moonset_jd.map(|moonset_jd| {
            parse_float(&jd.jdkm(sunset_jd, tm_zn, "JAMDES")) + (4.0 / 9.0) * ((moonset_jd - sunset_jd) * 24.0)
        });

        // ===================
        // KRITERIA
        // ===================

        let imkan_mabims_status =
            if moon_topocentric_altitude_observered_center >= 3.0 && elong_geo >= 6.4 { 1.0 } else { 2.0 };

        let imkan_turki_status = if moon_geocentric_altitude >= 5.0 && elong_geo >= 8.0 { 1.0 } else { 2.0 };

        let wujud_hilal_status = if moon_topocentric_altitude_observered_upper > 0.0 { 1.0 } else { 2.0 };

        let sun_geo = SunDataGeo {
            longitude_true: sun_geocentric_longitude_true,
            longitude_apparent: sun_geocentric_longitude_apparent,
            latitude_true: sun_geocentric_latitude_true,
            latitude_apparent: sun_geocentric_latitude_apparent,
            right_ascension: sun_geocentric_right_ascension,
            declination: sun_geocentric_declination,
            greenwich_apparent_sidereal_time,
            local_apparent_sidereal_time,
            greenwich_hour_angle: sun_geocentric_greenwich_hour_angle,
            local_hour_angle: sun_geocentric_local_hour_angle,
            azimuth: sun_geocentric_azimuth,
            altitude: sun_geocentric_altitude,
            distance_au: sun_geocentric_distance_au,
            distance_km: sun_geocentric_distance_km,
            distance_er: sun_geocentric_distance_er,
            semidiameter: sun_geocentric_semidiameter,
            horizontal_parallax: sun_equatorial_horizontal_parallax,
        };

        let sun_topo = SunDataTopo {
            longitude_apparent: sun_topocentric_longitude_apparent,
            latitude_apparent: sun_topocentric_latitude_true,
            right_ascension: sun_topocentric_right_ascension,
            declination: sun_topocentric_declination,
            azimuth: sun_topocentric_azimuth,
            altitude_airless_upper: sun_topocentric_altitude_airless_upper,
            altitude_airless_center: sun_topocentric_altitude_airless_center,
            altitude_airless_lower: sun_topocentric_altitude_airless_lower,
            altitude_apparent_upper: sun_topocentric_altitude_apparents_upper,
            altitude_apparent_center: sun_topocentric_altitude_apparent_center,
            altitude_apparent_lower: sun_topocentric_altitude_apparent_lower,
            altitude_observered_upper: sun_topocentric_altitude_observered_upper,
            altitude_observered_center: sun_topocentric_altitude_observered_center,
            altitude_observered_lower: sun_topocentric_altitude_observered_lower,
            semidiameter: sun_topocentric_semidiameter,
            greenwich_hour_angle: sun_topocentric_greenwich_hour_angle,
            local_hour_angle: sun_topocentric_local_hour_angle,
        };

        let moon_geo = MoonDataGeo {
            longitude_true: moon_geocentric_longitude_true,
            longitude_apparent: moon_geocentric_longitude_apparent,
            latitude_true: moon_geocentric_latitude_true,
            latitude_apparent: moon_geocentric_latitude_apparent,
            right_ascension: moon_geocentric_right_ascension,
            declination: moon_geocentric_declination,
            distance_au: moon_geocentric_distance_au,
            distance_km: moon_geocentric_distance_km,
            distance_er: moon_geocentric_distance_er,
            greenwich_hour_angle: moon_geocentric_greenwich_hour_angle,
            local_hour_angle: moon_geocentric_local_hour_angle,
            horizontal_parallax: moon_equatorial_horizontal_parallax,
            semidiameter: moon_geocentric_semidiameter,
            azimuth: moon_geocentric_azimuth,
            altitude: moon_geocentric_altitude,
            phase_angle: moon_geocentric_phase_angle,
            disk_illumination_fraction: moon_geocentric_disk_illuminated_fraction,
            bright_limb_angle: moon_geocentric_bright_limb_angle,
        };

        let moon_topo = MoonDataTopo {
            longitude_apparent: moon_topocentric_longitude_apparent,
            latitude_apparent: moon_topocentric_latitude_apparent,
            right_ascension: moon_topocentric_right_ascension,
            declination: moon_topocentric_declination,
            greenwich_hour_angle: moon_topocentric_greenwich_hour_angle,
            local_hour_angle: moon_topocentric_local_hour_angle,
            // CATATAN: memakai paralaks horizontal geosentrik — sama dengan Dart.
            horizontal_parallax: moon_equatorial_horizontal_parallax,
            semidiameter: moon_topocentric_semidiameter,
            azimuth: moon_topocentric_azimuth,
            altitude_airless_upper: moon_topocentric_altitude_airless_upper,
            altitude_airless_center: moon_topocentric_altitude_airless_center,
            altitude_airless_lower: moon_topocentric_altitude_airless_lower,
            altitude_apparent_upper: moon_topocentric_altitude_apparents_upper,
            altitude_apparent_center: moon_topocentric_altitude_apparent_center,
            altitude_apparent_lower: moon_topocentric_altitude_apparent_lower,
            altitude_observed_upper: moon_topocentric_altitude_observered_upper,
            altitude_observed_center: moon_topocentric_altitude_observered_center,
            altitude_observed_lower: moon_topocentric_altitude_observered_lower,
            phase_angle: moon_topocentric_phase_angle,
            disk_illumination_fraction: moon_topocentric_disk_illuminated_fraction,
            bright_limb_angle: moon_topocentric_bright_limb_angle,
        };

        let hilal = HilalData {
            elongation_geo: elong_geo,
            elongation_topo: elong_topo,
            crescent_width_geo: crescent_geo,
            crescent_width_topo: crescent_topo,
            relative_altitude_geo: rel_alt_geo,
            relative_altitude_topo: rel_alt_topo,
            q_odeh,
            best_time,
            imkan_mabims_status,
            imkan_turki_status,
            wujud_hilal_status,
        };

        HisabAwalBulanResult {
            jd: sunset_jd,
            delta_t,
            geojd_ijtimak: geojd_ijtimak2,
            topojd_ijtimak,
            sunset_jd,
            moonset_jd,
            imkan_mabims_status,
            imkan_turki_status,
            wujud_hilal_status,
            sun_geo,
            sun_topo,
            moon_geo,
            moon_topo,
            hilal,
        }
    }
}
