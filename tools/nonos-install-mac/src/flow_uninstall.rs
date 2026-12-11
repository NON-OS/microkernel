// NONOS Operating System (AGPL-3.0-or-later)
//! `uninstall`: what the install record names, and only that, removed. The
//! record must be the person and the copy of the root alike (records.rs); the
//! NONOS group goes whole, or the added volume alone before macOS was
//! installed onto it; the NONOS partitions go in the partition build.

use crate::flow::{group_of, groups, list, running, Stop};
use crate::guard::{plan_remove, Refusal, Removal};
use crate::mac::Mac;
use crate::record::render;

/// Remove exactly what `record_at` records: the NONOS group whole with
/// `diskutil apfs deleteVolumeGroup`, or the added volume alone if macOS
/// was never installed onto it (guard.rs `plan_remove`).
pub fn uninstall<M: Mac>(mac: &mut M, record_at: &str) -> Result<(), Stop> {
    let mut record =
        crate::records::load(mac, record_at)?.ok_or(Stop::Refused(Refusal::NoRecord))?;
    let volumes = record.volume.is_some() || record.group.is_some();
    if !volumes && record.store.is_none() {
        return Err(Stop::Refused(Refusal::NoRecord));
    }
    // Refused before anything is removed, so the record stays whole.
    if cfg!(not(feature = "partition")) && record.store.is_some() {
        mac.log(
            "the record names NONOS partitions beside macOS; this build cannot erase them: \
             run the uninstall of the build that made them (the partition feature)",
        );
        return Err(Stop::Refused(Refusal::PartitionsNeedTheirBuild));
    }
    let default = running(mac)?.group.ok_or(Stop::Unreadable("the running system's group"))?;
    mac.log(&format!("macOS's volume group {default}; the record: {}", render(&record).trim()));
    if volumes {
        let cs = list(mac, "before")?;
        let ms = groups(mac)?;
        let in_group = |v: &crate::apfs::Volume| group_of(&ms, &v.device);
        let removal = plan_remove(&record, &cs, &default, in_group).map_err(Stop::Refused)?;
        let ran = match &removal {
            Removal::Group(g) => mac.run("diskutil", &["apfs", "deleteVolumeGroup", g]),
            Removal::Volume(uuid) => mac.run("diskutil", &["apfs", "deleteVolume", uuid]),
            Removal::Gone => {
                mac.log("the NONOS volumes on record are already gone: nothing to delete");
                crate::mac::Ran { ok: true, out: Vec::new() }
            }
        };
        if !ran.ok {
            return Err(Stop::Command("diskutil apfs delete"));
        }
        // Only a group ever held a system recoveryOS made a policy for.
        if let Removal::Group(g) = &removal {
            crate::boot_policy::after_removal(mac, g);
        }
        (record.volume, record.group) = (None, None);
        if !crate::records::save(mac, record_at, &record) {
            return Err(Stop::Command("writing the install record"));
        }
    }
    #[cfg(feature = "partition")]
    crate::flow_unpartition::remove_partitions(mac, &mut record)?;
    list(mac, "after")?;
    if !crate::records::save(mac, record_at, &record) {
        return Err(Stop::Command("clearing the install record"));
    }
    Ok(())
}
