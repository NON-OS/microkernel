// NONOS Operating System (AGPL-3.0-or-later)
//! The one disk layout `partition` changes: those of Apple, as a Mac with macOS
//! alone leaves it and as the M5 recording shows it. The disk of the store holds
//! the iSC container, macOS container and the Recovery container, in that
//! order and nothing else; the container of macOS lives on that one store and
//! spans all of it. Anything else (the partitions of another OS, a container
//! that does not fill its store or is on several) is refused before anything
//! changes: the shrink and the adds are worked out for this layout only. Free
//! space between two partitions is not seen here.

use crate::apfs::Container;
use crate::disks::{whole, Partition};

const ISC: &str = "Apple_APFS_ISC";
const APFS: &str = "Apple_APFS";
const RECOVERY: &str = "Apple_APFS_Recovery";

/// Why the disk around `store`, macOS container `c` physical store, is
/// not the layout of Apple; None when it is.
pub fn not_apple(c: &Container, store: &Partition, parts: &[Partition]) -> Option<String> {
    if c.stores != 1 {
        return Some(format!("macOS's container lives on {} physical stores", c.stores));
    }
    if c.ceiling != store.size {
        return Some(format!(
            "macOS's container spans {} bytes of its {}-byte store",
            c.ceiling, store.size
        ));
    }
    let disk = whole(&store.device);
    let on_disk: Vec<&Partition> = parts.iter().filter(|p| whole(&p.device) == disk).collect();
    let kinds: Vec<&str> = on_disk.iter().map(|p| p.content.as_str()).collect();
    if kinds != [ISC, APFS, RECOVERY] || on_disk[1].device != store.device {
        return Some(format!("{disk} holds {kinds:?}, not iSC, macOS's container and Recovery"));
    }
    None
}
