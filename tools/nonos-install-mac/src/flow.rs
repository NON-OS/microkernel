// NONOS Operating System (AGPL-3.0-or-later)
//! What every command reads first, and how it stops. The installer
//! commands, each step logged, are `prepare` (flow_prepare.rs), `stage`
//! (flow_stage.rs), `uninstall` (flow_uninstall.rs) and, in the partition
//! build, `partition` (flow_partition.rs). The default macOS group is read
//! here from the running system every time, and never named by any command
//! run.

use crate::apfs::{containers, info, Container, Info};
use crate::apfs_groups::{members, Member};
use crate::guard::Refusal;
use crate::mac::Mac;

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
    // Where macOS booted from is the answer of the root.
    Ok(Info { internal: root.internal, ..volume })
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
