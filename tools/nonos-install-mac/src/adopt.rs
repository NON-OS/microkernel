// NONOS Operating System (AGPL-3.0-or-later)
//! `uninstall --adopt-user-record`: when root copy of the install record
//! is missing or differs (records.rs), the copy of the person is held against
//! the disk as it is now, and only if every line of it names what the
//! installer makes is it written as the copy of the root too, so that uninstall can
//! go on. A line naming something no longer there is accepted, as
//! uninstall counts it removed; a line naming anything else stops it:
//!
//! - the group is never that of macOS, and each of its volumes is NONOS or
//!   NONOS - Data;
//! - the added volume, while there, is a NONOS volume;
//! - the store is the physical store of the container macOS runs from;
//! - the boot and data areas, while there, are of their NONOS type, on the
//!   the disk of the store.

use crate::apfs::Container;
use crate::apfs_groups::Member;
use crate::disks::{partitions, whole, Partition, BOOT_TYPE, DATA_TYPE};
use crate::flow::{group_of, groups, list, plist, running, Stop};
use crate::guard::Refusal;
use crate::mac::Mac;
use crate::record::{parse, Record};

const NAMES: [&str; 2] = ["NONOS", "NONOS - Data"];

/// Whether `r` names only what the installer makes, on this disk now:
/// None if so, else the first device or UUID that is not.
pub fn mismatch(
    r: &Record,
    cs: &[Container],
    ms: &[Member],
    parts: &[Partition],
    default_group: &str,
    macos_store: Option<&str>,
) -> Option<String> {
    let vols: Vec<_> = cs.iter().flat_map(|c| &c.volumes).collect();
    if let Some(g) = &r.group {
        if g.eq_ignore_ascii_case(default_group) {
            return Some(g.clone());
        }
        let in_group = |d: &str| group_of(ms, d).is_some_and(|m| m.eq_ignore_ascii_case(g));
        let other = vols.iter().find(|v| in_group(&v.device) && !NAMES.contains(&v.name.as_str()));
        if let Some(v) = other {
            return Some(v.device.clone());
        }
    }
    if let Some(u) = &r.volume {
        let v = vols.iter().find(|v| v.uuid.eq_ignore_ascii_case(u));
        if let Some(v) = v.filter(|v| !NAMES.contains(&v.name.as_str())) {
            return Some(v.device.clone());
        }
    }
    let by_uuid = |u: &str| parts.iter().find(|p| p.uuid.eq_ignore_ascii_case(u));
    let store = match &r.store {
        Some(u) => match by_uuid(u) {
            Some(p) if Some(p.device.as_str()) == macos_store => Some(p),
            _ => return Some(u.clone()),
        },
        None => None,
    };
    for (u, kind) in [(&r.boot, BOOT_TYPE), (&r.data, DATA_TYPE)] {
        let Some(p) = u.as_deref().and_then(by_uuid) else { continue };
        let disk = store.map(|s| whole(&s.device));
        if !p.content.eq_ignore_ascii_case(kind) || disk != Some(whole(&p.device)) {
            return Some(p.device.clone());
        }
    }
    None
}

/// Hold the copy of the person at `at` against the disk and, if it names only
/// what the installer makes, write it as the copy of the root too.
pub fn adopt<M: Mac>(mac: &mut M, at: &str) -> Result<(), Stop> {
    let r = mac.read(at).as_deref().and_then(parse).ok_or(Stop::Refused(Refusal::NoRecord))?;
    let sys = running(mac)?;
    let default = sys.group.clone().ok_or(Stop::Unreadable("the running system's group"))?;
    let cs = list(mac, "now")?;
    let ms = groups(mac)?;
    // The partitions are read only for a record that names any.
    let parts = if r.store.is_some() || r.boot.is_some() || r.data.is_some() {
        let raw = plist(mac, &["list", "-plist"], "diskutil list")?;
        partitions(&raw).map_err(|e| Stop::Unreadable(e.0))?
    } else {
        Vec::new()
    };
    let macos = cs.iter().find(|c| c.reference == sys.container).and_then(|c| c.store.clone());
    if let Some(bad) = mismatch(&r, &cs, &ms, &parts, &default, macos.as_deref()) {
        mac.log(&format!("{at} names {bad}, which is not the installer's: not adopted"));
        return Err(Stop::Refused(Refusal::NotOurs(bad)));
    }
    if !crate::records::save(mac, at, &r) {
        return Err(Stop::Command("writing the install record"));
    }
    mac.log(&format!("{at} holds against the disk: adopted as root's copy"));
    Ok(())
}
