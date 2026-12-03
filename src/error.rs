use std::fmt;

/// Galat library (port `StateError` Dart/Go dan `IllegalArgumentException` Java).
///
/// - [`Error::State`]: setara `StateError` Dart (mis. Kastner saat Matahari tidak terbenam); `Display` menghasilkan
///   `"Bad state: <pesan>"` seperti Dart.
/// - [`Error::Argumen`]: input tidak valid (mis. nilai [`KastnerMode`](crate::KastnerMode) tidak dikenal).
///
/// ```
/// use persis_times::Error;
/// let e = Error::State("Matahari tidak terbenam".into());
/// assert_eq!(e.to_string(), "Bad state: Matahari tidak terbenam");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// `StateError` Dart: operasi tidak dapat dijalankan pada keadaan ini.
    State(String),
    /// Argumen tidak valid.
    Argumen(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::State(msg) => write!(f, "Bad state: {msg}"),
            Error::Argumen(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for Error {}
