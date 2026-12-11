// NONOS Operating System (AGPL-3.0-or-later)
//! Whether a person copy of the install record may become root copy
//! (adopt.rs), held against the disk as it is now and against root copy
//! when one is there. The first line that fails is named.
//!
//! - The group is never that of macOS, and each of its volumes is NONOS or
//!   NONOS - Data.
//! - The added volume, while there with no group of its own, is adopted
//!   only when root copy names the same UUID: a volume renamed NONOS is
//!   never taken for those of the installer.
//! - The store is the physical store of the container of macOS, and its
//!   recorded size is not below what the store holds now.
//! - The boot and data areas, while there, are of their NONOS type on the
//!   the disk of the store.
//! - The copy of every line root has is in the copy of the person, unless what it
//!   names is gone from the disk; and without a store line, macOS store
//!   must be back to the recorded size of the root with no NONOS-type partition on
//!   its disk.

use crate::apfs::Container;
use crate::apfs_groups::Member;
use crate::disks::{whole, Partition, BOOT_TYPE, DATA_TYPE};
use crate::flow::group_of;
use crate::record::Record;

const NAMES: [&str; 2] = ["NONOS", "NONOS - Data"];

/// The disk as it is now.
pub struct Disk<'a> {
    pub cs: &'a [Container],
    pub ms: &'a [Member],
    pub parts: &'a [Partition],
    pub default_group: &'a str,
    /// The device of macOS container physical store.
    pub macos_store: Option<&'a str>,
}

impl Disk<'_> {
    pub fn part(&self, u: &str) -> Option<&Partition> {
        self.parts.iter().find(|p| p.uuid.eq_ignore_ascii_case(u))
    }
    pub fn in_group(&self, device: &str, g: &str) -> bool {
        group_of(self.ms, device).is_some_and(|m| m.eq_ignore_ascii_case(g))
    }
    pub fn macos(&self) -> Option<&Partition> {
        self.parts.iter().find(|p| Some(p.device.as_str()) == self.macos_store)
    }
}

/// None if `user` may be adopted, else the first device or UUID that
/// stops it.
pub fn refusal(user: &Record, root: Option<&Record>, d: &Disk) -> Option<String> {
    on_disk(user, root, d).or_else(|| root.and_then(|r| crate::adopt_dropped::dropped(user, r, d)))
}

fn on_disk(r: &Record, root: Option<&Record>, d: &Disk) -> Option<String> {
    let vols: Vec<_> = d.cs.iter().flat_map(|c| &c.volumes).collect();
    if let Some(g) = &r.group {
        if g.eq_ignore_ascii_case(d.default_group) {
            return Some(g.clone());
        }
        let other =
            vols.iter().find(|v| d.in_group(&v.device, g) && !NAMES.contains(&v.name.as_str()));
        if let Some(v) = other {
            return Some(v.device.clone());
        }
    }
    if let Some(v) =
        r.volume.as_ref().and_then(|u| vols.iter().find(|v| v.uuid.eq_ignore_ascii_case(u)))
    {
        let grouped = group_of(d.ms, &v.device).is_some();
        let roots =
            root.and_then(|x| x.volume.as_ref()).is_some_and(|u| u.eq_ignore_ascii_case(&v.uuid));
        if !NAMES.contains(&v.name.as_str()) || (!grouped && !roots) {
            return Some(v.device.clone());
        }
    }
    let store = match &r.store {
        Some(u) => match d.part(u) {
            Some(p) if Some(p.device.as_str()) == d.macos_store => Some(p),
            _ => return Some(u.clone()),
        },
        None => None,
    };
    if let (Some(s), Some(size)) = (store, r.store_size) {
        if size < s.size {
            return Some(format!("store-size {size}"));
        }
    }
    for (u, kind) in [(&r.boot, BOOT_TYPE), (&r.data, DATA_TYPE)] {
        let Some(p) = u.as_deref().and_then(|u| d.part(u)) else { continue };
        let disk = store.map(|s| whole(&s.device));
        if !p.content.eq_ignore_ascii_case(kind) || disk != Some(whole(&p.device)) {
            return Some(p.device.clone());
        }
    }
    None
}
