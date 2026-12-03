use crate::EclipseEphemerisBodyGlobal;

/// Data ephemeris global Matahari & Bulan.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct EclipseEphemerisGlobal {
    pub sun: EclipseEphemerisBodyGlobal,
    pub moon: EclipseEphemerisBodyGlobal,
}
