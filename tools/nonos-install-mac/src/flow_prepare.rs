// NONOS Operating System (AGPL-3.0-or-later)
//! `prepare`: the NONOS volume added beside macOS with `diskutil apfs
//! addVolume`, the group of macOS read before and after and held unchanged, and
//! the added volume recorded by its UUID.

use crate::apfs::Container;
use crate::flow::{default_view, list, running, Stop};
use crate::guard::{plan_add, Refusal, VOLUME_NAME};
use crate::mac::Mac;
use crate::record::Record;

/// Add the NONOS volume, and record it in `record_at`. `waived` is the
/// person explicit word that they have no Time Machine backup and go on.
pub fn prepare<M: Mac>(mac: &mut M, waived: bool, record_at: &str) -> Result<(), Stop> {
    let recorded = crate::records::load(mac, record_at)?;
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
            mac.log("volume group is it; run `sudo diskutil apfs deleteVolume <its APFS Volume UUID>`.");
            return Err(stop);
        }
    };
    mac.log(&format!("added {added}, recorded in {record_at}"));
    if !add_ok {
        mac.log(&format!("addVolume reported a failure, yet made {added}: stopping."));
        mac.log(&format!(
            "`sudo nonos-install-mac uninstall`, or `sudo diskutil apfs deleteVolume {added}`, removes it."
        ));
        return Err(Stop::Command("diskutil apfs addVolume"));
    }
    if default_view(mac, &after)? != view {
        mac.log("macOS's volume group reads differently after addVolume: stopping.");
        mac.log("the NONOS volume is recorded: `sudo nonos-install-mac uninstall` removes it.");
        return Err(Stop::Refused(Refusal::DefaultChanged));
    }
    mac.log("next: install macOS onto NONOS, then run `sudo nonos-install-mac stage`");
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
    let kept = crate::records::load(mac, record_at)?.unwrap_or_default();
    let record = Record { volume: Some(uuid.clone()), group: None, ..kept };
    if !crate::records::save(mac, record_at, &record) {
        mac.log(&format!(
            "the added volume is {uuid}: `sudo diskutil apfs deleteVolume {uuid}` removes it"
        ));
        return Err(Stop::Command("writing the install record"));
    }
    Ok((uuid, now))
}
