// NONOS Operating System (AGPL-3.0-or-later)
//! `uninstall --adopt-user-record`: when root copy of the install record
//! is missing or differs (records.rs), the copy of the person is held against
//! the disk as it is now, and only if every line of it names what the
//! installer makes is it written as the copy of the root too, so that uninstall can
//! go on. A line naming something no longer there is accepted, as
//! uninstall counts it removed; a line naming anything else stops it, and
//! so does the copy of a line root has that the person has dropped
//! (adopt_check.rs). Where the person has none, or an empty one, as after a
//! kill between the two writes of a first record, the copy of the root is
//! held against the disk the same way and written as theirs.

use crate::adopt_check::{refusal, Disk};
use crate::disks::partitions;
use crate::flow::{groups, list, plist, running, Stop};
use crate::guard::Refusal;
use crate::mac::Mac;
use crate::record::{parse, Record};
use crate::records::ROOT_RECORD;

/// Hold the copy of the person at `at` against the disk and, if it names only
/// what the installer makes, write it as the copy of the root too.
pub fn adopt<M: Mac>(mac: &mut M, at: &str) -> Result<(), Stop> {
    // the copy of the root, when it is there and readable, is held to as well.
    let root = mac.read(ROOT_RECORD).as_deref().and_then(parse);
    let user = mac.read(at);
    let named = root.clone().filter(|r| *r != Record::default());
    let alone = named.filter(|_| user.as_ref().is_none_or(Vec::is_empty));
    let (from, to) = if alone.is_some() { (ROOT_RECORD, "yours") } else { (at, "root's copy") };
    let r = alone.or_else(|| user.as_deref().and_then(parse));
    let r = r.ok_or(Stop::Refused(Refusal::NoRecord))?;
    let sys = running(mac)?;
    let default = sys.group.clone().ok_or(Stop::Unreadable("the running system's group"))?;
    let cs = list(mac, "now")?;
    let ms = groups(mac)?;
    let raw = plist(mac, &["list", "-plist"], "diskutil list")?;
    let parts = partitions(&raw).map_err(|e| Stop::Unreadable(e.0))?;
    let macos = cs.iter().find(|c| c.reference == sys.container).and_then(|c| c.store.clone());
    let d = Disk {
        cs: &cs,
        ms: &ms,
        parts: &parts,
        default_group: &default,
        macos_store: macos.as_deref(),
    };
    if let Some(bad) = refusal(&r, root.as_ref(), &d) {
        mac.log(&format!("{from} names {bad}, which is not the installer's: not adopted"));
        return Err(Stop::Refused(Refusal::NotOurs(bad)));
    }
    if !crate::records::save(mac, at, &r) {
        return Err(Stop::Command("writing the install record"));
    }
    mac.log(&format!("{from} holds against the disk: adopted as {to}"));
    Ok(())
}
