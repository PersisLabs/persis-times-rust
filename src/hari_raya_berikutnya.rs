use crate::TanggalHariRaya;

/// Port `HariRayaBerikutnya` (extras/hari-raya.ts): tanggal hari raya berikutnya (atau hari ini); `None` bila
/// tidak ditemukan.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct HariRayaBerikutnya {
    /// 1 Ramadan.
    pub ramadan: Option<TanggalHariRaya>,
    /// 1 Syawal.
    pub fitri: Option<TanggalHariRaya>,
    /// 10 Zulhijah.
    pub adha: Option<TanggalHariRaya>,
}
