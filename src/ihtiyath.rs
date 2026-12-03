/// Ihtiyath (menit pengaman) per waktu salat, ditambahkan ke waktu hasil hisab lalu dibulatkan ke menit.
///
/// ```
/// use persis_times::Ihtiyath;
/// let iht = Ihtiyath { subuh: 2, magrib: 2, isya: 2, ..Default::default() };
/// let mut ubah = Ihtiyath::semua(2);
/// ubah.isya = 7;
/// assert_eq!(iht.syuruk, 0);
/// assert_eq!(ubah.isya, 7);
/// ```
///
/// `Default` = tanpa ihtiyath (Java `Ihtiyath.NONE`). Seperti versi Dart, Duha memakai ihtiyath Syuruk dan Nisfu
/// Lail memakai Magrib, jadi keduanya tidak punya isian sendiri.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Ihtiyath {
    pub subuh: i32,
    /// Juga Duha.
    pub syuruk: i32,
    pub zuhur: i32,
    pub asar: i32,
    /// Juga Nisfu Lail.
    pub magrib: i32,
    pub isya: i32,
}

impl Ihtiyath {
    /// Ihtiyath yang sama untuk semua waktu.
    pub const fn semua(menit: i32) -> Ihtiyath {
        Ihtiyath { subuh: menit, syuruk: menit, zuhur: menit, asar: menit, magrib: menit, isya: menit }
    }
}
