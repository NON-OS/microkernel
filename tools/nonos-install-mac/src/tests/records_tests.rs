// NONOS Operating System (AGPL-3.0-or-later)
//! The install record is kept twice, the person copy and those of root, and
//! acted on only when both are there and the same: a copy rewritten from
//! the person account, or one left alone, stops the installer before
//! diskutil removes or adds anything.

use super::fixture::*;
use super::flow_tests::{record, NONOS, REC};
use crate::flow::Stop;
use crate::flow_prepare::prepare;
use crate::flow_uninstall::uninstall;
use crate::guard::{Refusal, MIN_FREE};
use crate::record::{render, Record};
use crate::records::ROOT_RECORD;

fn changes(mac: &Recorded) -> Vec<&String> {
    mac.ran.iter().filter(|c| c.contains("delete") || c.contains("addVolume")).collect()
}

#[test]
fn prepare_writes_both_copies_the_same_and_roots_first() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    assert_eq!(prepare(&mut mac, false, REC), Ok(()));
    let paths: Vec<&str> = mac.written.iter().map(|w| w.0.as_str()).collect();
    assert_eq!(paths, [ROOT_RECORD, REC]);
    assert_eq!(mac.files[ROOT_RECORD], mac.files[REC]);
}

/// The copy of the person rewritten to name the group of macOS: uninstall reads
/// root copy too, finds them different, and deletes nothing.
#[test]
fn a_copy_rewritten_from_the_persons_account_is_never_followed() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), Some(NONOS_GROUP));
    let forged = Record { group: Some(DEFAULT_GROUP.into()), ..Default::default() };
    mac.files.insert(REC.into(), render(&forged).into_bytes());
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::RecordsDiffer)));
    assert!(changes(&mac).is_empty(), "{:?}", mac.ran);
    assert!(mac.written.is_empty());
}

/// One copy alone, either one, is no record to act on; a run that finds a
/// person copy alone does not add a second NONOS volume either.
#[test]
fn one_copy_alone_stops_every_command() {
    for alone in [REC, ROOT_RECORD] {
        let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
        record(&mut mac, Some("disk3s7"), Some(NONOS_GROUP));
        mac.files.remove(if alone == REC { ROOT_RECORD } else { REC });
        assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::RecordsDiffer)));
        assert_eq!(prepare(&mut mac, false, REC), Err(Stop::Refused(Refusal::RecordsDiffer)));
        assert!(changes(&mac).is_empty(), "{alone}: {:?}", mac.ran);
    }
    // Neither: no record, as before.
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::NoRecord)));
}
