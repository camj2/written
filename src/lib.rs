mod error;
pub use error::{Error, Result};

mod stats;
pub use stats::{DiskStats, ProcDiskStats, SectorSize};

use bytesize::ByteSize;

pub fn bytes_written() -> Result<()> {
    ProcDiskStats::parse()?
        .filter(|b| !b.is_loop())
        .for_each(|b| println!("{}: {}", b.device_name, ByteSize(b.bytes_written())));
    Ok(())
}

pub fn bytes_read() -> Result<()> {
    ProcDiskStats::parse()?
        .filter(|b| !b.is_loop())
        .for_each(|b| println!("{}: {}", b.device_name, ByteSize(b.bytes_read())));
    Ok(())
}

pub fn bytes_discarded() -> Result<()> {
    ProcDiskStats::parse()?
        .filter(|b| !b.is_loop())
        .for_each(|b| println!("{}: {}", b.device_name, ByteSize(b.bytes_discarded())));
    Ok(())
}
