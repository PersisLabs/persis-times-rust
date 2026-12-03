use crate::KastnerMode;
use crate::dart::to_fixed;

/// Port `KastnerResult` (extras/kastner.ts): hasil perhitungan Kastner.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct KastnerResult {
    /// Mode pengamatan.
    pub mode: KastnerMode,
    /// Nama bulan Hijriah (ejaan [`Kastner::BULAN_HIJRI`](crate::Kastner::BULAN_HIJRI)).
    pub nama_bulan: String,
    /// Tahun Hijriah.
    pub thn_h: i32,
    /// Judul lokasi (sebelum tanggal).
    pub lokasi: String,
    /// Tanggal Masehi ghurub.
    pub masehi: String,
    /// Jam ghurub `HH:MM:SS`.
    pub sunset_str: String,
    /// Menit sejak ghurub (sumbu x).
    pub menit: Vec<i32>,
    /// `dm[0]` k = 0,2 (bersih); `dm[1]` k = 0,4 (moderat); `dm[2]` k = 0,6 (kotor).
    pub dm: Vec<Vec<f64>>,
    /// Menit akhir senja sipil (−1 = tidak tercapai).
    pub tw_sipil: i32,
    /// Menit akhir senja nautikal (−1 = tidak tercapai).
    pub tw_naut: i32,
    /// Menit akhir senja astronomis (−1 = tidak tercapai).
    pub tw_astro: i32,
    /// Jam pertama Dm ≥ ambang (per k), `"-"` bila tidak ada.
    pub first_str: Vec<String>,
    /// Jam Dm maksimum (per k), `"-"` bila Dm maks < 0.
    pub max_str: Vec<String>,
}

impl KastnerResult {
    /// CSV `Menit,Dm_Bersih,Dm_Moderat,Dm_Kotor` (8 desimal).
    pub fn to_csv(&self) -> String {
        let mut sb = String::from("Menit,Dm_Bersih,Dm_Moderat,Dm_Kotor\n");
        for (i, m) in self.menit.iter().enumerate() {
            sb.push_str(&m.to_string());
            sb.push(',');
            sb.push_str(&to_fixed(self.dm[0][i], 8));
            sb.push(',');
            sb.push_str(&to_fixed(self.dm[1][i], 8));
            sb.push(',');
            sb.push_str(&to_fixed(self.dm[2][i], 8));
            sb.push('\n');
        }
        sb
    }
}
