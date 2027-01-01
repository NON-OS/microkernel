// NONOS Operating System (AGPL-3.0-or-later)
//! Every decision that names a disk, made from what diskutil said (apfs.rs)
//! and nothing else, so the tests hold them on recorded output. The NONOS
//! volume is only ever added to the container macOS runs from, never by
//! erasing or resizing; the volume group macOS runs from is never named by
//! anything this program does, install or uninstall.

use crate::apfs::{Container, Info, Volume};
use crate::record::Record;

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
    /// No record of what the installer made: nothing is removed by name.
    NoRecord,
    /// The default group or its volumes read differently after a step.
    DefaultChanged,
    /// The record names the store of macOS: its container was shrunk for NONOS
    /// already, so another shrink waits for uninstall to grow it back.
    #[cfg(feature = "partition")]
    ShrunkAlready(String),
    /// macOS runs from a removable or external disk: its container is never
    /// the one shrunk.
    #[cfg(feature = "partition")]
    NotInternal(String),
    /// A volume of the container of macOS is locked, or FileVault is being turned
    /// on or off in it: the container is not resized until that ends.
    #[cfg(feature = "partition")]
    Encrypting(String),
    /// The disk around the store of macOS is not the layout of Apple (layout.rs).
    #[cfg(feature = "partition")]
    NotAppleLayout(String),
    /// The Mac runs on its battery (preflight.rs).
    #[cfg(feature = "partition")]
    OnBattery,
    /// A Time Machine backup is running, or tmutil cannot say (preflight.rs).
    #[cfg(feature = "partition")]
    BackupRunning,
    /// the store of macOS has another device name than when it was read: the disk
    /// changed under the run, and nothing is resized by a stale name.
    #[cfg(feature = "partition")]
    StoreMoved(String),
    /// The record names NONOS partitions, and this build has no code to
    /// erase them: the partition build uninstall removes them.
    PartitionsNeedTheirBuild,
    /// The person copy of the install record and root are not the same
    /// record (records.rs): nothing is done on either.
    RecordsDiffer,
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

/// What uninstall removes: the recorded group whole, or, before macOS
/// was installed onto it, the one volume `prepare` added, by its UUID.
#[derive(Debug, PartialEq, Eq)]
pub enum Removal {
    Group(String),
    Volume(String),
    /// What the record names is no longer there (deleted from Disk Utility,
    /// or by an uninstall that stopped later): nothing to delete, and the
    /// rest of the uninstall goes on.
    Gone,
}

const SHARED: [&str; 3] = ["Preboot", "Recovery", "VM"];

/// Exactly what `record` names, never selected by name: a group that is not
/// the default and whose every volume is NONOS or NONOS - Data in no shared
/// role, or the added volume while it is in no group. `group_of` gives
/// the group of a volume from `diskutil info`.
pub fn plan_remove(
    record: &Record,
    containers: &[Container],
    default_group: &str,
    group_of: impl Fn(&Volume) -> Option<String>,
) -> Result<Removal, Refusal> {
    let all: Vec<&Volume> = containers.iter().flat_map(|c| &c.volumes).collect();
    let added =
        record.volume.as_ref().and_then(|u| all.iter().find(|v| v.uuid.eq_ignore_ascii_case(u)));
    // In no group, it goes only as `prepare` made it.
    let alone = |v: &Volume| match v.name == VOLUME_NAME && v.roles.is_empty() {
        true => Ok(Removal::Volume(v.uuid.clone())),
        false => Err(Refusal::NotOurs(v.device.clone())),
    };
    let group = match (&record.group, added) {
        (Some(g), _) => g.clone(),
        (None, Some(v)) => match group_of(v) {
            Some(g) => g,
            None => return alone(v),
        },
        (None, None) if record.volume.is_some() => return Ok(Removal::Gone),
        (None, None) => return Err(Refusal::NoRecord),
    };
    if group.eq_ignore_ascii_case(default_group) {
        return Err(Refusal::DefaultGroup(group));
    }
    let members: Vec<&&Volume> = all
        .iter()
        .filter(|v| group_of(v).is_some_and(|g| g.eq_ignore_ascii_case(&group)))
        .collect();
    if members.is_empty() {
        // The group is not listed; the volume on record may still be there.
        return match added {
            None => Ok(Removal::Gone),
            Some(v) if group_of(v).is_none() => alone(v),
            Some(v) => Err(Refusal::NotOurs(v.device.clone())),
        };
    }
    for v in members {
        if !is_nonos(&v.name) || v.roles.iter().any(|r| SHARED.contains(&r.as_str())) {
            return Err(Refusal::NotOurs(v.device.clone()));
        }
    }
    Ok(Removal::Group(group))
}
