use std::fmt;
use std::io;
use std::path::PathBuf;

/// Everything that can go wrong in Lockbox, phrased so that a frontend can map each
/// variant to an actionable message.
#[derive(Debug)]
pub enum Error {
    /// Reading or writing a file failed.
    Io { path: Option<PathBuf>, source: io::Error },
    /// The caller passed something unusable (no inputs, missing recipients, ...).
    InvalidInput(String),
    /// The output file or folder already exists and overwriting was not requested.
    OutputExists(PathBuf),
    /// The file is not in any format Lockbox can open.
    NotEncrypted,
    /// None of the given keys can open this file.
    WrongKey,
    /// The passphrase does not open this file (or key file).
    WrongPassphrase,
    /// The file was opened but its contents are damaged, truncated or were tampered with.
    Corrupt(String),
    /// A key or recipient string could not be parsed.
    InvalidKey(String),
    /// Post-quantum and classic/SSH keys were mixed; age can't put both in one file.
    MixedKeyKinds,
    /// The operation was cancelled by the caller.
    Cancelled,
}

/// Stable numeric codes, shared with the C ABI.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    Io = 1,
    InvalidInput = 2,
    OutputExists = 3,
    NotEncrypted = 4,
    WrongKey = 5,
    WrongPassphrase = 6,
    Corrupt = 7,
    InvalidKey = 8,
    Cancelled = 9,
    MixedKeyKinds = 10,
}

impl Error {
    pub fn code(&self) -> ErrorCode {
        match self {
            Error::Io { .. } => ErrorCode::Io,
            Error::InvalidInput(_) => ErrorCode::InvalidInput,
            Error::OutputExists(_) => ErrorCode::OutputExists,
            Error::NotEncrypted => ErrorCode::NotEncrypted,
            Error::WrongKey => ErrorCode::WrongKey,
            Error::WrongPassphrase => ErrorCode::WrongPassphrase,
            Error::Corrupt(_) => ErrorCode::Corrupt,
            Error::InvalidKey(_) => ErrorCode::InvalidKey,
            Error::Cancelled => ErrorCode::Cancelled,
            Error::MixedKeyKinds => ErrorCode::MixedKeyKinds,
        }
    }

    pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Error::Io { path: Some(path.into()), source }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io { path: Some(p), source } => write!(f, "{}: {source}", p.display()),
            Error::Io { path: None, source } => write!(f, "{source}"),
            Error::InvalidInput(m) => write!(f, "invalid input: {m}"),
            Error::OutputExists(p) => write!(f, "already exists: {}", p.display()),
            Error::NotEncrypted => f.write_str("not an encrypted file that Lockbox understands"),
            Error::WrongKey => f.write_str("none of the keys can open this file"),
            Error::WrongPassphrase => f.write_str("wrong passphrase"),
            Error::Corrupt(m) => write!(f, "the file is damaged or was modified: {m}"),
            Error::InvalidKey(m) => write!(f, "invalid key: {m}"),
            Error::Cancelled => f.write_str("cancelled"),
            Error::MixedKeyKinds => {
                f.write_str("post-quantum and classic keys can't be used together in one file")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(source: io::Error) -> Self {
        Error::Io { path: None, source }
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
