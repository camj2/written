// https://www.kernel.org/doc/html/latest/admin-guide/iostats.html

use crate::{Error, Result};

use std::fmt;
use std::fs;
use std::ops;

pub const PROC_DISKSTATS: &'static str = "/proc/diskstats";

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ProcDiskStats {
    pub stats: Vec<DiskStats>,
}

#[derive(Debug, Default, Clone, PartialEq)]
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

#[derive(Debug, Default, Clone, PartialEq)]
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
    pub fn device(s: &str) -> Result<Self> {
        let logical_block_size: u64 =
            fs::read_to_string(format!("/sys/block/{s}/queue/logical_block_size").as_str())?
                .trim()
                .parse()?;

        let physical_block_size: u64 =
            fs::read_to_string(format!("/sys/block/{s}/queue/physical_block_size").as_str())?
                .trim()
                .parse()?;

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

    pub fn get() -> Result<Self> {
        let mut stats = Self::new();
        stats.parse_proc()?;
        Ok(stats)
    }

    pub fn parse_proc(&mut self) -> Result<()> {
        fs::read_to_string(PROC_DISKSTATS)?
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

    pub fn bytes_written(&self) -> Result<u64> {
        let sector_size = SectorSize::device(self.device_name.as_str())?;

        let bytes: u64 = sector_size * self.sectors_written;

        Ok(bytes)
    }

    pub fn bytes_read(&self) -> Result<u64> {
        let sector_size = SectorSize::device(self.device_name.as_str())?;

        let bytes: u64 = sector_size * self.sectors_read;

        Ok(bytes)
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_str(s: &str) -> Result<Self> {
        let mut fields = s.split_whitespace();

        Ok(Self {
            major_device_number: fields.next().ok_or(Error::MissingField)?.parse()?,
            minor_device_number: fields.next().ok_or(Error::MissingField)?.parse()?,
            device_name: fields.next().ok_or(Error::MissingField)?.to_string(),
            reads_completed: fields.next().ok_or(Error::MissingField)?.parse()?,
            reads_merged: fields.next().ok_or(Error::MissingField)?.parse()?,
            sectors_read: fields.next().ok_or(Error::MissingField)?.parse()?,
            milliseconds_spent_reading: fields.next().ok_or(Error::MissingField)?.parse()?,
            writes_completed: fields.next().ok_or(Error::MissingField)?.parse()?,
            writes_merged: fields.next().ok_or(Error::MissingField)?.parse()?,
            sectors_written: fields.next().ok_or(Error::MissingField)?.parse()?,
            milliseconds_spent_writing: fields.next().ok_or(Error::MissingField)?.parse()?,
            io_currently_in_progress: fields.next().ok_or(Error::MissingField)?.parse()?,
            milliseconds_spent_doing_io: fields.next().ok_or(Error::MissingField)?.parse()?,
            weighted_milliseconds_spent_doing_io: fields
                .next()
                .ok_or(Error::MissingField)?
                .parse()?,
            discards_completed: fields.next().ok_or(Error::MissingField)?.parse()?,
            discards_merged: fields.next().ok_or(Error::MissingField)?.parse()?,
            sectors_discarded: fields.next().ok_or(Error::MissingField)?.parse()?,
            milliseconds_spent_discarding: fields.next().ok_or(Error::MissingField)?.parse()?,
            flush_requests_completed: fields.next().ok_or(Error::MissingField)?.parse()?,
            milliseconds_spent_flushing: fields.next().ok_or(Error::MissingField)?.parse()?,
        })
    }
}
