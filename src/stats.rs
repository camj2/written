// https://www.kernel.org/doc/html/latest/admin-guide/iostats.html

use crate::{Error, Result};

use std::fmt;
use std::fs;
use std::ops;

pub const PROC_DISKSTATS_PATH: &'static str = "/proc/diskstats";
pub const DISKSTATS_SECTOR_SIZE: u64 = 512;

#[derive(Debug, PartialEq, Clone, Default)]
pub struct ProcDiskStats {
    stats: Vec<DiskStats>,
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct DiskStats {
    pub major_device_number: u64,                  // Field 1
    pub minor_device_number: u64,                  // Field 2
    pub device_name: String,                       // Field 3
    pub reads_completed: u64,                      // Field 4
    pub reads_merged: u64,                         // Field 5
    pub sectors_read: u64,                         // Field 6
    pub milliseconds_spent_reading: u64,           // Field 7
    pub writes_completed: u64,                     // Field 8
    pub writes_merged: u64,                        // Field 9
    pub sectors_written: u64,                      // Field 10
    pub milliseconds_spent_writing: u64,           // Field 11
    pub io_currently_in_progress: u64,             // Field 12
    pub milliseconds_spent_doing_io: u64,          // Field 13
    pub weighted_milliseconds_spent_doing_io: u64, // Field 14
    pub discards_completed: u64,                   // Field 15
    pub discards_merged: u64,                      // Field 16
    pub sectors_discarded: u64,                    // Field 17
    pub milliseconds_spent_discarding: u64,        // Field 18
    pub flush_requests_completed: u64,             // Field 19
    pub milliseconds_spent_flushing: u64,          // Field 20
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct SectorSize {
    pub logical_block_size: u64,
    pub physical_block_size: u64,
}

impl Iterator for ProcDiskStats {
    type Item = DiskStats;

    fn next(&mut self) -> Option<Self::Item> {
        self.stats.pop()
    }
}

impl fmt::Display for DiskStats {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.device_name)
    }
}

impl ops::Mul<u64> for SectorSize {
    type Output = u64;

    fn mul(self, rhs: u64) -> Self::Output {
        self.logical_block_size * rhs
    }
}

impl SectorSize {
    pub fn new(logical_block_size: u64, physical_block_size: u64) -> Self {
        Self {
            logical_block_size,
            physical_block_size,
        }
    }

    pub fn device(s: &str) -> Result<Self> {
        let logical_block_size: u64 =
            fs::read_to_string(format!("/sys/block/{s}/queue/logical_block_size"))
                .map_err(|_| Error::SectorSizeError)?
                .trim()
                .parse()
                .map_err(|_| Error::SectorSizeError)?;

        let physical_block_size: u64 =
            fs::read_to_string(format!("/sys/block/{s}/queue/physical_block_size"))
                .map_err(|_| Error::SectorSizeError)?
                .trim()
                .parse()
                .map_err(|_| Error::SectorSizeError)?;

        Ok(Self {
            logical_block_size,
            physical_block_size,
        })
    }
}

impl ProcDiskStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn parse() -> Result<Self> {
        let mut p = Self::new();
        p.parse_proc()?;
        Ok(p)
    }

    pub fn parse_proc(&mut self) -> Result<()> {
        fs::read_to_string(PROC_DISKSTATS_PATH)
            .map_err(|_| Error::ReadError)?
            .lines()
            .into_iter()
            .rev()
            .try_for_each(|s| self.parse_line(s))?;
        Ok(())
    }

    pub fn parse_line(&mut self, s: &str) -> Result<()> {
        self.stats.push(DiskStats::from_str(s)?);
        Ok(())
    }
}

impl DiskStats {
    pub fn is_loop(&self) -> bool {
        self.major_device_number == 7
    }

    pub fn bytes_written(&self) -> u64 {
        DISKSTATS_SECTOR_SIZE * self.sectors_written
    }

    pub fn bytes_read(&self) -> u64 {
        DISKSTATS_SECTOR_SIZE * self.sectors_read
    }

    pub fn bytes_discarded(&self) -> u64 {
        DISKSTATS_SECTOR_SIZE * self.sectors_discarded
    }

    pub fn from_str(s: &str) -> Result<Self> {
        let mut fields = s.split_whitespace();

        Ok(Self {
            major_device_number: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            minor_device_number: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            device_name: fields.next().ok_or(Error::MissingField)?.to_string(),
            reads_completed: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            reads_merged: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            sectors_read: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            milliseconds_spent_reading: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            writes_completed: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            writes_merged: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            sectors_written: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            milliseconds_spent_writing: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            io_currently_in_progress: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            milliseconds_spent_doing_io: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            weighted_milliseconds_spent_doing_io: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            discards_completed: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            discards_merged: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            sectors_discarded: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            milliseconds_spent_discarding: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            flush_requests_completed: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
            milliseconds_spent_flushing: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()
                .map_err(|_| Error::ParseIntError)?,
        })
    }
}
