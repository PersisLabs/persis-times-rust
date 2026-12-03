/// Zona Odeh (extras/kurva-visib.ts, union `"A" | "B" | "C" | "D"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ZonaOdeh {
    /// q ≥ 5,65.
    A,
    /// q ≥ 2.
    B,
    /// q ≥ −0,96.
    C,
    /// Lainnya.
    D,
}

impl ZonaOdeh {
    /// Nilai string TS (`"A"`..`"D"`).
    pub fn value(self) -> &'static str {
        match self {
            ZonaOdeh::A => "A",
            ZonaOdeh::B => "B",
            ZonaOdeh::C => "C",
            ZonaOdeh::D => "D",
        }
    }
}
