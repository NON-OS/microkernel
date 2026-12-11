// NONOS Operating System (AGPL-3.0-or-later)
//! The three commands of the installer, in order, each step logged: `prepare`
//! adds the NONOS volume, `stage` verifies the first stage and writes it and
//! the recoveryOS script onto the NONOS data volume, `uninstall` deletes the
//! NONOS volumes. The default macOS group is read from the running system
//! every time and never named by any command run.

use crate::apfs::{containers, info, Container, Info};
use crate::guard::{plan_add, Refusal};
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

pub(crate) fn running<M: Mac>(mac: &mut M) -> Result<Info, Stop> {
    let raw = plist(mac, &["info", "-plist", "/"], "diskutil info /")?;
    info(&raw).map_err(|e| Stop::Unreadable(e.0))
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

/// Add the NONOS volume. `waived` is the explicit word of the person that they
/// have no Time Machine backup and go on regardless.
pub fn prepare<M: Mac>(mac: &mut M, waived: bool) -> Result<(), Stop> {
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
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if !mac.run("diskutil", &args).ok {
        return Err(Stop::Command("diskutil apfs addVolume"));
    }
    list(mac, "after")?;
    mac.log("next: install macOS onto NONOS, then run `nonos-install-mac stage`");
    Ok(())
}
