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

/// Root copy a line ahead is a run killed before it wrote the other, and is
/// the record; a line of the person that root lacks still stops the run.
#[test]
fn roots_copy_is_the_record_only_when_it_has_every_line_of_the_persons() {
    let other = "11111111-2222-4333-8444-555555555555";
    let ours = Record { volume: Some(uuid_of("disk3s7")), ..Default::default() };
    let whole = Record { group: Some(NONOS_GROUP.into()), ..ours.clone() };
    for (person, root, goes_on) in [
        (ours.clone(), whole.clone(), true),
        (whole, ours.clone(), false),
        (Record { group: Some(other.into()), ..ours.clone() }, ours.clone(), false),
        (Record { volume: Some(other.into()), ..Default::default() }, ours, false),
    ] {
        let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
        mac.put_record(REC, render(&root));
        mac.files.insert(REC.into(), render(&person).into_bytes());
        let r = uninstall(&mut mac, REC);
        if goes_on {
            assert_eq!(r, Ok(()));
            assert_eq!(mac.vols, MACOS.to_vec());
            assert_eq!(mac.files[ROOT_RECORD], mac.files[REC]);
        } else {
            assert_eq!(r, Err(Stop::Refused(Refusal::RecordsDiffer)), "{person:?}");
            assert!(changes(&mac).is_empty() && mac.written.is_empty(), "{person:?}");
        }
    }
}

/// A copy of the person that cannot be written leaves the two as they were,
/// so the same command goes on once it can be.
#[test]
fn a_record_half_written_is_put_back_and_the_next_run_goes_on() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    mac.refuses = Some(REC);
    assert_eq!(prepare(&mut mac, false, REC), Err(Stop::Command("writing the install record")));
    // The volume removed by hand, as prepare said.
    mac.vols.retain(|v| v.1 != "NONOS");
    mac.refuses = None;
    assert_eq!(prepare(&mut mac, false, REC), Ok(()));
    let whole = mac.files[REC].clone();
    mac.refuses = Some(REC);
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Command("writing the install record")));
    assert_eq!(mac.files[ROOT_RECORD], whole, "the line stays until both can drop it");
    mac.refuses = None;
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(mac.vols, MACOS.to_vec());
}

/// Nothing was shrunk, so nothing may say it was.
#[cfg(feature = "partition")]
#[test]
fn a_shrink_that_could_not_be_recorded_can_be_run_again() {
    use crate::flow_partition::partition;
    let mut mac = Recorded::m5();
    prepare(&mut mac, false, REC).unwrap();
    mac.refuses = Some(REC);
    let r = partition(&mut mac, REC, 1_796_472_000);
    assert_eq!(r, Err(Stop::Command("writing the install record")));
    assert!(!mac.ran.iter().any(|c| c.contains("resizeContainer")));
    mac.refuses = None;
    assert_eq!(partition(&mut mac, REC, 1_796_472_000), Ok(()));
}
