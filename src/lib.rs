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

#[cfg(test)]
mod tests {
    const STATS: &'static str = "1 2 loop0 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20";

    #[test]
    fn from_str() {
        let stats = super::DiskStats::from_str(STATS).expect("Line should be valid.");

        assert_eq!(stats.major_device_number, 1);
        assert_eq!(stats.minor_device_number, 2);
        assert_eq!(stats.device_name, "loop0");
        assert_eq!(stats.reads_completed, 4);
        assert_eq!(stats.reads_merged, 5);
        assert_eq!(stats.sectors_read, 6);
        assert_eq!(stats.milliseconds_spent_reading, 7);
        assert_eq!(stats.writes_completed, 8);
        assert_eq!(stats.writes_merged, 9);
        assert_eq!(stats.sectors_written, 10);
        assert_eq!(stats.milliseconds_spent_writing, 11);
        assert_eq!(stats.io_currently_in_progress, 12);
        assert_eq!(stats.milliseconds_spent_doing_io, 13);
        assert_eq!(stats.weighted_milliseconds_spent_doing_io, 14);
        assert_eq!(stats.discards_completed, 15);
        assert_eq!(stats.discards_merged, 16);
        assert_eq!(stats.sectors_discarded, 17);
        assert_eq!(stats.milliseconds_spent_discarding, 18);
        assert_eq!(stats.flush_requests_completed, 19);
        assert_eq!(stats.milliseconds_spent_flushing, 20);
    }

    #[test]
    fn bytes_written() {
        super::bytes_written().expect("Byte count could not be determined.");
    }

    #[test]
    fn bytes_read() {
        super::bytes_read().expect("Byte count could not be determined.");
    }

    #[test]
    fn bytes_discarded() {
        super::bytes_discarded().expect("Byte count could not be determined.");
    }

    #[test]
    fn sector_size() {
        let a = super::SectorSize::new(512, 512);
        let b = super::SectorSize::device("loop0").expect("Device should exist.");
        let c = super::SectorSize::new(512, 4096);

        assert_eq!(a, b);
        assert_eq!(c * 8, 4096);
    }
}
