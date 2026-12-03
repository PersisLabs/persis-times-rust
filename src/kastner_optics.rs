/// Port `KastnerOptics` (extras/kastner.ts): faktor koreksi optik (VB: `fkl*` untuk langit latar, `fkh*` untuk
/// hilal). Urutan di Form33: n, t, Ds/D, usia, D, M, (θs hanya untuk hilal). `Default` = default Java: n 6,
/// t 0,95, dsD 0, usia 23, d 66, m 50, thetaS 3.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KastnerOptics {
    /// Jumlah permukaan optik.
    pub n: f64,
    /// Faktor transmisi per permukaan.
    pub t: f64,
    /// Rasio obstruksi sekunder Ds/D.
    pub ds_d: f64,
    /// Usia pengamat (tahun).
    pub usia: f64,
    /// Diameter objektif (mm).
    pub d: f64,
    /// Perbesaran.
    pub m: f64,
    /// Seeing (detik busur), dipakai untuk Fr hilal.
    pub theta_s: f64,
}

impl Default for KastnerOptics {
    fn default() -> Self {
        KastnerOptics { n: 6.0, t: 0.95, ds_d: 0.0, usia: 23.0, d: 66.0, m: 50.0, theta_s: 3.0 }
    }
}

impl KastnerOptics {
    /// Faktor transmisi.
    pub fn ft(&self) -> f64 {
        1.0 / (self.t.powf(self.n) * (1.0 - self.ds_d * self.ds_d))
    }

    /// Diameter pupil mata (mm) menurut usia.
    pub fn de(&self) -> f64 {
        7.0 * (-0.5 * (self.usia / 100.0).powf(2.0)).exp()
    }

    /// Diameter exit pupil.
    pub fn dm(&self) -> f64 {
        self.d / self.m
    }

    /// Faktor pupil.
    pub fn fp(&self) -> f64 {
        if self.de() < self.dm() { (self.d / (self.m * self.de())).powf(2.0) } else { 1.0 }
    }

    /// Faktor apertur.
    pub fn fa(&self) -> f64 {
        (self.de() / self.d).powf(2.0)
    }

    /// Faktor perbesaran.
    pub fn fm(&self) -> f64 {
        self.m * self.m
    }

    /// Faktor resolusi (seeing).
    pub fn fr(&self) -> f64 {
        let x = 2.0 * self.m * self.theta_s;
        if x > 900.0 { (x / 900.0).sqrt() } else { 1.0 }
    }
}
