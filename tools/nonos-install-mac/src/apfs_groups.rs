// NONOS Operating System (AGPL-3.0-or-later)
//! Which volumes belong to which APFS volume group, from `diskutil apfs
//! listVolumeGroups -plist`.

use plist::Value;

use crate::apfs::{dict, text, Unreadable};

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
