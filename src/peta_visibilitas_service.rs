use crate::{DynamicalTime, MathFunction, MoonFunction, PetaVisibilitasHilalResult, SunFunction};

const MF: MathFunction = MathFunction;
const DYNAMICAL_TIME: DynamicalTime = DynamicalTime;

/// Port `PetaVisibilitasService` Dart (`service/peta_visibilitas_service.dart`). Parameter visibilitas hilal per
/// titik koordinat (Odeh, Yallop, SAAO, Maunder, Bruin, MABIMS, Turki/KHGT).
///
/// Objek astronomi (bercache **per nilai**) dibuat sekali dan dipakai ulang, sehingga method memakai `&mut self`.
/// `PetaVisibilitasService::default()` siap dipakai.
#[derive(Debug, Default, Clone)]
pub struct PetaVisibilitasService {
    mo: MoonFunction,
    sn: SunFunction,
}

/// Hasil [`PetaVisibilitasService::pre_hitung`] (Dart: record `({double jdIjtimak, double deltaT})`).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct PetaVisibilitasPreHitungResult {
    pub jd_ijtimak: f64,
    pub delta_t: f64,
}

impl PetaVisibilitasService {
    /// Pre-hitung JD ijtimak & ΔT — panggil SEKALI sebelum loop peta, lalu teruskan ke [`Self::hitung`].
    pub fn pre_hitung(&mut self, bln_h: i32, thn_h: i32) -> PetaVisibilitasPreHitungResult {
        let jd1 = self.mo.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtima");
        let d_t = DYNAMICAL_TIME.delta_t(jd1.floor() + 0.5);
        let jd2 = self.mo.geocentric_conjunction(bln_h, thn_h, d_t, "Ijtima");
        PetaVisibilitasPreHitungResult { jd_ijtimak: jd2, delta_t: d_t }
    }

    /// Hitung satu titik koordinat. `jd_ijtimak` & `delta_t` opsional — bila salah satunya `None`, keduanya
    /// dihitung otomatis. Default Dart: jd_ijtimak null, delta_t null.
    #[allow(clippy::too_many_arguments)]
    pub fn hitung(
        &mut self,
        bln_h: i32,
        thn_h: i32,
        g_lon: f64,
        g_lat: f64,
        tm_zn: f64,
        tbh_hari: i32,
        jd_ijtimak: Option<f64>,
        delta_t: Option<f64>,
    ) -> PetaVisibilitasHilalResult {
        let mo = &mut self.mo;
        let sn = &mut self.sn;

        // Gunakan nilai yang dipass, atau hitung sendiri jika null
        let (geojd_ijtimak2, d_t) = if let (Some(jd_ijtimak), Some(delta_t)) = (jd_ijtimak, delta_t) {
            // Pakai nilai yang sudah dihitung di luar → hemat 2 panggilan berat
            (jd_ijtimak, delta_t)
        } else {
            // Hitung sendiri (perilaku lama, backward-compatible)
            let jd1 = mo.geocentric_conjunction(bln_h, thn_h, 0.0, "Ijtima");
            let d_t = DYNAMICAL_TIME.delta_t(jd1.floor() + 0.5);
            (mo.geocentric_conjunction(bln_h, thn_h, d_t, "Ijtima"), d_t)
        };

        let sunset_jd = sn.jd_ghurub_syams(geojd_ijtimak2 + f64::from(tbh_hari), g_lat, g_lon, 0.0, tm_zn);

        let moon_geo_alt = mo.moon_geocentric_altitude(sunset_jd, d_t, g_lon, g_lat);

        let moon_topo_airless_center =
            mo.moon_topocentric_altitude(sunset_jd, d_t, g_lon, g_lat, 0.0, 1010.0, 10.0, "htc");

        let sun_topo_airless_center =
            sn.sun_topocentric_altitude(sunset_jd, d_t, g_lon, g_lat, 0.0, 1010.0, 10.0, "htc");

        let moon_topo_obs_center =
            mo.moon_topocentric_altitude(sunset_jd, d_t, g_lon, g_lat, 0.0, 1010.0, 10.0, "htoc");

        let elong_geo = mo.moon_sun_geocentric_elongation(sunset_jd, d_t);
        let elong_topo = mo.moon_sun_topocentric_elongation(sunset_jd, d_t, g_lon, g_lat, 0.0);

        let arcv = moon_topo_airless_center + sun_topo_airless_center.abs();

        let sd = mo.moon_topocentric_semidiameter(sunset_jd, d_t, g_lon, g_lat, 0.0);
        let crescent_width_deg = sd * (1.0 - MF.rad(elong_topo).cos());
        let crescent_width_arcmin = crescent_width_deg * 60.0;

        let moon_hp = mo.moon_equatorial_horizontal_parallax(sunset_jd, d_t);

        let moon_az = mo.moon_topocentric_azimuth(sunset_jd, d_t, g_lon, g_lat, 0.0);
        let sun_az = sn.sun_topocentric_azimuth(sunset_jd, d_t, g_lon, g_lat, 0.0);
        // CATATAN: selisih azimut tidak dinormalisasi ke [0, 180] — sama dengan Dart.
        let daz = (moon_az - sun_az).abs();

        // ── Odeh ──────────────────────────────────────────────────────
        let q_odeh = arcv
            - (-0.1018 * crescent_width_arcmin.powf(3.0) + 0.7319 * crescent_width_arcmin.powf(2.0)
                - 6.3226 * crescent_width_arcmin
                + 7.1651);

        // ── Yallop ────────────────────────────────────────────────────
        // CATATAN: W' dihitung dalam satuan derajat (HP dalam derajat), bukan menit busur seperti Yallop asli — sama
        // dengan Dart.
        let w_prime = 0.27245
            * moon_hp
            * (1.0 + MF.rad(moon_geo_alt).sin() * MF.rad(moon_hp).sin())
            * (1.0 - MF.rad(elong_topo).cos());

        let q_yallop =
            (arcv - (11.8371 - 6.3226 * w_prime + 0.7319 * w_prime.powf(2.0) - 0.1018 * w_prime.powf(3.0))) / 10.0;

        // ── SAAO ──────────────────────────────────────────────────────
        let dalt1 = 6.36 - 0.0928 * daz - 0.0048 * daz.powf(2.0);
        let dalt2 = 8.257 - 0.0928 * daz - 0.0048 * daz.powf(2.0);
        let moon_lower_limb = moon_topo_airless_center - sd;

        let saao_status = if moon_lower_limb > dalt2 {
            "Terlihat dengan mata telanjang"
        } else if moon_lower_limb >= dalt1 {
            "Mungkin terlihat dengan alat optik"
        } else {
            "Tidak terlihat"
        };

        // ── Maunder ───────────────────────────────────────────────────
        let maunder_min = 11.0 - daz / 20.0 - daz.powf(2.0) / 100.0;
        let maunder_visible = arcv > maunder_min;

        // ── Bruin ─────────────────────────────────────────────────────
        let bruin_min = 12.4023 - 9.4878 * crescent_width_deg + 3.9512 * crescent_width_deg.powf(2.0)
            - 0.5632 * crescent_width_deg.powf(3.0);
        let bruin_visible = arcv > bruin_min;

        // ── IR MABIMS ─────────────────────────────────────────────────
        let mabims_visible = elong_geo >= 6.4 && moon_topo_obs_center >= 3.0;

        // ── Turki/KHGT ────────────────────────────────────────────────
        let turki_visible = elong_geo >= 8.0 && moon_geo_alt >= 5.0;

        // ── Zona ──────────────────────────────────────────────────────
        let zona_odeh = if q_odeh >= 5.65 {
            "A (Mata telanjang)"
        } else if q_odeh >= 2.0 {
            "B (Alat optik, mungkin mata)"
        } else if q_odeh >= -0.96 {
            "C (Alat optik saja)"
        } else {
            "D (Tidak terlihat)"
        };

        let zona_yallop = if q_yallop > 0.216 {
            "A (Mudah dilihat)"
        } else if q_yallop > -0.014 {
            "B (Cuaca cerah)"
        } else if q_yallop > -0.16 {
            "C (Perlu alat optik)"
        } else if q_yallop > -0.232 {
            "D (Perlu alat optik)"
        } else if q_yallop > -0.293 {
            "E (Tidak terlihat)"
        } else {
            "F (Di bawah limit Danjon)"
        };

        let mabims_status = if mabims_visible {
            "Terlihat (Memenuhi kriteria MABIMS)"
        } else {
            "Tidak terlihat (Tidak memenuhi kriteria MABIMS)"
        };
        let turki_status = if turki_visible {
            "Terlihat (Memenuhi kriteria Turki/KHGT)"
        } else {
            "Tidak terlihat (Tidak memenuhi kriteria Turki/KHGT)"
        };

        PetaVisibilitasHilalResult {
            geojd_ijtimak: geojd_ijtimak2,
            sunset_jd,
            elong_geo,
            elongasi: elong_topo,
            arcv,
            daz,
            crescent_width: crescent_width_arcmin,
            moon_altitude: moon_topo_airless_center,
            moon_topo_altitude_obs_center: moon_topo_obs_center,
            moon_geo_altitude: moon_geo_alt,
            moon_lower_limb_altitude: moon_lower_limb,
            q_odeh,
            zona_odeh: zona_odeh.to_string(),
            w_prime,
            q_yallop,
            zona_yallop: zona_yallop.to_string(),
            dalt1,
            dalt2,
            saao_status: saao_status.to_string(),
            maunder_minimum: maunder_min,
            maunder_visible,
            bruin_minimum: bruin_min,
            bruin_visible,
            mabims_visible,
            mabims_status: mabims_status.to_string(),
            turki_visible,
            turki_status: turki_status.to_string(),
        }
    }
}
