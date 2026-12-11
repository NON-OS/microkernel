// NONOS Operating System (AGPL-3.0-or-later)
//! Uninstall reading of a `partition` run that stopped between adding an
//! area and recording it: the area is found by its place after the store.

use crate::disks::{whole, Partition, BOOT_TYPE, DATA_TYPE};
use crate::mac::Mac;
use crate::record::Record;

/// A run of `partition` stopped between an addPartition and the record of
/// what it made (a kill, a power cut) leaves a NONOS-type partition no line
/// names. `partition` records the store before it changes anything and
/// refuses beside any NONOS-type partition no record names, so with the
/// store on record, the boot area directly after the store and the data
/// area directly after it can only be that of that run: each such slot left
/// empty in `record` is filled with the partition found there.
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
    for (p, kind) in after.zip([BOOT_TYPE, DATA_TYPE]) {
        let slot = if kind == BOOT_TYPE { &mut record.boot } else { &mut record.data };
        if !p.content.eq_ignore_ascii_case(kind) {
            break;
        }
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
