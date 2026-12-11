// NONOS Operating System (AGPL-3.0-or-later)
//! `partition` after the shrink: the boot area, and the data area when
//! asked, each added after the last with `diskutil addPartition` and
//! recorded by its GPT UUID as soon as it exists. After any stop, `settle`
//! reads the disk again and records every NONOS-type partition on the
//! the disk of the store (partition refuses to start while any is there unrecorded,
//! so each is that of this run), then gives one hint for what is on record:
//! uninstall, or, when the record cannot hold it, the exact commands.
//! `disks` is the partition list both halves read afresh each time.

use crate::disks::{partitions, whole, Partition, BOOT_SIZE, BOOT_TYPE, DATA_SIZE, DATA_TYPE};
use crate::flow::{plist, Stop};
use crate::mac::Mac;
use crate::record::Record;

pub fn disks<M: Mac>(mac: &mut M) -> Result<Vec<Partition>, Stop> {
    let raw = plist(mac, &["list", "-plist"], "diskutil list")?;
    partitions(&raw).map_err(|e| Stop::Unreadable(e.0))
}

/// Record `next` in place of `record`, which changes only once it is on
/// disk.
fn save<M: Mac>(mac: &mut M, at: &str, record: &mut Record, next: Record) -> Result<(), Stop> {
    if crate::records::save(mac, at, &next) {
        *record = next;
        return Ok(());
    }
    Err(Stop::Command("writing the install record"))
}

/// Whether `p` is of a NONOS partition type, boot or data.
pub fn is_nonos(p: &Partition) -> bool {
    p.content.eq_ignore_ascii_case(BOOT_TYPE) || p.content.eq_ignore_ascii_case(DATA_TYPE)
}

/// After a stop past the shrink: every NONOS-type partition on the store
/// disk recorded, then the one hint that holds for what is on record.
pub fn settle<M: Mac>(mac: &mut M, store: &Partition, at: &str, record: &mut Record) {
    let by_hand = |mac: &mut M, ours: &[Partition], store: &str| {
        mac.log("macOS's container is shrunk, and the record cannot say so; restore it by hand:");
        for p in ours.iter().rev() {
            mac.log(&format!("  sudo diskutil eraseVolume free free {}", p.device));
        }
        mac.log(&format!("  sudo diskutil apfs resizeContainer {store} 0"));
    };
    let Ok(parts) = disks(mac) else {
        mac.log(&format!(
            "the partition list cannot be read: erase each partition of type {BOOT_TYPE} or \
             {DATA_TYPE} on {} with `sudo diskutil eraseVolume free free <device>`, then run \
             `sudo diskutil apfs resizeContainer {} 0`",
            whole(&store.device),
            store.device
        ));
        return;
    };
    let ours: Vec<Partition> = parts
        .into_iter()
        .filter(|p| whole(&p.device) == whole(&store.device) && is_nonos(p))
        .collect();
    let mut next = record.clone();
    let mut fits = true;
    for p in &ours {
        let boot = p.content.eq_ignore_ascii_case(BOOT_TYPE);
        let slot = if boot { &mut next.boot } else { &mut next.data };
        match slot {
            Some(u) if u.eq_ignore_ascii_case(&p.uuid) => {}
            Some(_) => fits = false,
            None => *slot = Some(p.uuid.clone()),
        }
    }
    if !fits || save(mac, at, record, next).is_err() {
        by_hand(mac, &ours, &store.device);
        return;
    }
    mac.log("macOS's container is shrunk; run `sudo nonos-install-mac uninstall` to restore it");
}

/// Add `kind` partitions of `size` after `after`; the GPT UUID of the new one,
/// recorded at once.
fn add<M: Mac>(mac: &mut M, after: &str, kind: &str, size: u64) -> Result<Partition, Stop> {
    let before = disks(mac)?;
    let ty = format!("%{kind}%");
    // Bytes, said as bytes: a bare number leaves the unit to diskutil.
    let ran = mac.run("diskutil", &["addPartition", after, &ty, "%noformat%", &format!("{size}B")]);
    // Only the disk it was added on: a disk attached meanwhile may carry a
    // NONOS-type partition of its own, and it is never this one.
    let disk = whole(after);
    let mut new: Vec<Partition> = disks(mac)?
        .into_iter()
        .filter(|p| whole(&p.device) == disk)
        .filter(|p| p.content.eq_ignore_ascii_case(kind) && !before.contains(p))
        .collect();
    if new.len() > 1 {
        mac.log(&format!("addPartition left {} new {kind} partitions on {disk}", new.len()));
        return Err(Stop::Command("diskutil addPartition"));
    }
    match (new.pop(), ran.ok) {
        (Some(p), true) => Ok(p),
        (Some(p), false) => {
            mac.log(&format!(
                "addPartition reported a failure yet made {} ({}): recorded",
                p.device, p.uuid
            ));
            Ok(p)
        }
        (None, _) => Err(Stop::Command("diskutil addPartition")),
    }
}

/// After the shrink: add and record the boot area, then the data area after
/// it, each on record as soon as it exists.
pub fn areas<M: Mac>(
    mac: &mut M,
    store: &Partition,
    record_at: &str,
    record: &mut Record,
) -> Result<Partition, Stop> {
    // The store is on record already, from before the shrink.
    let boot = add(mac, &store.device, BOOT_TYPE, BOOT_SIZE)?;
    let next = Record { boot: Some(boot.uuid.clone()), ..record.clone() };
    save(mac, record_at, record, next)?;
    let d = add(mac, &boot.device, DATA_TYPE, DATA_SIZE)?;
    let next = Record { data: Some(d.uuid.clone()), ..record.clone() };
    save(mac, record_at, record, next)?;
    Ok(boot)
}
