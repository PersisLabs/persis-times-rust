//! Paritas NutationAndObliquity, SunFunction, MoonLongitude/Latitude/Distance, MoonFunction dengan Dart (fixture
//! astro). Dispatch generik TS `obj[method](...args)` ditulis eksplisit per "alias.method".
mod common;

use common::{Args, Hasil, ok, run_parity, unknown};
use persis_times::{MoonDistance, MoonFunction, MoonLatitude, MoonLongitude, NutationAndObliquity, SunFunction};

#[test]
fn astro_parity() {
    let nt = NutationAndObliquity;
    let mut sn = SunFunction::default();
    let mut ml = MoonLongitude::default();
    let mut mb = MoonLatitude::default();
    let mut md = MoonDistance::default();
    let mut mn = MoonFunction::default();
    run_parity("astro", |fn_: &str, a: &Args| -> Hasil {
        match fn_ {
            // ── NutationAndObliquity ──
            "nt.nutationInLongitude" => ok(&nt.nutation_in_longitude(a.d(0), a.d(1))),
            "nt.nutationInObliquity" => ok(&nt.nutation_in_obliquity(a.d(0), a.d(1))),
            "nt.meanObliquityOfEcliptic" => ok(&nt.mean_obliquity_of_ecliptic(a.d(0), a.d(1))),
            "nt.trueObliquityOfEcliptic" => ok(&nt.true_obliquity_of_ecliptic(a.d(0), a.d(1))),
            // ── SunFunction ──
            "sn.earthHeliocentricLongitude" => ok(&sn.earth_heliocentric_longitude(a.d(0), a.d(1))),
            "sn.earthHeliocentricLatitude" => ok(&sn.earth_heliocentric_latitude(a.d(0), a.d(1))),
            "sn.earthRadiusVector" => ok(&sn.earth_radius_vector(a.d(0), a.d(1))),
            "sn.sunGeocentricLongitude" => ok(&sn.sun_geocentric_longitude(a.d(0), a.d(1), a.s(2))),
            "sn.sunGeocentricLatitude" => ok(&sn.sun_geocentric_latitude(a.d(0), a.d(1))),
            "sn.sunGeocentricDistance" => ok(&sn.sun_geocentric_distance(a.d(0), a.d(1), a.s(2))),
            "sn.sunAberration" => ok(&sn.sun_aberration(a.d(0), a.d(1))),
            "sn.sunGeocentricRightAscension" => ok(&sn.sun_geocentric_right_ascension(a.d(0), a.d(1))),
            "sn.sunGeocentricDeclination" => ok(&sn.sun_geocentric_declination(a.d(0), a.d(1))),
            "sn.greenwichMeanSiderialTime" => ok(&sn.greenwich_mean_siderial_time(a.d(0))),
            "sn.greenwichApparentSiderialTime" => ok(&sn.greenwich_apparent_siderial_time(a.d(0), a.d(1))),
            "sn.localApparentSiderialTime" => ok(&sn.local_apparent_siderial_time(a.d(0), a.d(1), a.d(2))),
            "sn.sunGeocentricGreenwichHourAngle" => ok(&sn.sun_geocentric_greenwich_hour_angle(a.d(0), a.d(1))),
            "sn.sunGeocentricLocalHourAngle" => ok(&sn.sun_geocentric_local_hour_angle(a.d(0), a.d(1), a.d(2))),
            "sn.sunGeocentricAzimuth" => ok(&sn.sun_geocentric_azimuth(a.d(0), a.d(1), a.d(2), a.d(3))),
            "sn.sunGeocentricAltitude" => ok(&sn.sun_geocentric_altitude(a.d(0), a.d(1), a.d(2), a.d(3))),
            "sn.sunGeocentricSemidiameter" => ok(&sn.sun_geocentric_semidiameter(a.d(0), a.d(1))),
            "sn.sunEquatorialHorizontalParallax" => ok(&sn.sun_equatorial_horizontal_parallax(a.d(0), a.d(1))),
            "sn.termU" => ok(&sn.term_u(a.d(0))),
            "sn.termX" => ok(&sn.term_x(a.d(0), a.d(1))),
            "sn.termY" => ok(&sn.term_y(a.d(0), a.d(1))),
            "sn.termN" => ok(&sn.term_n(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "sn.parallaxInTheSunRightAscension" => {
                ok(&sn.parallax_in_the_sun_right_ascension(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "sn.parallaxInTheSunAltitude" => {
                ok(&sn.parallax_in_the_sun_altitude(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "sn.atmosphericRefractionFromAirlessAltitude" => {
                ok(&sn.atmospheric_refraction_from_airless_altitude(a.d(0), a.d(1), a.d(2)))
            }
            "sn.sunTopocentricLongitude" => ok(&sn.sun_topocentric_longitude(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "sn.sunTopocentricLatitude" => ok(&sn.sun_topocentric_latitude(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "sn.sunTopocentricRightAscension" => {
                ok(&sn.sun_topocentric_right_ascension(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "sn.sunTopocentricDeclination" => {
                ok(&sn.sun_topocentric_declination(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "sn.sunTopocentricGreenwichHourAngle" => {
                ok(&sn.sun_topocentric_greenwich_hour_angle(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "sn.sunTopocentricLocalHourAngel" => {
                ok(&sn.sun_topocentric_local_hour_angel(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "sn.sunTopocentricAzimuth" => ok(&sn.sun_topocentric_azimuth(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "sn.sunTopocentricAltitude" => {
                ok(&sn.sun_topocentric_altitude(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4), a.d(5), a.d(6), a.s(7)))
            }
            "sn.sunTopocentricSemidiameter" => {
                ok(&sn.sun_topocentric_semidiameter(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "sn.equationOfTime" => ok(&sn.equation_of_time(a.d(0), a.d(1))),
            "sn.jdGhurubSyams" => ok(&sn.jd_ghurub_syams(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "sn.jdGhurubSyams2" => ok(&sn.jd_ghurub_syams2(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            // ── MoonLongitude / MoonLatitude / MoonDistance ──
            "ml.moonGeocentricLongitude" => ok(&ml.moon_geocentric_longitude(a.d(0), a.d(1), a.s(2))),
            "mb.moonGeocentricLatitude" => ok(&mb.moon_geocentric_latitude(a.d(0), a.d(1), a.s(2))),
            "md.moonGeocentricDistance" => ok(&md.moon_geocentric_distance(a.d(0), a.d(1), a.s(2))),
            // ── MoonFunction ──
            "mn.moonGeocentricRightAscension" => ok(&mn.moon_geocentric_right_ascension(a.d(0), a.d(1))),
            "mn.moonGeocentricDeclination" => ok(&mn.moon_geocentric_declination(a.d(0), a.d(1))),
            "mn.moonGeocentricGreenwichHourAngle" => ok(&mn.moon_geocentric_greenwich_hour_angle(a.d(0), a.d(1))),
            "mn.moonGeocentricLocalHourAngel" => ok(&mn.moon_geocentric_local_hour_angel(a.d(0), a.d(1), a.d(2))),
            "mn.moonGeocentricAzimuth" => ok(&mn.moon_geocentric_azimuth(a.d(0), a.d(1), a.d(2), a.d(3))),
            "mn.moonGeocentricAltitude" => ok(&mn.moon_geocentric_altitude(a.d(0), a.d(1), a.d(2), a.d(3))),
            "mn.moonEquatorialHorizontalParallax" => ok(&mn.moon_equatorial_horizontal_parallax(a.d(0), a.d(1))),
            "mn.moonGeocentricSemidiameter" => ok(&mn.moon_geocentric_semidiameter(a.d(0), a.d(1))),
            "mn.moonSunGeocentricElongation" => ok(&mn.moon_sun_geocentric_elongation(a.d(0), a.d(1))),
            "mn.moonGeocentricPhaseAngle" => ok(&mn.moon_geocentric_phase_angle(a.d(0), a.d(1))),
            "mn.moonGeocentricDiskIlluminatedFraction" => {
                ok(&mn.moon_geocentric_disk_illuminated_fraction(a.d(0), a.d(1)))
            }
            "mn.moonGeocentricBrightLimbAngle" => ok(&mn.moon_geocentric_bright_limb_angle(a.d(0), a.d(1))),
            "mn.termN" => ok(&mn.term_n(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "mn.parallaxInTheMoonRightAscension" => {
                ok(&mn.parallax_in_the_moon_right_ascension(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.atmosphericRefractionFromApparentAltitude" => {
                ok(&mn.atmospheric_refraction_from_apparent_altitude(a.d(0), a.d(1), a.d(2)))
            }
            "mn.parallaxInTheMoonAltitude" => {
                ok(&mn.parallax_in_the_moon_altitude(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricLongitude" => ok(&mn.moon_topocentric_longitude(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "mn.moonTopocentricLatitude" => ok(&mn.moon_topocentric_latitude(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "mn.moonTopocentricRightAscension" => {
                ok(&mn.moon_topocentric_right_ascension(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricDeclination" => {
                ok(&mn.moon_topocentric_declination(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricGreenwichHourAngle" => {
                ok(&mn.moon_topocentric_greenwich_hour_angle(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricLocalHourAngel" => {
                ok(&mn.moon_topocentric_local_hour_angel(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricSemidiameter" => {
                ok(&mn.moon_topocentric_semidiameter(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricAzimuth" => ok(&mn.moon_topocentric_azimuth(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4))),
            "mn.moonTopocentricAltitude" => {
                ok(&mn.moon_topocentric_altitude(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4), a.d(5), a.d(6), a.s(7)))
            }
            "mn.moonSunTopocentricElongation" => {
                ok(&mn.moon_sun_topocentric_elongation(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricPhaseAngle" => {
                ok(&mn.moon_topocentric_phase_angle(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricDiskIlluminatedFraction" => {
                ok(&mn.moon_topocentric_disk_illuminated_fraction(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonTopocentricBrightLimbAngle" => {
                ok(&mn.moon_topocentric_bright_limb_angle(a.d(0), a.d(1), a.d(2), a.d(3), a.d(4)))
            }
            "mn.moonPhasesModified" => ok(&mn.moon_phases_modified(a.i(0), a.i(1), a.i(2))),
            "mn.jdeEclipseModified" => ok(&mn.jde_eclipse_modified(a.i(0), a.i(1), a.i(2))),
            "mn.geocentricConjunction" => ok(&mn.geocentric_conjunction(a.i(0), a.i(1), a.d(2), a.s(3))),
            "mn.topocentricConjunction" => {
                ok(&mn.topocentric_conjunction(a.i(0), a.i(1), a.d(2), a.d(3), a.d(4), a.d(5), a.s(6)))
            }
            "mn.moonTransitRiseSet" => {
                ok(&mn.moon_transit_rise_set(a.i(0), a.i(1), a.i(2), a.d(3), a.d(4), a.d(5), a.d(6), a.s(7), a.i(8)))
            }
            _ => unknown(fn_),
        }
    });
}
