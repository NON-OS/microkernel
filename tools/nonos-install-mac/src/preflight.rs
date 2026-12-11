// NONOS Operating System (AGPL-3.0-or-later)
//! What `partition` asks of the Mac besides its disks before it resizes
//! anything: mains power, so a flat battery cannot stop a resize halfway,
//! and no Time Machine backup running, so the backup that was checked is
//! not the one being rewritten while the container shrinks. Each answer is
//! read from the words of the command; anything else is a refusal.

use crate::disks::Partition;
use crate::flow::Stop;
use crate::flow_areas::disks;
use crate::guard::Refusal;
use crate::mac::Mac;

/// Whether `pmset -g batt` says the Mac draws from the charger: its first
/// line is `Now drawing from 'AC Power'`.
pub fn on_ac(out: &str) -> bool {
    out.lines().next().is_some_and(|l| l.trim() == "Now drawing from 'AC Power'")
}

/// Whether `tmutil status` says no backup is running: a `Running = 0;`
/// line. A missing line is no answer, and no answer is not "not running".
pub fn backup_idle(out: &str) -> bool {
    let running = out.lines().map(str::trim).find_map(|l| l.strip_prefix("Running = "));
    running == Some("0;")
}

pub fn check<M: Mac>(mac: &mut M) -> Result<(), Stop> {
    let batt = mac.run("pmset", &["-g", "batt"]);
    if !batt.ok || !on_ac(&String::from_utf8_lossy(&batt.out)) {
        mac.log("the Mac is not on its charger (pmset -g batt): plug it in and run again");
        return Err(Stop::Refused(Refusal::OnBattery));
    }
    let tm = mac.run("tmutil", &["status"]);
    if !tm.ok || !backup_idle(&String::from_utf8_lossy(&tm.out)) {
        mac.log(
            "a Time Machine backup is running, or tmutil status cannot say: wait for it to end",
        );
        return Err(Stop::Refused(Refusal::BackupRunning));
    }
    Ok(())
}

/// The store read again by its GPT UUID, the last read before anything is
/// written: it must still have the device name the resize will be given.
pub fn store_still<M: Mac>(mac: &mut M, store: &Partition) -> Result<(), Stop> {
    let parts = disks(mac)?;
    let now = parts.iter().find(|p| p.uuid.eq_ignore_ascii_case(&store.uuid));
    match now {
        Some(p) if p.device == store.device && p.size == store.size => Ok(()),
        _ => {
            let at = now.map_or("nowhere".to_owned(), |p| p.device.clone());
            mac.log(&format!("macOS's store was {} and is now {at}: stopping", store.device));
            Err(Stop::Refused(Refusal::StoreMoved(at)))
        }
    }
}
