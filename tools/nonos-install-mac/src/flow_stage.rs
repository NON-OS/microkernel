// NONOS Operating System (AGPL-3.0-or-later)
//! `stage`: boot.bin checked against its SHA-256 and both signatures before
//! anything is written, the NONOS group found and recorded, and boot.bin,
//! the recoveryOS script and a copy of the record written onto the NONOS
//! data volume alone.

use crate::apfs::{info, Info};
use crate::flow::{group_of, groups, list, plist, running, Stop, DIR};
use crate::flow_firmware;
use crate::guard::{nonos_group, Refusal};
use crate::mac::Mac;
use crate::record::render;
use crate::recovery::{script, Target};
use crate::verify::{check, sha256_hex, Keys};

#[path = "macho.rs"]
pub(crate) mod macho;

fn info_of<M: Mac>(mac: &mut M, dev: &str) -> Result<Info, Stop> {
    let raw = plist(mac, &["info", "-plist", dev], "diskutil info")?;
    info(&raw).map_err(|e| Stop::Unreadable(e.0))
}

/// A release as fetched: `object`, its published `sha256`, its signature
/// `bundle`, and the keys it is held to.
struct Release<'a> {
    object: &'a [u8],
    sha256: &'a str,
    bundle: &'a [u8],
    keys: &'a Keys<'a>,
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
    put(mac, &Release { object, sha256, bundle, keys }, false, made_by, record_at)
}

/// As `stage`, with the trackpad firmware of the macOS running behind the
/// verified object in the Mach-O (flow_firmware.rs), when macOS gives it.
pub fn stage_with_trackpad<M: Mac>(
    mac: &mut M,
    object: &[u8],
    sha256: &str,
    bundle: &[u8],
    keys: &Keys,
    made_by: &str,
    record_at: &str,
) -> Result<String, Stop> {
    put(mac, &Release { object, sha256, bundle, keys }, true, made_by, record_at)
}

fn put<M: Mac>(
    mac: &mut M,
    release: &Release,
    trackpad: bool,
    made_by: &str,
    record_at: &str,
) -> Result<String, Stop> {
    let &Release { object, sha256, bundle, keys } = release;
    check(object, sha256, bundle, keys).map_err(Stop::Verify)?;
    let digest = sha256_hex(object);
    mac.log(&format!("boot.bin {digest}: SHA-256 and both release signatures hold"));
    // M4-class and later SoCs enter only the Mach-O; it is made from the
    // verified boot.bin, which stays beside it. Asked before anything is
    // written: the wrong form is refused only once NONOS starts.
    let chip = mac.run("sysctl", &["-n", "machdep.cpu.brand_string"]);
    let brand = String::from_utf8_lossy(&chip.out);
    if !chip.ok || macho::generation(&brand).is_none() {
        mac.log(&format!("sysctl names no Apple M chip ('{}'): nothing written", brand.trim()));
        return Err(Stop::Unreadable("the chip of this Mac"));
    }
    let enters_macho = macho::needed(&brand);
    let macos = running(mac)?;
    let default = macos.group.clone().ok_or(Stop::Unreadable("the running system's group"))?;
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
        crate::records::load(mac, record_at)?.ok_or(Stop::Refused(Refusal::NoRecord))?;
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
    if !crate::records::save(mac, record_at, &record) {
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
    // boot.bin stays the bytes of the release. The firmware is in the Mach-O
    // alone, whose own SHA-256 the script holds kmutil to.
    let carried = if trackpad && enters_macho {
        flow_firmware::carry(mac, object, &macos, &cs, macho::WINDOW)
    } else {
        if trackpad {
            mac.log("no trackpad firmware: this Mac takes boot.bin as it is, with nothing added");
        }
        None
    };
    let wrapped = enters_macho.then(|| macho::wrap(carried.as_deref().unwrap_or(object)));
    let wrapped = wrapped.map(|w| w.ok_or(Stop::Script)).transpose()?;
    let sha = wrapped.as_deref().map_or(digest.clone(), sha256_hex);
    let (macho, sha256) = (wrapped.is_some(), sha.as_str());
    let t =
        Target { group: &group, system: &system_uuid, data: &data_uuid, sha256, dir: DIR, macho };
    let text = script(&t, made_by).ok_or(Stop::Script)?;
    let dir = format!("{at}/{DIR}");
    let put_macho =
        |mac: &mut M, w: &[u8]| mac.write_on(&data, &format!("{dir}/stage1.macho"), w, false);
    if !mac.make_dir(&dir)
        || !mac.write_on(&data, &format!("{dir}/boot.bin"), object, false)
        || !wrapped.as_deref().is_none_or(|w| put_macho(mac, w))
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
    mac.log("in the recoveryOS of NONOS (1TR), check it first: sha256sum on it (no shasum there)");
    mac.log(&format!("must print {script_sha}; then run: sh \"{dir}/recovery.sh\""));
    Ok(group)
}
