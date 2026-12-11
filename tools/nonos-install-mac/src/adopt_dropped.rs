// NONOS Operating System (AGPL-3.0-or-later)
//! The half of adopt_check.rs that holds the copy of the person against those of root:
//! the copy of a line root has may be missing from the person only when what
//! it names is gone from the disk, since adopting it would drop that line
//! from the copy of the root too.

use crate::adopt_check::Disk;
use crate::disks::{whole, Partition, BOOT_TYPE, DATA_TYPE};
use crate::record::Record;

/// The copy of a line root has that the person lacks or changes, while what
/// it names is still on the disk.
pub fn dropped(user: &Record, root: &Record, d: &Disk) -> Option<String> {
    let vols: Vec<_> = d.cs.iter().flat_map(|c| &c.volumes).collect();
    let same = |a: &Option<String>, b: &Option<String>| match (a, b) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        (a, b) => a.is_none() && b.is_none(),
    };
    if let Some(u) = root.volume.as_ref().filter(|_| !same(&user.volume, &root.volume)) {
        if vols.iter().any(|v| v.uuid.eq_ignore_ascii_case(u)) {
            return Some(u.clone());
        }
    }
    if let Some(g) = root.group.as_ref().filter(|_| !same(&user.group, &root.group)) {
        if vols.iter().any(|v| d.in_group(&v.device, g)) {
            return Some(g.clone());
        }
    }
    for (mine, theirs) in
        [(&user.store, &root.store), (&user.boot, &root.boot), (&user.data, &root.data)]
    {
        if let Some(u) = theirs.as_ref().filter(|_| !same(mine, theirs)) {
            if d.part(u).is_some() {
                return Some(u.clone());
            }
        }
    }
    let store_there = root.store.as_deref().is_some_and(|u| d.part(u).is_some());
    if root.store_size.is_some() && user.store_size != root.store_size && store_there {
        return Some("store-size".into());
    }
    if user.store.is_none() {
        let shrunk = root.store_size.zip(d.macos()).is_some_and(|(n, s)| s.size < n);
        let on_disk = |p: &&Partition| {
            let nonos = [BOOT_TYPE, DATA_TYPE].iter().any(|t| p.content.eq_ignore_ascii_case(t));
            nonos && d.macos().is_some_and(|s| whole(&s.device) == whole(&p.device))
        };
        if let Some(p) = d.parts.iter().find(on_disk) {
            return Some(p.device.clone());
        }
        if shrunk {
            return Some("store-size".into());
        }
    }
    None
}
