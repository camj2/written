// Libraries
use std::fs::read_to_string;
use round::round;

// Written
fn main() {
  // Read
  let drive_statistics_raw: String =
    read_to_string("/sys/block/sda/stat").expect("cannot read filesystem");
  let sector_size_raw: String =
    read_to_string("/sys/block/sda/queue/hw_sector_size").expect("cannot read filesystem");
  let mut drive_statistics: Vec<f64> = Vec::new();

  // Parse
  for statistic in drive_statistics_raw.split_whitespace() {
    drive_statistics.push(statistic.trim().parse().expect("value not an integer"));
  }

  // Setup
  let total_sectors_written: f64 = drive_statistics[6];
  let sector_size: f64 = sector_size_raw.trim().parse().expect("value not an integer");
  let total_bytes_written: f64 = total_sectors_written * sector_size;

  // Calculate
  let (disk_write_total, disk_write_phrase): (f64, &str) = if total_bytes_written < 1000.0 {
    (round(total_bytes_written, 2), "B")
  } else if total_bytes_written < 1048576.0 {
    (round(total_bytes_written / 1000.0, 2), "KB")
  } else if total_bytes_written < 1073741824.0 {
    (round(total_bytes_written / 1000.0 / 1000.0, 2), "MB")
  } else {
    (round(total_bytes_written / 1000.0 / 1000.0 / 1000.0, 2), "GB")
  };

  // Output
  print!("Disk write total:\n");
  print!("{:.2} {}\n", disk_write_total, disk_write_phrase);
}
