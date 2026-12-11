// NONOS Operating System (AGPL-3.0-or-later)
//! `stage` and `uninstall` (flow.rs has `prepare`).

use crate::apfs::{info, Info};
use crate::flow::{list, plist, running, Stop, DIR};
use crate::guard::{nonos_group, plan_remove, Refusal};
use crate::mac::Mac;
use crate::recovery::{script, Target};
use crate::verify::{check, sha256_hex, Keys};

fn info_of<M: Mac>(mac: &mut M, dev: &str) -> Result<Info, Stop> {
    let raw = plist(mac, &["info", "-plist", dev], "diskutil info")?;
    info(&raw).map_err(|e| Stop::Unreadable(e.0))
}

/// Verify `object` (with the published `sha256` and its signature `bundle`)
/// before anything is written, then put it and the recoveryOS script on the
/// NONOS data volume, under DIR.
pub fn stage<M: Mac>(
    mac: &mut M,
    object: &[u8],
    sha256: &str,
    bundle: &[u8],
    keys: &Keys,
    made_by: &str,
) -> Result<String, Stop> {
    check(object, sha256, bundle, keys).map_err(Stop::Verify)?;
    let digest = sha256_hex(object);
    mac.log(&format!("boot.bin {digest}: SHA-256 and both release signatures hold"));
    let default = running(mac)?.group.ok_or(Stop::Unreadable("the running system's group"))?;
    let cs = list(mac, "now")?;
    let find = |name: &str, role: &str| {
        cs.iter()
            .flat_map(|c| &c.volumes)
            .find(|v| v.name == name && v.roles.iter().any(|r| r == role))
    };
    let system = find("NONOS", "System").ok_or(Stop::Refused(Refusal::NoGroupYet))?.device.clone();
    let data =
        find("NONOS - Data", "Data").ok_or(Stop::Refused(Refusal::NoGroupYet))?.device.clone();
    let group = nonos_group(&default, &info_of(mac, &data)?).map_err(Stop::Refused)?;
    if info_of(mac, &system)?.group.as_deref() != Some(group.as_str()) {
        return Err(Stop::Unreadable("the NONOS system and data volumes are in different groups"));
    }
    mac.log(&format!("NONOS volume group {group}; system {system}, data {data}"));
    let mut d = info_of(mac, &data)?;
    if d.mount.is_none() {
        if !mac.interactive("diskutil", &["apfs", "unlockVolume", &data]) {
            mac.run("diskutil", &["mount", &data]);
        }
        d = info_of(mac, &data)?;
    }
    let at = d.mount.ok_or(Stop::Command("mounting the NONOS data volume"))?;
    let t = Target { group: &group, system: &system, data: &data, sha256: &digest, dir: DIR };
    let text = script(&t, made_by).ok_or(Stop::Script)?;
    let dir = format!("{at}/{DIR}");
    if !mac.run("mkdir", &["-p", &dir]).ok
        || !mac.write(&format!("{dir}/boot.bin"), object, false)
        || !mac.write(&format!("{dir}/recovery.sh"), text.as_bytes(), true)
    {
        return Err(Stop::Command("writing to the NONOS data volume"));
    }
    mac.log(&format!("in NONOS's recoveryOS (1TR), run: sh \"{dir}/recovery.sh\""));
    Ok(group)
}

/// Delete every NONOS volume, refusing if any is in the default group.
pub fn uninstall<M: Mac>(mac: &mut M) -> Result<(), Stop> {
    let default = running(mac)?.group.ok_or(Stop::Unreadable("the running system's group"))?;
    let cs = list(mac, "before")?;
    let mut groups = Vec::new();
    for v in cs.iter().flat_map(|c| &c.volumes) {
        groups.push((v.device.clone(), info_of(mac, &v.device)?.group));
    }
    let group_of = |v: &crate::apfs::Volume| groups.iter().find(|g| g.0 == v.device)?.1.clone();
    let doomed = plan_remove(&cs, &default, group_of).map_err(Stop::Refused)?;
    for v in doomed {
        if !mac.run("diskutil", &["apfs", "deleteVolume", &v.device]).ok {
            return Err(Stop::Command("diskutil apfs deleteVolume"));
        }
    }
    list(mac, "after")?;
    Ok(())
}
