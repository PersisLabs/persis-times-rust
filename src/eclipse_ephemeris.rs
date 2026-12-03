use crate::EclipseEphemerisBody;

/// Data ephemeris Matahari & Bulan.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct EclipseEphemeris {
    pub sun: EclipseEphemerisBody,
    pub moon: EclipseEphemerisBody,
}
