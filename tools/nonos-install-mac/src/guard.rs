// NONOS Operating System (AGPL-3.0-or-later)
//! Every decision that names a disk, made from what diskutil said (apfs.rs)
//! and nothing else, so the tests hold them on recorded output. The NONOS
//! volume is only ever added to the container macOS runs from, never by
//! erasing or resizing; the volume group macOS runs from is never named by
//! anything this program does, install or uninstall.

use crate::apfs::{Container, Info, Volume};

/// The name of the NONOS volume; macOS names its data volume `NONOS - Data`.
pub const VOLUME_NAME: &str = "NONOS";
/// The least free space the container must have, as diskutil counts
/// bytes: the install of macOS takes most of it.
pub const MIN_FREE: u64 = 60_000_000_000;

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Time Machine names no completed backup, and none was waived.
    NoBackup,
    /// The container of the running system is not in the list of diskutil.
    NoContainer(String),
    TooLittleFree {
        free: u64,
    },
    /// A NONOS volume already exists: install once, or uninstall first.
    AlreadyThere(String),
    /// No volume named NONOS, or macOS not yet installed onto it.
    NotThere,
    NoGroupYet,
    /// The step would name the group macOS runs from.
    DefaultGroup(String),
    /// A volume to delete is not that of NONOS.
    NotOurs(String),
}

fn is_nonos(name: &str) -> bool {
    name == VOLUME_NAME || name == "NONOS - Data"
}

/// The `diskutil apfs addVolume` arguments for the NONOS volume, in the
/// container `running` (the system macOS booted) lives in.
pub fn plan_add(
    running: &Info,
    containers: &[Container],
    backup: bool,
) -> Result<Vec<String>, Refusal> {
    if !backup {
        return Err(Refusal::NoBackup);
    }
    if let Some(v) = containers.iter().flat_map(|c| &c.volumes).find(|v| is_nonos(&v.name)) {
        return Err(Refusal::AlreadyThere(v.device.clone()));
    }
    let c = containers
        .iter()
        .find(|c| c.reference == running.container)
        .ok_or_else(|| Refusal::NoContainer(running.container.clone()))?;
    if c.free < MIN_FREE {
        return Err(Refusal::TooLittleFree { free: c.free });
    }
    Ok(["apfs", "addVolume", &c.reference, "APFS", VOLUME_NAME].map(str::to_owned).to_vec())
}

/// The volume group of the NONOS install, from `diskutil info` of the NONOS
/// volume once macOS is installed onto it; refused if it is the default.
pub fn nonos_group(default_group: &str, nonos: &Info) -> Result<String, Refusal> {
    if !is_nonos(&nonos.name) {
        return Err(Refusal::NotThere);
    }
    let group = nonos.group.clone().ok_or(Refusal::NoGroupYet)?;
    if group.eq_ignore_ascii_case(default_group) {
        return Err(Refusal::DefaultGroup(group));
    }
    Ok(group)
}

/// The volumes to delete to uninstall: every volume named NONOS or NONOS -
/// Data. `group_of` gives the group of each one from `diskutil info`; a volume
/// of the default group, or none at all, stops the whole uninstall.
pub fn plan_remove<'a>(
    containers: &'a [Container],
    default_group: &str,
    group_of: impl Fn(&Volume) -> Option<String>,
) -> Result<Vec<&'a Volume>, Refusal> {
    let ours: Vec<&Volume> =
        containers.iter().flat_map(|c| &c.volumes).filter(|v| is_nonos(&v.name)).collect();
    if ours.is_empty() {
        return Err(Refusal::NotThere);
    }
    for v in &ours {
        if group_of(v).is_some_and(|g| g.eq_ignore_ascii_case(default_group)) {
            return Err(Refusal::DefaultGroup(v.device.clone()));
        }
        if v.roles.iter().any(|r| r == "Preboot" || r == "Recovery" || r == "VM") {
            return Err(Refusal::NotOurs(v.device.clone()));
        }
    }
    Ok(ours)
}
