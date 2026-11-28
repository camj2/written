use std::error;
use std::fmt;
use std::result;

pub type Result<T> = result::Result<T, Error>;

pub enum Error {
    IOError(std::io::Error),
    ParseIntError(std::num::ParseIntError),
    MissingField,
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::IOError(e)
    }
}

impl From<std::num::ParseIntError> for Error {
    fn from(e: std::num::ParseIntError) -> Self {
        Self::ParseIntError(e)
    }
}

impl error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::IOError(e) => write!(f, "{}", e),
            Self::ParseIntError(e) => write!(f, "{}", e),
            Self::MissingField => write!(f, "Missing field."),
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
