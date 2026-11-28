use std::error;
use std::fmt;
use std::result;

pub type Result<T> = result::Result<T, Error>;

pub enum Error {
    ReadError,
    ParseIntError,
    MissingField,
    SectorSizeError,
}

impl error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::ReadError => write!(f, "File should exist."),
            Self::ParseIntError => write!(f, "Value not an integer."),
            Self::MissingField => write!(f, "Missing field."),
            Self::SectorSizeError => write!(f, "Device not found."),
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
