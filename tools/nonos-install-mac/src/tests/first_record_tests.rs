// NONOS Operating System (AGPL-3.0-or-later)
//! `prepare` killed between the two writes of its first record leaves the
//! copy of root alone, or beside one an earlier uninstall emptied. Every
//! command still stops there, and names the one that goes on by that copy,
//! which removes the volume it names and no other.

use super::fixture::*;
use super::flow_tests::{NONOS, REC};
use crate::adopt::adopt;
use crate::flow::Stop;
use crate::flow_prepare::prepare;
use crate::flow_uninstall::uninstall;
use crate::guard::{Refusal, MIN_FREE};
use crate::record::{render, Record};
use crate::records::ROOT_RECORD;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// What `prepare` killed before its second write leaves, over `person`, the
/// copy of the person there before.
fn killed(person: Option<&str>) -> Recorded {
    for step in 0.. {
        let mut mac = Recorded::m5();
        if let Some(text) = person {
            mac.put_record(REC, text.into());
        }
        mac.dies_at = Some(step);
        let _ = catch_unwind(AssertUnwindSafe(|| prepare(&mut mac, false, REC)));
        mac.dies_at = None;
        if mac.written.len() == 1 {
            assert_eq!(mac.written[0].0, ROOT_RECORD);
            return mac;
        }
    }
    unreachable!()
}

#[test]
fn a_first_record_half_written_is_undone_by_the_command_the_stop_names() {
    for person in [None, Some("")] {
        let mut mac = killed(person);
        assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::RecordsDiffer)));
        let named = "`sudo nonos-install-mac uninstall --adopt-user-record` checks root's";
        assert!(mac.logged.iter().any(|l| l.contains(named)), "{:?}", mac.logged);
        assert_eq!(adopt(&mut mac, REC), Ok(()), "{person:?}");
        assert_eq!(uninstall(&mut mac, REC), Ok(()), "{person:?}");
        let gone: Vec<_> = mac.ran.iter().filter(|c| c.contains("delete")).collect();
        assert_eq!(gone, [&format!("diskutil apfs deleteVolume {}", uuid_of("disk3s9"))]);
        assert_eq!(mac.vols, Recorded::m5().vols);
        assert_eq!(prepare(&mut mac, false, REC), Ok(()), "and prepare runs again");
    }
}

#[test]
fn roots_copy_alone_is_held_against_the_disk_as_the_other_is() {
    let volume = |dev| Record { volume: Some(uuid_of(dev)), ..Default::default() };
    let macos = Record { group: Some(DEFAULT_GROUP.into()), ..Default::default() };
    for r in [volume("disk3s5"), macos] {
        let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
        mac.files.insert(ROOT_RECORD.into(), render(&r).into_bytes());
        assert!(matches!(adopt(&mut mac, REC), Err(Stop::Refused(Refusal::NotOurs(_)))), "{r:?}");
        assert!(mac.written.is_empty(), "{r:?}");
    }
}

/// With no record in either place, or one of the person that cannot be
/// read, no volume is taken, one named NONOS least of all.
#[test]
fn without_a_copy_to_go_by_no_volume_is_taken() {
    let root = render(&Record { volume: Some(uuid_of("disk3s7")), ..Default::default() });
    for (person, root) in [(None, None), (None, Some("")), (Some("volume"), Some(root.as_str()))] {
        let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
        mac.vols.push(("disk3s7", "NONOS", &[], None, None));
        for (at, text) in [(REC, person), (ROOT_RECORD, root)] {
            text.map(|t| mac.files.insert(at.into(), t.into()));
        }
        assert_eq!(adopt(&mut mac, REC), Err(Stop::Refused(Refusal::NoRecord)), "{person:?}");
        assert!(uninstall(&mut mac, REC).is_err() && mac.written.is_empty(), "{person:?}");
        assert!(!mac.ran.iter().any(|c| c.contains("delete")), "{person:?}");
    }
}
