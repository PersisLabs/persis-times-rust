//! Port `solar_eclipse_service_range.go`: daftar gerhana Matahari untuk rentang tahun Hijriah.

use crate::{SolarEclipseGlobalSummary, SolarEclipseLocalSummary, SolarEclipseService, TimeScale};

impl SolarEclipseService {
    /// Daftar gerhana Matahari global (hanya yang `ada == true`) untuk rentang tahun Hijriah.
    /// `time_scale` tidak dipakai (TD & UT selalu diisi), dipertahankan sesuai Dart.
    pub fn solar_eclipse_global_range_hijri(
        &mut self,
        tahun_awal_h: i32,
        tahun_akhir_h: i32,
        time_scale: TimeScale,
    ) -> Vec<SolarEclipseGlobalSummary> {
        // CATATAN: parameter timeScale tidak dipakai di Dart (TD & UT selalu diisi).
        let _ = time_scale;
        let mut hasil = Vec::new();

        for thn in tahun_awal_h..=tahun_akhir_h {
            for bln in 1..=12 {
                let Some(e) = self.solar_eclipse_global(bln, thn) else {
                    continue;
                };
                if !e.ada {
                    continue;
                }

                // Java: e.jenis() != null ? e.jenis() : "" (jenis Rust selalu String).
                hasil.push(SolarEclipseGlobalSummary {
                    tahun_hijri: thn,
                    bulan_hijri: bln,
                    p1_td: e.p1_td,
                    u1_td: e.u1_td,
                    c1_td: e.c1_td,
                    u2_td: e.u2_td,
                    p2_td: e.p2_td,
                    mx_td: e.mx_td,
                    p3_td: e.p3_td,
                    u3_td: e.u3_td,
                    c2_td: e.c2_td,
                    u4_td: e.u4_td,
                    p4_td: e.p4_td,
                    p1_ut: e.p1_ut,
                    u1_ut: e.u1_ut,
                    c1_ut: e.c1_ut,
                    u2_ut: e.u2_ut,
                    p2_ut: e.p2_ut,
                    mx_ut: e.mx_ut,
                    p3_ut: e.p3_ut,
                    u3_ut: e.u3_ut,
                    c2_ut: e.c2_ut,
                    u4_ut: e.u4_ut,
                    p4_ut: e.p4_ut,
                    lon_p1: e.lon_p1,
                    lon_u1: e.lon_u1,
                    lon_c1: e.lon_c1,
                    lon_u2: e.lon_u2,
                    lon_p2: e.lon_p2,
                    lon_mx: e.lon_mx,
                    lon_p3: e.lon_p3,
                    lon_u3: e.lon_u3,
                    lon_c2: e.lon_c2,
                    lon_u4: e.lon_u4,
                    lon_p4: e.lon_p4,
                    lat_p1: e.lat_p1,
                    lat_u1: e.lat_u1,
                    lat_c1: e.lat_c1,
                    lat_u2: e.lat_u2,
                    lat_p2: e.lat_p2,
                    lat_mx: e.lat_mx,
                    lat_p3: e.lat_p3,
                    lat_u3: e.lat_u3,
                    lat_c2: e.lat_c2,
                    lat_u4: e.lat_u4,
                    lat_p4: e.lat_p4,
                    azm_p1: e.azm_p1,
                    azm_u1: e.azm_u1,
                    azm_c1: e.azm_c1,
                    azm_u2: e.azm_u2,
                    azm_p2: e.azm_p2,
                    azm_mx: e.azm_mx,
                    azm_p3: e.azm_p3,
                    azm_u3: e.azm_u3,
                    azm_c2: e.azm_c2,
                    azm_u4: e.azm_u4,
                    azm_p4: e.azm_p4,
                    alt_p1: e.alt_p1,
                    alt_u1: e.alt_u1,
                    alt_c1: e.alt_c1,
                    alt_u2: e.alt_u2,
                    alt_p2: e.alt_p2,
                    alt_mx: e.alt_mx,
                    alt_p3: e.alt_p3,
                    alt_u3: e.alt_u3,
                    alt_c2: e.alt_c2,
                    alt_u4: e.alt_u4,
                    alt_p4: e.alt_p4,
                    magnitude: e.magnitude,
                    durasi_totalitas: e.durasi_totalitas,
                    lebar: e.lebar,
                    jenis: e.jenis,
                    besselian: e.besselian,
                    sun_ephemeris: e.sun_ephemeris,
                    moon_ephemeris: e.moon_ephemeris,
                });
            }
        }

        hasil
    }

    /// Daftar gerhana Matahari lokal (hanya yang `ada == true`) untuk rentang tahun Hijriah.
    /// `tm_zn` tidak dipakai di Dart; `time_scale` tidak dipakai (TD & UT selalu diisi), dipertahankan sesuai Dart.
    #[allow(clippy::too_many_arguments)]
    pub fn solar_eclipse_local_range_hijri(
        &mut self,
        tahun_awal_h: i32,
        tahun_akhir_h: i32,
        g_lon: f64,
        g_lat: f64,
        elev: f64,
        pres: f64,
        temp: f64,
        tm_zn: f64,
        time_scale: TimeScale,
    ) -> Vec<SolarEclipseLocalSummary> {
        // CATATAN: parameter timeScale tidak dipakai di Dart (TD & UT selalu diisi).
        let _ = time_scale;
        let mut hasil = Vec::new();

        for thn in tahun_awal_h..=tahun_akhir_h {
            for bln in 1..=12 {
                let Some(e) = self.solar_eclipse_local(bln, thn, g_lon, g_lat, elev, pres, temp, tm_zn) else {
                    continue;
                };
                if !e.ada {
                    continue;
                }

                hasil.push(SolarEclipseLocalSummary {
                    tahun_hijri: thn,
                    bulan_hijri: bln,
                    u1_td: e.u1_td,
                    u2_td: e.u2_td,
                    mx_td: e.mx_td,
                    u3_td: e.u3_td,
                    u4_td: e.u4_td,
                    u1_ut: e.u1_ut,
                    u2_ut: e.u2_ut,
                    mx_ut: e.mx_ut,
                    u3_ut: e.u3_ut,
                    u4_ut: e.u4_ut,
                    alt_u1: e.alt_u1,
                    alt_u2: e.alt_u2,
                    alt_mx: e.alt_mx,
                    alt_u3: e.alt_u3,
                    alt_u4: e.alt_u4,
                    azm_u1: e.azm_u1,
                    azm_u2: e.azm_u2,
                    azm_mx: e.azm_mx,
                    azm_u3: e.azm_u3,
                    azm_u4: e.azm_u4,
                    magnitude: e.magnitude,
                    obscuration: e.obscuration,
                    durasi_totalitas: e.durasi_totalitas,
                    durasi_gerhana: e.durasi_gerhana,
                    sun_ephemeris: e.sun_ephemeris,
                    moon_ephemeris: e.moon_ephemeris,
                    besselian: e.besselian,
                    jenis: e.jenis,
                });
            }
        }

        hasil
    }
}
