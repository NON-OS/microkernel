// NONOS Operating System (AGPL-3.0-or-later)
//! The three commands of the installer, in order, each step logged: `prepare`
//! adds the NONOS volume, `stage` verifies the first stage and writes it and
//! the recoveryOS script onto the NONOS data volume, `uninstall` deletes the
//! NONOS volumes. The default macOS group is read from the running system
//! every time and never named by any command run.

use crate::apfs::{containers, info, members, Container, Info, Member};
use crate::guard::{plan_add, Refusal, VOLUME_NAME};
use crate::mac::Mac;
use crate::record::{parse, render, Record};

pub const DIR: &str = "nonos-install";

#[derive(Debug, PartialEq, Eq)]
pub enum Stop {
    Command(&'static str),
    Unreadable(&'static str),
    Refused(Refusal),
    Verify(crate::verify::Refused),
    Script,
}

pub(crate) fn plist<M: Mac>(
    mac: &mut M,
    args: &[&str],
    what: &'static str,
) -> Result<Vec<u8>, Stop> {
    let r = mac.run("diskutil", args);
    if r.ok {
        Ok(r.out)
    } else {
        Err(Stop::Command(what))
    }
}

/// The volume macOS runs from. From macOS 11 the root is the System
/// volume sealed snapshot (disk3s3s1); where the snapshot names no group,
/// its parent volume in the same container is asked.
pub(crate) fn running<M: Mac>(mac: &mut M) -> Result<Info, Stop> {
    let raw = plist(mac, &["info", "-plist", "/"], "diskutil info /")?;
    let root = info(&raw).map_err(|e| Stop::Unreadable(e.0))?;
    if root.group.is_some() {
        return Ok(root);
    }
    let parent =
        snapshot_parent(&root.device).ok_or(Stop::Unreadable("the running system's group"))?;
    let raw = plist(mac, &["info", "-plist", &parent], "diskutil info of the root's volume")?;
    let volume = info(&raw).map_err(|e| Stop::Unreadable(e.0))?;
    if volume.container != root.container || volume.group.is_none() {
        return Err(Stop::Unreadable("the running system's group"));
    }
    Ok(volume)
}

/// The volume a snapshot device is of: disk3s3s1 is that of disk3s3.
pub(crate) fn snapshot_parent(device: &str) -> Option<String> {
    let rest = device.strip_prefix("disk")?;
    let parts: Vec<&str> = rest.split('s').collect();
    let digits = |p: &&str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    (parts.len() == 3 && parts.iter().all(digits)).then(|| format!("disk{}s{}", parts[0], parts[1]))
}

pub(crate) fn list<M: Mac>(mac: &mut M, when: &str) -> Result<Vec<Container>, Stop> {
    let raw = plist(mac, &["apfs", "list", "-plist"], "diskutil apfs list")?;
    let cs = containers(&raw).map_err(|e| Stop::Unreadable(e.0))?;
    mac.log(&format!("APFS volumes {when}:"));
    for c in &cs {
        for v in &c.volumes {
            mac.log(&format!(
                "  {} {:<24} {} {}",
                c.reference,
                v.name,
                v.device,
                v.roles.join(",")
            ));
        }
    }
    Ok(cs)
}

/// Every volume group member (apfs.rs `members`).
pub(crate) fn groups<M: Mac>(mac: &mut M) -> Result<Vec<Member>, Stop> {
    let raw =
        plist(mac, &["apfs", "listVolumeGroups", "-plist"], "diskutil apfs listVolumeGroups")?;
    members(&raw).map_err(|e| Stop::Unreadable(e.0))
}

/// The group a volume belongs to, if any.
pub(crate) fn group_of(members: &[Member], device: &str) -> Option<String> {
    members.iter().find(|m| m.device == device).map(|m| m.group.clone())
}

/// What diskutil says of the group of macOS: the volume of the running system, and
/// every volume in that group with its UUID, role and name. `prepare` holds
/// it unchanged across addVolume.
pub(crate) fn default_view<M: Mac>(mac: &mut M, cs: &[Container]) -> Result<Vec<String>, Stop> {
    let sys = running(mac)?;
    let group = sys.group.clone().ok_or(Stop::Unreadable("the running system's group"))?;
    let mut view = vec![format!("{} {} {} {group}", sys.device, sys.name, sys.container)];
    for m in groups(mac)?.iter().filter(|m| m.group.eq_ignore_ascii_case(&group)) {
        let name = cs
            .iter()
            .flat_map(|c| &c.volumes)
            .find(|v| v.device == m.device)
            .map(|v| v.name.as_str());
        view.push(format!("{} {} {} {} {}", m.device, m.uuid, m.role, name.unwrap_or("?"), group));
    }
    Ok(view)
}

/// Add the NONOS volume, and record it in `record_at`. `waived` is the
/// person explicit word that they have no Time Machine backup and go on.
pub fn prepare<M: Mac>(mac: &mut M, waived: bool, record_at: &str) -> Result<(), Stop> {
    let recorded = mac.read(record_at).and_then(|r| parse(&r));
    if recorded.as_ref().is_some_and(|r| r.volume.is_some() || r.group.is_some()) {
        return Err(Stop::Refused(Refusal::AlreadyThere(record_at.to_owned())));
    }
    let sys = running(mac)?;
    let default = sys.group.clone().ok_or(Stop::Unreadable("the running system's group"))?;
    mac.log(&format!(
        "macOS runs from {} in {}, volume group {default}",
        sys.device, sys.container
    ));
    let backup = mac.run("tmutil", &["latestbackup"]);
    let backed = backup.ok && !backup.out.iter().all(u8::is_ascii_whitespace);
    mac.log(if backed {
        "Time Machine has a completed backup"
    } else {
        "no Time Machine backup found"
    });
    if !backed && waived {
        mac.log("going on without a backup, as the person said");
    }
    let before = list(mac, "before")?;
    let args = plan_add(&sys, &before, backed || waived).map_err(Stop::Refused)?;
    let view = default_view(mac, &before)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let add_ok = mac.run("diskutil", &args).ok;
    // From here the volume may exist, even if addVolume reported a failure:
    // it is recorded first, so uninstall can remove it whatever stops
    // prepare after; if it cannot be recorded, the person is told exactly
    // how to remove it.
    let (added, after) = match record_added(mac, &before, record_at) {
        Ok(found) => found,
        Err(Stop::Unreadable("the added NONOS volume")) if !add_ok => {
            mac.log("addVolume failed and made no NONOS volume: nothing changed");
            return Err(Stop::Command("diskutil apfs addVolume"));
        }
        Err(stop) => {
            mac.log(&format!("the NONOS volume was added but not recorded ({stop:?})."));
            mac.log("remove it by hand: in `diskutil apfs list`, the volume named NONOS with no");
            mac.log("volume group is it; run `diskutil apfs deleteVolume <its APFS Volume UUID>`.");
            return Err(stop);
        }
    };
    mac.log(&format!("added {added}, recorded in {record_at}"));
    if !add_ok {
        mac.log(&format!("addVolume reported a failure, yet made {added}: stopping."));
        mac.log(&format!(
            "`nonos-install-mac uninstall`, or `diskutil apfs deleteVolume {added}`, removes it."
        ));
        return Err(Stop::Command("diskutil apfs addVolume"));
    }
    if default_view(mac, &after)? != view {
        mac.log("macOS's volume group reads differently after addVolume: stopping.");
        mac.log("the NONOS volume is recorded: `nonos-install-mac uninstall` removes it.");
        return Err(Stop::Refused(Refusal::DefaultChanged));
    }
    mac.log("next: install macOS onto NONOS, then run `nonos-install-mac stage`");
    Ok(())
}

/// Find the volume addVolume made (named NONOS, absent from `before`) and
/// record it; its UUID, and the volumes as they now are.
fn record_added<M: Mac>(
    mac: &mut M,
    before: &[Container],
    record_at: &str,
) -> Result<(String, Vec<Container>), Stop> {
    let now = list(mac, "after")?;
    let known = |u: &str| before.iter().flat_map(|c| &c.volumes).any(|v| v.uuid == u);
    let added =
        now.iter().flat_map(|c| &c.volumes).find(|v| v.name == VOLUME_NAME && !known(&v.uuid));
    let uuid = added.ok_or(Stop::Unreadable("the added NONOS volume"))?.uuid.clone();
    let kept = mac.read(record_at).and_then(|r| parse(&r)).unwrap_or_default();
    let record = Record { volume: Some(uuid.clone()), group: None, ..kept };
    if !mac.write(record_at, render(&record).as_bytes(), false) {
        mac.log(&format!(
            "the added volume is {uuid}: `diskutil apfs deleteVolume {uuid}` removes it"
        ));
        return Err(Stop::Command("writing the install record"));
    }
    Ok((uuid, now))
}
