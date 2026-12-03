use crate::{MoonLike, SunLike};

/// Pasangan objek Matahari/Bulan hasil [`VisibilityEngine::astro_untuk_akurasi`](crate::VisibilityEngine::astro_untuk_akurasi)
/// (extras/visibility-engine.ts). Objeknya bercache; pakai `&mut *astro.sn` / `&mut *astro.mo`.
#[derive(Debug)]
pub struct VisibilityAstro {
    /// Objek Matahari.
    pub sn: Box<dyn SunLike>,
    /// Objek Bulan.
    pub mo: Box<dyn MoonLike>,
}
