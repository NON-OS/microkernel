// NONOS Operating System (AGPL-3.0-or-later)
//! `partition`: the NONOS boot area, and a NONOS data area if asked, as raw
//! GPT partitions beside the container of macOS, which is shrunk to make room
//! with `diskutil apfs resizeContainer` and nothing else, as the Asahi
//! installer makes its own. Stage 1 reads kernels from the boot area: the
//! SSD encrypts APFS volumes with keys only macOS has, so a raw partition
//! is the one place it can read. Refused without a Time Machine backup made
//! today or yesterday, or if macOS would keep under 60 GB free; macOS
//! group is read before and after each step and must not change; each
//! partition is recorded by its GPT UUID as soon as it exists.
//! `remove_partitions` undoes it for uninstall: the recorded partitions
//! only, each checked by type, then the container grown back.

// Without the partition feature the half of only uninstall is reached.
#![cfg_attr(not(feature = "partition"), allow(dead_code))]

use crate::disks::{partitions, plan, whole, Partition, BOOT_SIZE, BOOT_TYPE, DATA_TYPE};
use crate::flow::{default_view, list, plist, running, Stop};
use crate::guard::{Refusal, MIN_FREE};
use crate::mac::Mac;
use crate::record::{parse, render, Record};

fn disks<M: Mac>(mac: &mut M) -> Result<Vec<Partition>, Stop> {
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
    if mac.write(record_at, render(&next).as_bytes(), false) {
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

/// `local_now` is the local time of the Mac (disks.rs `local_seconds`), which
/// The backup names of Time Machine are in.
pub fn partition<M: Mac>(
    mac: &mut M,
    data: u64,
    record_at: &str,
    local_now: u64,
) -> Result<(), Stop> {
    let mut record = mac.read(record_at).and_then(|r| parse(&r)).unwrap_or_default();
    if let Some(store) = record.store.clone() {
        // Recorded before any partition is added: a run that stopped after
        // the shrink leaves only this, and another would shrink macOS again.
        mac.log(&format!(
            "macOS's container was shrunk for NONOS already (store {store}, in {record_at}): \
             run `nonos-install-mac uninstall` first, which grows it back"
        ));
        return Err(Stop::Refused(Refusal::ShrunkAlready(store)));
    }
    if record.boot.is_some() || record.data.is_some() {
        return Err(Stop::Refused(Refusal::AlreadyThere(record_at.to_owned())));
    }
    let latest = mac.run("tmutil", &["latestbackup"]);
    let path = String::from_utf8_lossy(&latest.out).into_owned();
    if !latest.ok || !crate::disks::fresh_backup(&path, local_now) {
        mac.log(&format!(
            "the latest Time Machine backup is not from today or yesterday ('{}')",
            path.trim()
        ));
        return Err(Stop::Refused(Refusal::NoBackup));
    }
    let sys = running(mac)?;
    let cs = list(mac, "before")?;
    let c = cs
        .iter()
        .find(|c| c.reference == sys.container)
        .ok_or(Stop::Unreadable("macOS's container"))?;
    let store_dev =
        c.store.clone().ok_or(Stop::Unreadable("macOS's container's physical store"))?;
    let store = disks(mac)?
        .into_iter()
        .find(|p| p.device == store_dev)
        .ok_or(Stop::Unreadable("the store"))?;
    let new_size = plan(&store, c.free, data, MIN_FREE)
        .ok_or(Stop::Refused(Refusal::TooLittleFree { free: c.free }))?;
    let view = default_view(mac, &cs)?;
    mac.log(&format!(
        "shrinking {} ({}) from {} to {new_size} bytes",
        store.device, sys.container, store.size
    ));
    if !mac.run("diskutil", &["apfs", "resizeContainer", &store.device, &new_size.to_string()]).ok {
        mac.log("resizeContainer failed: diskutil changes nothing when it fails; macOS's group is read again below");
        let after = list(mac, "after")?;
        if default_view(mac, &after)? != view {
            return Err(Stop::Refused(Refusal::DefaultChanged));
        }
        return Err(Stop::Command("diskutil apfs resizeContainer"));
    }
    let added = areas(mac, &store, data, record_at, &mut record);
    // Whatever happened after the shrink, the group of macOS is read again, and
    // a stop says the container is still shrunk and how to restore it.
    let same = list(mac, "after").and_then(|after| default_view(mac, &after)).map(|v| v == view);
    match (added, same) {
        (Ok(boot), Ok(true)) => {
            mac.log(&format!("boot area {} ({}), recorded in {record_at}", boot.device, boot.uuid));
            Ok(())
        }
        (added, same) => {
            if record.store.is_some() {
                mac.log("macOS's container is shrunk; run `nonos-install-mac uninstall` to restore it");
            }
            match same {
                Ok(true) => added.map(|_| ()),
                Ok(false) => {
                    mac.log("macOS's volume group reads differently after the resize: stopping");
                    Err(Stop::Refused(Refusal::DefaultChanged))
                }
                Err(e) => Err(e),
            }
        }
    }
}

/// After the shrink: record the store, then add and record the boot area
/// and, when asked, the data area after it.
fn areas<M: Mac>(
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

/// Remove the recorded partitions, each only if it is still of NONOS
/// type and on the disk of the store, then grow the container of the store back.
pub fn remove_partitions<M: Mac>(mac: &mut M, record: &mut Record) -> Result<(), Stop> {
    let Some(store_uuid) = record.store.clone() else { return Ok(()) };
    let parts = disks(mac)?;
    let store = parts
        .iter()
        .find(|p| p.uuid.eq_ignore_ascii_case(&store_uuid))
        .ok_or(Stop::Refused(Refusal::NotThere))?;
    for (uuid, kind) in [(record.data.clone(), DATA_TYPE), (record.boot.clone(), BOOT_TYPE)] {
        let Some(uuid) = uuid else { continue };
        let Some(p) = parts.iter().find(|p| p.uuid.eq_ignore_ascii_case(&uuid)) else { continue };
        if !p.content.eq_ignore_ascii_case(kind) || whole(&p.device) != whole(&store.device) {
            return Err(Stop::Refused(Refusal::NotOurs(p.device.clone())));
        }
        if !mac.run("diskutil", &["eraseVolume", "free", "free", &p.device]).ok {
            return Err(Stop::Command("diskutil eraseVolume free"));
        }
    }
    if !mac.run("diskutil", &["apfs", "resizeContainer", &store.device, "0"]).ok {
        mac.log(&format!("the NONOS partitions are gone; grow macOS back with `diskutil apfs resizeContainer {} 0`", store.device));
        return Err(Stop::Command("diskutil apfs resizeContainer"));
    }
    (record.store, record.boot, record.data) = (None, None, None);
    Ok(())
}
