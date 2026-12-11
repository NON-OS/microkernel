// NONOS Operating System (AGPL-3.0-or-later)
//! `stage` and `uninstall` (flow.rs has `prepare`).

use crate::apfs::{info, Info};
use crate::flow::{group_of, groups, list, plist, running, Stop, DIR};
use crate::guard::{nonos_group, plan_remove, Refusal, Removal};
use crate::mac::Mac;
use crate::record::{parse, render};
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
    record_at: &str,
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
    let system = find("NONOS", "System").ok_or(Stop::Refused(Refusal::NoGroupYet))?;
    let data = find("NONOS - Data", "Data").ok_or(Stop::Refused(Refusal::NoGroupYet))?;
    // The volume prepare added became one of the two when macOS was
    // installed onto it; anything else named NONOS is not this install.
    let mut record =
        mac.read(record_at).and_then(|r| parse(&r)).ok_or(Stop::Refused(Refusal::NoRecord))?;
    let added = record.volume.clone().ok_or(Stop::Refused(Refusal::NoRecord))?;
    if ![&system.uuid, &data.uuid].iter().any(|u| u.eq_ignore_ascii_case(&added)) {
        return Err(Stop::Refused(Refusal::NotOurs(data.device.clone())));
    }
    let (system_uuid, data_uuid) = (system.uuid.clone(), data.uuid.clone());
    let (system, data) = (system.device.clone(), data.device.clone());
    let ms = groups(mac)?;
    let mut data_info = info_of(mac, &data)?;
    data_info.group = group_of(&ms, &data);
    let group = nonos_group(&default, &data_info).map_err(Stop::Refused)?;
    if group_of(&ms, &system).as_deref() != Some(group.as_str()) {
        return Err(Stop::Unreadable("the NONOS system and data volumes are in different groups"));
    }
    mac.log(&format!("NONOS volume group {group}; system {system}, data {data}"));
    record.group = Some(group.clone());
    if !mac.write(record_at, render(&record).as_bytes(), false) {
        return Err(Stop::Command("writing the install record"));
    }
    let mut d = info_of(mac, &data)?;
    if d.mount.is_none() {
        if !mac.interactive("diskutil", &["apfs", "unlockVolume", &data]) {
            mac.run("diskutil", &["mount", &data]);
        }
        d = info_of(mac, &data)?;
    }
    // Unlocking or mounting may have brought a different volume up under
    // that device: it must still be the data volume of NONOS, by name, group
    // and UUID, before anything is written to it.
    let same = d.name == "NONOS - Data"
        && d.group.as_deref().is_some_and(|g| g.eq_ignore_ascii_case(&group))
        && d.uuid.as_deref().is_some_and(|u| u.eq_ignore_ascii_case(&data_uuid));
    if !same {
        return Err(Stop::Refused(Refusal::NotOurs(data.clone())));
    }
    let at = d.mount.ok_or(Stop::Command("mounting the NONOS data volume"))?;
    let t =
        Target { group: &group, system: &system_uuid, data: &data_uuid, sha256: &digest, dir: DIR };
    let text = script(&t, made_by).ok_or(Stop::Script)?;
    let dir = format!("{at}/{DIR}");
    if !mac.make_dir(&dir)
        || !mac.write_on(&data, &format!("{dir}/boot.bin"), object, false)
        || !mac.write_on(&data, &format!("{dir}/recovery.sh"), text.as_bytes(), true)
        || !mac.write_on(
            &data,
            &format!("{dir}/install-record.txt"),
            render(&record).as_bytes(),
            false,
        )
    {
        return Err(Stop::Command("writing to the NONOS data volume"));
    }
    let script_sha = sha256_hex(text.as_bytes());
    mac.log(&format!("recovery.sh SHA-256 {script_sha}: write it down."));
    mac.log("in NONOS's recoveryOS (1TR), check it first: shasum -a 256 (or openssl dgst -sha256) on it");
    mac.log(&format!("must print {script_sha}; then run: sh \"{dir}/recovery.sh\""));
    Ok(group)
}

/// Remove exactly what `record_at` records: the NONOS group whole with
/// `diskutil apfs deleteVolumeGroup`, or the added volume alone if macOS
/// was never installed onto it (guard.rs `plan_remove`).
pub fn uninstall<M: Mac>(mac: &mut M, record_at: &str) -> Result<(), Stop> {
    let mut record =
        mac.read(record_at).and_then(|r| parse(&r)).ok_or(Stop::Refused(Refusal::NoRecord))?;
    let volumes = record.volume.is_some() || record.group.is_some();
    if !volumes && record.store.is_none() {
        return Err(Stop::Refused(Refusal::NoRecord));
    }
    // Refused before anything is removed, so the record stays whole.
    if cfg!(not(feature = "partition")) && record.store.is_some() {
        mac.log(
            "the record names NONOS partitions beside macOS; this build cannot erase them: \
             run the uninstall of the build that made them (the partition feature)",
        );
        return Err(Stop::Refused(Refusal::PartitionsNeedTheirBuild));
    }
    let default = running(mac)?.group.ok_or(Stop::Unreadable("the running system's group"))?;
    mac.log(&format!("macOS's volume group {default}; the record: {}", render(&record).trim()));
    if volumes {
        let cs = list(mac, "before")?;
        let ms = groups(mac)?;
        let in_group = |v: &crate::apfs::Volume| group_of(&ms, &v.device);
        let removal = plan_remove(&record, &cs, &default, in_group).map_err(Stop::Refused)?;
        let ran = match &removal {
            Removal::Group(g) => mac.run("diskutil", &["apfs", "deleteVolumeGroup", g]),
            Removal::Volume(uuid) => mac.run("diskutil", &["apfs", "deleteVolume", uuid]),
        };
        if !ran.ok {
            return Err(Stop::Command("diskutil apfs delete"));
        }
        // Only a group ever held a system recoveryOS made a policy for.
        if let Removal::Group(g) = &removal {
            crate::boot_policy::after_removal(mac, g);
        }
        (record.volume, record.group) = (None, None);
        if !mac.write(record_at, render(&record).as_bytes(), false) {
            return Err(Stop::Command("writing the install record"));
        }
    }
    #[cfg(feature = "partition")]
    crate::flow_unpartition::remove_partitions(mac, &mut record)?;
    list(mac, "after")?;
    if !mac.write(record_at, render(&record).as_bytes(), false) {
        return Err(Stop::Command("clearing the install record"));
    }
    Ok(())
}
