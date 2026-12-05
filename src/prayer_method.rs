use std::borrow::Cow;

/// Port `PrayerMethod` (persis_times/lib/src/core/prayer/prayer_method.dart). Ketinggian Matahari (hm) untuk Subuh
/// dan Isya, atau Isya berbasis interval setelah Magrib (mis. Ummul Qura).
///
/// Pakai metode bawaan ([`PrayerMethod::PERSATUAN_ISLAM`], ...) atau [`PrayerMethod::custom`].
///
/// ```
/// use persis_times::PrayerMethod;
/// let pm = PrayerMethod::custom("Saya", -19.0, -17.0);
/// assert!(pm.is_custom);
/// assert_eq!(PrayerMethod::from_name("ummul qura").unwrap().name, "Ummul Qura");
/// ```
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct PrayerMethod {
    /// Nama metode (`Cow` supaya metode bawaan bisa berupa `const`).
    pub name: Cow<'static, str>,
    pub hm_subuh: f64,
    pub hm_isya: f64,
    pub is_custom: bool,
    /// Jika `Some`, Isya = Magrib + menit ini (`hm_isya` diabaikan).
    pub isya_menit_setelah_magrib: Option<i32>,
    /// Jika `Some`, dipakai menggantikan nilai di atas saat bulan Ramadan.
    pub isya_menit_setelah_magrib_ramadan: Option<i32>,
}

const fn bawaan(name: &'static str, hm_subuh: f64, hm_isya: f64) -> PrayerMethod {
    PrayerMethod {
        name: Cow::Borrowed(name),
        hm_subuh,
        hm_isya,
        is_custom: false,
        isya_menit_setelah_magrib: None,
        isya_menit_setelah_magrib_ramadan: None,
    }
}

impl PrayerMethod {
    // 🔹 Metode bawaan
    pub const PERSATUAN_ISLAM: PrayerMethod = bawaan("Persatuan Islam", -20.0, -18.0);
    pub const KEMENAG_RI: PrayerMethod = bawaan("Kemenag RI", -20.0, -18.0);
    pub const NAHDLATUL_ULAMA: PrayerMethod = bawaan("Nahdlatul Ulama", -20.0, -18.0);
    pub const MUHAMMADIYAH: PrayerMethod = bawaan("Muhammadiyah", -18.0, -18.0);
    pub const EGYPTIAN_GENERAL_AUTHORITY: PrayerMethod = bawaan("Egyptian General Authority of Survey", -19.5, -17.5);
    pub const ISLAMIC_SOCIETY_NORTH_AMERICA: PrayerMethod = bawaan("Islamic Society of North America", -18.0, -18.0);
    /// ISNA dengan sudut ketetapannya, −15°/−15° (opt-in). Tidak termasuk [`PrayerMethod::PREDEFINED`], yang tetap
    /// memakai entri Dart −18°/−18°.
    pub const ISLAMIC_SOCIETY_NORTH_AMERICA_15: PrayerMethod =
        bawaan("Islamic Society of North America (15°)", -15.0, -15.0);
    pub const MUSLIM_WORLD_LEAGUE: PrayerMethod = bawaan("Muslim World League", -18.0, -17.0);
    pub const UNIVERSITY_ISLAMIC_SCIENCE_KARACHI: PrayerMethod =
        bawaan("University of Islamic Science, Karachi", -18.0, -18.0);

    /// Subuh -18,5°, Isya 90 menit (120 menit saat Ramadan) setelah Magrib.
    pub const UMMUL_QURA: PrayerMethod = PrayerMethod {
        name: Cow::Borrowed("Ummul Qura"),
        hm_subuh: -18.5,
        hm_isya: -18.0, // pengisi saja, tidak dipakai karena Isya berbasis interval
        is_custom: false,
        isya_menit_setelah_magrib: Some(90),
        isya_menit_setelah_magrib_ramadan: Some(120),
    };

    /// Daftar semua metode bawaan (urutan sama dengan Dart).
    pub const PREDEFINED: [PrayerMethod; 9] = [
        Self::PERSATUAN_ISLAM,
        Self::KEMENAG_RI,
        Self::NAHDLATUL_ULAMA,
        Self::MUHAMMADIYAH,
        Self::EGYPTIAN_GENERAL_AUTHORITY,
        Self::ISLAMIC_SOCIETY_NORTH_AMERICA,
        Self::MUSLIM_WORLD_LEAGUE,
        Self::UNIVERSITY_ISLAMIC_SCIENCE_KARACHI,
        Self::UMMUL_QURA,
    ];

    /// `true` bila Isya dihitung dari interval setelah Magrib, bukan dari sudut.
    pub fn isya_berbasis_interval(&self) -> bool {
        self.isya_menit_setelah_magrib.is_some()
    }

    /// Pabrik metode kustom.
    pub fn custom(name: impl Into<Cow<'static, str>>, hm_subuh: f64, hm_isya: f64) -> PrayerMethod {
        PrayerMethod {
            name: name.into(),
            hm_subuh,
            hm_isya,
            is_custom: true,
            isya_menit_setelah_magrib: None,
            isya_menit_setelah_magrib_ramadan: None,
        }
    }

    /// Cari metode bawaan berdasarkan nama (tidak peka huruf besar/kecil); `None` bila tidak ada. Mengembalikan
    /// salinan metode bawaan.
    pub fn from_name(name: &str) -> Option<PrayerMethod> {
        let lower = name.to_lowercase();
        Self::PREDEFINED.into_iter().find(|m| m.name.to_lowercase() == lower)
    }
}
