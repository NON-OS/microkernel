// NONOS Operating System (AGPL-3.0-or-later)
//! Uninstall reading of a `partition` run that stopped between adding an
//! area and recording it: the area is found by its place after the store.

use crate::area::{Area, AREAS, OLD_DATA_TYPE};
use crate::disks::{whole, Partition};
use crate::mac::Mac;
use crate::record::Record;

/// A run of `partition` stopped between an addPartition and the record of
/// what it made (a kill, a power cut) leaves a NONOS-type partition no line
/// names. `partition` records the store before it changes anything and
/// refuses beside any NONOS-type partition no record names, so with the
/// store on record, the areas directly after the store, in the order they
/// are added, can only be those of that run: each such slot left empty in
/// `record` is filled with the partition found there. An earlier build added
/// its one data area directly after the boot area.
pub fn adopt_unrecorded<M: Mac>(
    mac: &mut M,
    parts: &[Partition],
    store_uuid: &str,
    record: &mut Record,
) {
    let Some(store) = parts.iter().find(|p| p.uuid.eq_ignore_ascii_case(store_uuid)) else {
        return;
    };
    let after = parts
        .iter()
        .filter(|p| whole(&p.device) == whole(&store.device))
        .skip_while(|p| p.uuid != store.uuid)
        .skip(1);
    let mut left = &AREAS[..];
    for p in after {
        let old = p.content.eq_ignore_ascii_case(OLD_DATA_TYPE) && left.len() == AREAS.len() - 1;
        let area = match left {
            [next, rest @ ..] if p.content.eq_ignore_ascii_case(next.kind()) => {
                left = rest;
                *next
            }
            _ if old => {
                left = &[];
                Area::Data
            }
            _ => break,
        };
        let slot = record.area_mut(area);
        match slot {
            Some(u) if u.eq_ignore_ascii_case(&p.uuid) => {}
            Some(_) => break,
            None => {
                mac.log(&format!(
                    "{} ({}) follows the store unrecorded: taken as NONOS's",
                    p.device, p.uuid
                ));
                *slot = Some(p.uuid.clone());
            }
        }
    }
}
