/// Hasil [`RamadanHelper::rentang`](crate::RamadanHelper::rentang) (extras/hari-raya.ts).
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct RentangRamadan {
    /// CJDN 1 Ramadan.
    pub awal: i64,
    /// CJDN 1 Syawal (eksklusif).
    pub akhir: i64,
}
