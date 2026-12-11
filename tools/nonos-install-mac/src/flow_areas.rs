// NONOS Operating System (AGPL-3.0-or-later)
//! `partition` after the shrink: the boot area, and the data area when
//! asked, each added after the last with `diskutil addPartition` and
//! recorded by its GPT UUID as soon as it exists; a record that cannot be
//! written leaves the owner the exact commands that undo what is on disk.
//! `disks` is the partition list both halves read afresh each time.

use crate::disks::{partitions, Partition, BOOT_SIZE, BOOT_TYPE, DATA_TYPE};
use crate::flow::{plist, Stop};
use crate::mac::Mac;
use crate::record::Record;

pub fn disks<M: Mac>(mac: &mut M) -> Result<Vec<Partition>, Stop> {
    let raw = plist(mac, &["list", "-plist"], "diskutil list")?;
    partitions(&raw).map_err(|e| Stop::Unreadable(e.0))
}

/// Record `next` in place of `record`, which changes only once it is on
/// disk. If it cannot be, nothing on disk names what is there, so the owner
/// is given `undo`: the exact commands that remove it, in order.
fn save<M: Mac>(
    mac: &mut M,
    record_at: &str,
    record: &mut Record,
    next: Record,
    undo: &[String],
) -> Result<(), Stop> {
    if crate::records::save(mac, record_at, &next) {
        *record = next;
        return Ok(());
    }
    mac.log(&format!("could not write the install record {record_at}; uninstall cannot undo this"));
    mac.log("macOS's container is shrunk; restore it by hand, in this order:");
    for step in undo {
        mac.log(&format!("  {step}"));
    }
    Err(Stop::Command("writing the install record"))
}

/// Add `kind` partitions of `size` after `after`; the GPT UUID of the new one,
/// recorded at once.
fn add<M: Mac>(mac: &mut M, after: &str, kind: &str, size: u64) -> Result<Partition, Stop> {
    let before = disks(mac)?;
    let ty = format!("%{kind}%");
    let ran = mac.run("diskutil", &["addPartition", after, &ty, "%noformat%", &size.to_string()]);
    let now = disks(mac)?;
    let new = now.into_iter().find(|p| p.content.eq_ignore_ascii_case(kind) && !before.contains(p));
    match (new, ran.ok) {
        (Some(p), true) => Ok(p),
        (Some(p), false) => {
            mac.log(&format!(
                "addPartition failed yet made {} ({}); uninstall removes it once recorded",
                p.device, p.uuid
            ));
            Ok(p)
        }
        (None, _) => Err(Stop::Command("diskutil addPartition")),
    }
}

/// After the shrink: record the store, then add and record the boot area
/// and, when asked, the data area after it.
pub fn areas<M: Mac>(
    mac: &mut M,
    store: &Partition,
    data: u64,
    record_at: &str,
    record: &mut Record,
) -> Result<Partition, Stop> {
    let erase = |p: &Partition| format!("diskutil eraseVolume free free {}", p.device);
    let mut undo = vec![format!("diskutil apfs resizeContainer {} 0", store.device)];
    let next = Record { store: Some(store.uuid.clone()), ..record.clone() };
    save(mac, record_at, record, next, &undo)?;
    let boot = add(mac, &store.device, BOOT_TYPE, BOOT_SIZE)?;
    undo.insert(0, erase(&boot));
    let next = Record { boot: Some(boot.uuid.clone()), ..record.clone() };
    save(mac, record_at, record, next, &undo)?;
    if data > 0 {
        let d = add(mac, &boot.device, DATA_TYPE, data)?;
        undo.insert(0, erase(&d));
        let next = Record { data: Some(d.uuid.clone()), ..record.clone() };
        save(mac, record_at, record, next, &undo)?;
    }
    Ok(boot)
}
