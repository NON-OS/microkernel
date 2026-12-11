// NONOS Operating System (AGPL-3.0-or-later)
//! What partition asks of the Mac before it resizes anything: the charger
//! in, no Time Machine backup running, diskutil saying outright whether
//! each volume is locked or converting, and the store still under the name
//! it was read by. Each refusal leaves nothing resized, added or recorded.

use super::fixture::*;
use super::flow_tests::REC;
use crate::flow::Stop;
use crate::flow_partition::partition;
use crate::guard::Refusal;
use crate::preflight::{backup_idle, on_ac};

const NOW: u64 = 1_796_472_000;
const BATTERY: &str = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t80%;\n";

fn changed_nothing(mac: &Recorded) -> bool {
    !mac.ran.iter().any(|c| c.contains("resizeContainer") || c.contains("addPartition"))
        && !mac.files.contains_key(REC)
}

#[test]
fn pmset_and_tmutil_are_read_by_their_own_words() {
    assert!(on_ac("Now drawing from 'AC Power'\n -InternalBattery-0 100%; charged;\n"));
    for no in [BATTERY, "", "Now drawing from 'UPS Power'\n", " -InternalBattery-0\n"] {
        assert!(!on_ac(no), "{no:?}");
    }
    assert!(backup_idle("Backup session status:\n{\n    Running = 0;\n}\n"));
    for no in ["{\n    Running = 1;\n}\n", "{\n    Percent = \"-1\";\n}\n", ""] {
        assert!(!backup_idle(no), "{no:?}");
    }
}

#[test]
fn on_battery_or_with_a_backup_running_nothing_changes() {
    let mut batt = Recorded::m5();
    batt.power = BATTERY;
    assert_eq!(partition(&mut batt, REC, NOW), Err(Stop::Refused(Refusal::OnBattery)));
    assert!(changed_nothing(&batt));
    let mut tm = Recorded::m5();
    tm.tm_status = "Backup session status:\n{\n    BackupPhase = Copying;\n    Running = 1;\n}\n";
    assert_eq!(partition(&mut tm, REC, NOW), Err(Stop::Refused(Refusal::BackupRunning)));
    assert!(changed_nothing(&tm));
}

#[test]
fn a_volume_diskutil_says_nothing_of_is_taken_as_locked() {
    for key in ["Locked", "CryptoMigrationOn"] {
        let mut mac = Recorded::m5();
        mac.apfs_list_without = Some(key);
        let r = partition(&mut mac, REC, NOW);
        assert!(matches!(r, Err(Stop::Refused(Refusal::Encrypting(_)))), "{key}: {r:?}");
        assert!(changed_nothing(&mac), "{key}");
    }
}

#[test]
fn a_store_renamed_before_the_resize_is_never_resized() {
    let mut mac = Recorded::m5();
    mac.store_renamed_at_list = Some(2);
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Refused(Refusal::StoreMoved("disk0s7".into()))));
    assert!(changed_nothing(&mac));
}
