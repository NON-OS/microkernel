// NONOS Operating System (AGPL-3.0-or-later)
//! The disks' partitions, from `diskutil list -plist`, and the plan for
//! the NONOS partitions beside the container of macOS: how far to shrink it and
//! what to add. Pure, so it is held on the recorded output of the owner.

// Pure planning and parsing; without the partition feature only the tests
// reach it, and nothing in it resizes or erases.
#![cfg_attr(not(feature = "partition"), allow(dead_code))]

use plist::Value;

use crate::apfs::Unreadable;

/// GPT partition types for the NONOS boot area and the NONOS data area,
/// fixed here so that uninstall knows its own partitions by type as well
/// as by recorded UUID.
pub const BOOT_TYPE: &str = "E50AD0D6-B66B-4852-8A35-3EA49017E627";
pub const DATA_TYPE: &str = "183E2CB4-0EF3-4FDC-81E1-328AE5BFE722";
/// The boot area: two kernel slots of at most 512 MiB each (the stage
/// MAX_IMAGE) and their headers, with room for the kernels to grow.
pub const BOOT_SIZE: u64 = 4 << 30;
/// The data area: 128 GiB (137.4 GB), the NONOS data the M5 install
/// carries. Like the boot area, a fixed size, never the input of a person.
pub const DATA_SIZE: u64 = 128 << 30;
/// Sizes are whole MiB, as diskutil aligns partitions.
pub const ALIGN: u64 = 1 << 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partition {
    pub device: String,
    pub size: u64,
    /// The partition type, as diskutil names it (`Apple_APFS`, or a GUID).
    pub content: String,
    /// The UUID of the GPT partition (DiskUUID).
    pub uuid: String,
}

/// Every partition of every whole disk.
pub fn partitions(bytes: &[u8]) -> Result<Vec<Partition>, Unreadable> {
    let v =
        Value::from_reader(std::io::Cursor::new(bytes)).map_err(|_| Unreadable("not a plist"))?;
    let top = v.as_dictionary().ok_or(Unreadable("not a dictionary"))?;
    let disks = top
        .get("AllDisksAndPartitions")
        .and_then(Value::as_array)
        .ok_or(Unreadable("AllDisksAndPartitions"))?;
    let mut out = Vec::new();
    for d in disks {
        let parts = d.as_dictionary().and_then(|d| d.get("Partitions")).and_then(Value::as_array);
        for p in parts.into_iter().flatten() {
            let p = p.as_dictionary().ok_or(Unreadable("a partition"))?;
            let text = |k: &'static str| {
                p.get(k).and_then(Value::as_string).map(str::to_owned).ok_or(Unreadable(k))
            };
            out.push(Partition {
                device: text("DeviceIdentifier")?,
                size: p
                    .get("Size")
                    .and_then(Value::as_unsigned_integer)
                    .ok_or(Unreadable("Size"))?,
                content: text("Content")?,
                uuid: text("DiskUUID")?,
            });
        }
    }
    Ok(out)
}

/// The whole disk a partition is on: disk0s2 is on disk0.
pub fn whole(device: &str) -> &str {
    device.rfind('s').filter(|&i| i > 4).map_or(device, |i| &device[..i])
}

/// How far to shrink the container whose physical store is `store`, with
/// `free` bytes free in it, to make the boot area and the data area; None
/// if macOS would keep less than `floor` free, or if what diskutil reports
/// is inconsistent (more free than the store holds). The store need not
/// start on a MiB boundary (the M5 does not), so a partition added after
/// it may start up to a MiB later: the gap keeps a MiB more for each.
pub fn plan(store: &Partition, free: u64, floor: u64) -> Option<u64> {
    if free > store.size {
        return None;
    }
    let take = BOOT_SIZE.checked_add(DATA_SIZE)?.checked_add(2 * ALIGN)?;
    let left = free.checked_sub(take)?;
    let size = store.size.checked_sub(take)? & !(ALIGN - 1);
    (left >= floor && size > 0).then_some(size)
}

/// The local wall-clock time, in seconds since 1970 as if it were UTC, at
/// `utc` where the time zone is `gmtoff` seconds east of UTC (localtime_r
/// tm_gmtoff for that instant, so summer time counts).
pub fn local_seconds(utc: u64, gmtoff: i64) -> u64 {
    utc.saturating_add_signed(gmtoff)
}

/// Whether the latest backup of Time Machine, as `tmutil latestbackup` prints
/// it (a path ending in YYYY-MM-DD-HHMMSS, in the local time of the Mac, perhaps
/// with `.backup`), was completed today or yesterday by `local_now`, the
/// local time as `local_seconds` gives it. A backup still in progress
/// (`.inprogress`) is not a backup yet.
pub fn fresh_backup(path: &str, local_now: u64) -> bool {
    let last = path.trim().rsplit('/').next().unwrap_or("");
    if last.ends_with(".inprogress") {
        return false;
    }
    let stamp = last.trim_end_matches(".backup");
    let p: Vec<&str> = stamp.split('-').collect();
    let num = |i: usize| p.get(i).and_then(|s| s.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d)) = (num(0), num(1), num(2)) else { return false };
    let hms = p.get(3).is_some_and(|t| t.len() == 6 && t.bytes().all(|b| b.is_ascii_digit()));
    if p.len() != 4 || !hms || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return false;
    }
    let day = days_from_civil(y, m, d);
    let today = (local_now / 86_400) as i64;
    (0..=1).contains(&(today - day))
}

/// Days since 1970-01-01 of a proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
