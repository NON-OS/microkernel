// NONOS Operating System (AGPL-3.0-or-later)
//! `partition`: the NONOS areas (area.rs), as raw
//! GPT partitions beside the container of macOS, which is shrunk to make room
//! with `sudo diskutil apfs resizeContainer` and nothing else, as the Asahi
//! installer makes its own. Stage 1 reads kernels from the boot area: the
//! SSD encrypts APFS volumes with keys only macOS has, so a raw partition
//! is the one place it can read. Refused without a Time Machine backup made
//! today or yesterday, or if macOS would keep under 60 GB free; macOS
//! group is read before and after each step and must not change; each
//! partition is recorded by its GPT UUID as soon as it exists, and the
//! the size of store before any of it. flow_areas.rs adds the areas; flow_unpartition.rs undoes it.

use crate::area::AREAS;
use crate::disks::{plan, whole};
use crate::flow::{default_view, list, running, Stop};
use crate::flow_areas::{areas, disks, is_nonos, settle};
use crate::guard::{Refusal, MIN_FREE};
use crate::mac::Mac;
use crate::record::Record;

/// `local_now` is the local time of the Mac (disks.rs `local_seconds`), which
/// The backup names of Time Machine are in.
pub fn partition<M: Mac>(mac: &mut M, record_at: &str, local_now: u64) -> Result<(), Stop> {
    let mut record = crate::records::load(mac, record_at)?.unwrap_or_default();
    if record.store.is_some() || record.store_size.is_some() {
        // Recorded before the shrink: a run that stopped in or after it
        // leaves this, and another would shrink macOS again.
        let store = record.store.clone().unwrap_or_else(|| "unrecorded".into());
        mac.log(&format!(
            "macOS's container was shrunk for NONOS already (store {store}, in {record_at}): \
             run `sudo nonos-install-mac uninstall` first, which grows it back"
        ));
        return Err(Stop::Refused(Refusal::ShrunkAlready(store)));
    }
    if AREAS.iter().any(|&a| record.area(a).is_some()) {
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
    crate::preflight::check(mac)?;
    let sys = running(mac)?;
    if !sys.internal {
        mac.log(&format!("macOS runs from {}, not the Mac's internal storage", sys.device));
        return Err(Stop::Refused(Refusal::NotInternal(sys.device)));
    }
    let cs = list(mac, "before")?;
    let c = cs
        .iter()
        .find(|c| c.reference == sys.container)
        .ok_or(Stop::Unreadable("macOS's container"))?;
    if let Some(v) = c.volumes.iter().find(|v| v.locked || v.converting || !v.crypto_said) {
        mac.log(&format!(
            "{} ({}) is locked, FileVault is being turned on or off in it, or diskutil \
             does not say which: wait until it finishes (fdesetup status), then run again",
            v.device, v.name
        ));
        return Err(Stop::Refused(Refusal::Encrypting(v.device.clone())));
    }
    let store_dev =
        c.store.clone().ok_or(Stop::Unreadable("macOS's container's physical store"))?;
    let parts = disks(mac)?;
    let store =
        parts.iter().find(|p| p.device == store_dev).ok_or(Stop::Unreadable("the store"))?.clone();
    // A NONOS-type partition already there, with nothing on record, is not
    // this run: settle could not tell it from one this run adds.
    let left = parts.iter().find(|p| whole(&p.device) == whole(&store.device) && is_nonos(p));
    if let Some(p) = left {
        mac.log(&format!(
            "{} is a NONOS partition no record names: erase it with \
             `sudo diskutil eraseVolume free free {}` before partitioning",
            p.device, p.device
        ));
        return Err(Stop::Refused(Refusal::AlreadyThere(p.device.clone())));
    }
    if let Some(why) = crate::layout::not_apple(c, &store, &parts) {
        mac.log(&format!("{why}: partition changes only Apple's own layout"));
        return Err(Stop::Refused(Refusal::NotAppleLayout(whole(&store.device).to_owned())));
    }
    let new_size = plan(&store, c.free, MIN_FREE)
        .ok_or(Stop::Refused(Refusal::TooLittleFree { free: c.free }))?;
    let view = default_view(mac, &cs)?;
    crate::preflight::store_still(mac, &store)?;
    // The store and the size to come back to, on record before anything
    // changes: whatever stops the run from here, uninstall can restore it.
    let next =
        Record { store: Some(store.uuid.clone()), store_size: Some(store.size), ..record.clone() };
    if !crate::records::save(mac, record_at, &next) {
        return Err(Stop::Command("writing the install record"));
    }
    record = next;
    mac.log(&format!(
        "shrinking {} ({}) from {} to {new_size} bytes",
        store.device, sys.container, store.size
    ));
    let to = format!("{new_size}B");
    if !mac.run("diskutil", &["apfs", "resizeContainer", &store.device, &to]).ok {
        mac.log("resizeContainer failed: macOS's group is read again below");
        mac.log("run `sudo nonos-install-mac uninstall` to clear the record and grow macOS back if it shrank");
        let after = list(mac, "after")?;
        if default_view(mac, &after)? != view {
            return Err(Stop::Refused(Refusal::DefaultChanged));
        }
        return Err(Stop::Command("diskutil apfs resizeContainer"));
    }
    let added = areas(mac, &store, record_at, &mut record);
    // Whatever happened after the shrink, the group of macOS is read again, and
    // a stop says the container is still shrunk and how to restore it.
    let same = list(mac, "after").and_then(|after| default_view(mac, &after)).map(|v| v == view);
    match (added, same) {
        (Ok(boot), Ok(true)) => {
            mac.log(&format!("boot area {} ({}), recorded in {record_at}", boot.device, boot.uuid));
            Ok(())
        }
        (added, same) => {
            settle(mac, &store, record_at, &mut record);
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
