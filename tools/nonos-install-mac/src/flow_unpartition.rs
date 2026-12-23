// NONOS Operating System (AGPL-3.0-or-later)
//! Uninstall half of `partition`: erase the recorded NONOS partitions and
//! grow the container of macOS back over them. Nothing is erased by a device
//! name read earlier: diskutil renumbers the slices of a disk in on-disk order
//! whenever a partition is added or erased, so before each erase the list
//! is read again and the partition found by its GPT UUID, its type and its
//! disk checked, and the recorded NONOS partitions must still follow the
//! store directly, nothing between, as `partition` added them; only then
//! can growing the store take back exactly their space. The store size
//! afterwards is held against the size recorded before the shrink.

use crate::area::{Area, AREAS};
use crate::disks::{whole, Partition};
use crate::flow::Stop;
use crate::flow_areas::disks;
use crate::guard::Refusal;
use crate::mac::Mac;
use crate::record::Record;

fn by_uuid<'a>(parts: &'a [Partition], uuid: &str) -> Option<&'a Partition> {
    parts.iter().find(|p| p.uuid.eq_ignore_ascii_case(uuid))
}

/// The store, read afresh, and the recorded NONOS partitions still on the
/// disk, each checked by type and disk and, in the order recorded, directly
/// after the store: diskutil lists the partitions of a disk in on-disk order.
fn placed(
    parts: &[Partition],
    store_uuid: &str,
    ours: &[(String, Area)],
) -> Result<(Partition, Vec<Partition>), Stop> {
    let store = by_uuid(parts, store_uuid).ok_or(Stop::Refused(Refusal::NotThere))?.clone();
    let disk: Vec<&Partition> =
        parts.iter().filter(|p| whole(&p.device) == whole(&store.device)).collect();
    let at = disk.iter().position(|p| p.uuid == store.uuid).ok_or(Stop::Unreadable("the store"))?;
    let mut found = Vec::new();
    for (uuid, area) in ours {
        let Some(p) = by_uuid(parts, uuid) else { continue };
        let next = disk.get(at + 1 + found.len()).map(|n| n.uuid.as_str());
        let here = whole(&p.device) == whole(&store.device);
        if Area::of(&p.content) != Some(*area) || !here || next != Some(p.uuid.as_str()) {
            return Err(Stop::Refused(Refusal::NotOurs(p.device.clone())));
        }
        found.push(p.clone());
    }
    Ok((store, found))
}

/// Take the lines of `partition` off the record.
fn clear(record: &mut Record) {
    (record.store, record.store_size) = (None, None);
    AREAS.into_iter().for_each(|a| *record.area_mut(a) = None);
}

/// Remove the recorded partitions, the last first, each only as described
/// above, then grow the container of the store back and compare its size.
pub fn remove_partitions<M: Mac>(mac: &mut M, record: &mut Record) -> Result<(), Stop> {
    let Some(store_uuid) = record.store.clone() else {
        // No store, so nothing to grow back and no adjacency to hold an
        // erase to: the lines are cleared, and an area still on the disk is
        // named with the command that removes it.
        let parts = disks(mac)?;
        for u in AREAS.iter().filter_map(|&a| record.area(a).as_ref()) {
            if let Some(p) = parts.iter().find(|p| p.uuid.eq_ignore_ascii_case(u)) {
                mac.log(&format!(
                    "{} is on record with no store: erase it with \
                     `sudo diskutil eraseVolume free free {}` if it is NONOS's",
                    p.device, p.device
                ));
            }
        }
        clear(record);
        return Ok(());
    };
    let parts = disks(mac)?;
    crate::flow_unrecorded::adopt_unrecorded(mac, &parts, &store_uuid, record);
    let ours: Vec<(String, Area)> =
        AREAS.into_iter().filter_map(|a| record.area(a).clone().map(|u| (u, a))).collect();
    placed(&disks(mac)?, &store_uuid, &ours)?;
    for erase in ours.iter().rev() {
        let (_, found) = placed(&disks(mac)?, &store_uuid, &ours)?;
        let Some(p) = found.iter().find(|p| p.uuid == erase.0) else { continue };
        if !mac.run("diskutil", &["eraseVolume", "free", "free", &p.device]).ok {
            return Err(Stop::Command("diskutil eraseVolume free"));
        }
    }
    let (store, _) = placed(&disks(mac)?, &store_uuid, &[])?;
    if !mac.run("diskutil", &["apfs", "resizeContainer", &store.device, "0"]).ok {
        mac.log(&format!(
            "the NONOS partitions are gone; grow macOS back with \
             `sudo diskutil apfs resizeContainer {} 0`",
            store.device
        ));
        return Err(Stop::Command("diskutil apfs resizeContainer"));
    }
    let (now, _) = placed(&disks(mac)?, &store_uuid, &[])?;
    match record.store_size {
        Some(was) if now.size < was => {
            mac.log(&format!(
                "macOS's container is {} bytes, {was} before NONOS: grow it with \
                 `sudo diskutil apfs resizeContainer {} 0`",
                now.size, now.device
            ));
            return Err(Stop::Command("growing macOS's container back to its size"));
        }
        Some(was) => {
            mac.log(&format!("macOS's container is {} bytes ({was} before NONOS)", now.size))
        }
        None => mac.log(&format!("macOS's container is {} bytes", now.size)),
    }
    clear(record);
    Ok(())
}
