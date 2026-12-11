// NONOS Operating System (AGPL-3.0-or-later)
//! What diskutil says about the APFS storage of the Mac, read from its -plist
//! output: `diskutil apfs list -plist` for containers and volumes, and
//! `diskutil info -plist <volume>` for the group of one volume. Nothing here runs
//! a command; mac.rs does, and the tests feed recorded output.

use plist::{Dictionary, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Volume {
    pub device: String,
    pub name: String,
    pub uuid: String,
    pub roles: Vec<String>,
    pub filevault: bool,
    pub locked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Container {
    pub reference: String,
    pub uuid: String,
    pub ceiling: u64,
    pub free: u64,
    pub volumes: Vec<Volume>,
    /// The partition the container lives on (DesignatedPhysicalStore).
    pub store: Option<String>,
}

/// One volume as `diskutil info -plist` gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub device: String,
    pub name: String,
    pub container: String,
    pub group: Option<String>,
    pub filevault: bool,
    /// Where it is mounted, when it is.
    pub mount: Option<String>,
    /// Its APFS volume UUID (VolumeUUID).
    pub uuid: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Unreadable(pub &'static str);

fn dict(bytes: &[u8]) -> Result<Dictionary, Unreadable> {
    let v =
        Value::from_reader(std::io::Cursor::new(bytes)).map_err(|_| Unreadable("not a plist"))?;
    v.into_dictionary().ok_or(Unreadable("not a dictionary"))
}

fn text(d: &Dictionary, key: &'static str) -> Result<String, Unreadable> {
    d.get(key).and_then(Value::as_string).map(str::to_owned).ok_or(Unreadable(key))
}

fn number(d: &Dictionary, key: &'static str) -> Result<u64, Unreadable> {
    d.get(key).and_then(Value::as_unsigned_integer).ok_or(Unreadable(key))
}

fn flag(d: &Dictionary, key: &str) -> bool {
    d.get(key).and_then(Value::as_boolean).unwrap_or(false)
}

fn volume(d: &Dictionary) -> Result<Volume, Unreadable> {
    let roles = d
        .get("Roles")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_string).map(str::to_owned).collect());
    Ok(Volume {
        device: text(d, "DeviceIdentifier")?,
        name: text(d, "Name")?,
        uuid: text(d, "APFSVolumeUUID")?,
        roles: roles.unwrap_or_default(),
        filevault: flag(d, "FileVault"),
        locked: flag(d, "Locked"),
    })
}

/// The containers of `diskutil apfs list -plist`.
pub fn containers(bytes: &[u8]) -> Result<Vec<Container>, Unreadable> {
    let top = dict(bytes)?;
    let list = top.get("Containers").and_then(Value::as_array).ok_or(Unreadable("Containers"))?;
    list.iter()
        .map(|c| {
            let c = c.as_dictionary().ok_or(Unreadable("a container"))?;
            let vols = c.get("Volumes").and_then(Value::as_array).ok_or(Unreadable("Volumes"))?;
            Ok(Container {
                reference: text(c, "ContainerReference")?,
                uuid: text(c, "APFSContainerUUID")?,
                ceiling: number(c, "CapacityCeiling")?,
                free: number(c, "CapacityFree")?,
                store: c
                    .get("DesignatedPhysicalStore")
                    .and_then(Value::as_string)
                    .map(str::to_owned),
                volumes: vols
                    .iter()
                    .map(|v| volume(v.as_dictionary().ok_or(Unreadable("a volume"))?))
                    .collect::<Result<_, _>>()?,
            })
        })
        .collect()
}

/// One volume of `diskutil info -plist <volume>`.
pub fn info(bytes: &[u8]) -> Result<Info, Unreadable> {
    let d = dict(bytes)?;
    Ok(Info {
        device: text(&d, "DeviceIdentifier")?,
        name: text(&d, "VolumeName")?,
        container: text(&d, "APFSContainerReference")?,
        group: d.get("APFSVolumeGroupID").and_then(Value::as_string).map(str::to_owned),
        filevault: flag(&d, "FileVault"),
        uuid: d.get("VolumeUUID").and_then(Value::as_string).map(str::to_owned),
        mount: d
            .get("MountPoint")
            .and_then(Value::as_string)
            .filter(|m| !m.is_empty())
            .map(str::to_owned),
    })
}

/// The place of a volume in a volume group, from `diskutil apfs
/// listVolumeGroups -plist`: the one list that says which volumes belong
/// to which group (`diskutil apfs list` does not).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub device: String,
    /// The UUID of the volume (DiskUUID).
    pub uuid: String,
    pub group: String,
    pub role: String,
}

/// Every group member `diskutil apfs listVolumeGroups -plist` names.
pub fn members(bytes: &[u8]) -> Result<Vec<Member>, Unreadable> {
    let top = dict(bytes)?;
    let list = top.get("Containers").and_then(Value::as_array).ok_or(Unreadable("Containers"))?;
    let mut out = Vec::new();
    for c in list {
        let c = c.as_dictionary().ok_or(Unreadable("a container"))?;
        let groups =
            c.get("VolumeGroups").and_then(Value::as_array).ok_or(Unreadable("VolumeGroups"))?;
        for g in groups {
            let g = g.as_dictionary().ok_or(Unreadable("a group"))?;
            let group = text(g, "APFSVolumeGroupUUID")?;
            let vols = g
                .get("Volumes")
                .and_then(Value::as_array)
                .ok_or(Unreadable("a group's Volumes"))?;
            for v in vols {
                let v = v.as_dictionary().ok_or(Unreadable("a group's volume"))?;
                out.push(Member {
                    device: text(v, "DeviceIdentifier")?,
                    uuid: text(v, "DiskUUID")?,
                    group: group.clone(),
                    role: text(v, "Role")?,
                });
            }
        }
    }
    Ok(out)
}
