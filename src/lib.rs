mod error;
pub use error::{Error, Result};

mod stats;
pub use stats::{DiskStats, ProcDiskStats, SectorSize};

use bytesize::ByteSize;

pub fn bytes_written() -> Result<()> {
    for block_device in ProcDiskStats::get()? {
        if block_device.is_loop() {
            continue;
        }
        if let Ok(bytes) = block_device.bytes_written() {
            println!("{}: {}", block_device, ByteSize(bytes));
        }
    }

    Ok(())
}

pub fn bytes_read() -> Result<()> {
    for block_device in ProcDiskStats::get()? {
        if block_device.is_loop() {
            continue;
        }
        if let Ok(bytes) = block_device.bytes_read() {
            println!("{}: {}", block_device, ByteSize(bytes));
        }
    }

    Ok(())
}
