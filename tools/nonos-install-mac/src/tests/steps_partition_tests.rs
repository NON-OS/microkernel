// NONOS Operating System (AGPL-3.0-or-later)
//! steps_tests.rs for the partition build: `partition` and its uninstall
//! failing or cut off once at every step, the disk always back as it was.

use super::fixture::*;
use super::flow_tests::REC;
use super::steps_tests::{each_step, Flow};
use crate::adopt::adopt;
use crate::flow_partition::partition;
use crate::flow_prepare::prepare;
use crate::flow_uninstall::uninstall;
use crate::records::ROOT_RECORD;

const NOW: u64 = 1_796_472_000;

fn prepared() -> Recorded {
    let mut mac = Recorded::m5();
    prepare(&mut mac, false, REC).unwrap();
    mac
}

fn whole() -> Recorded {
    let mut mac = prepared();
    partition(&mut mac, REC, NOW).unwrap();
    mac
}

fn says(mac: &Recorded, any: &[&str]) -> bool {
    mac.logged.iter().any(|l| any.iter().any(|w| l.contains(w)))
}

fn as_it_was(mac: &Recorded, step: usize) {
    let m5 = Recorded::m5();
    assert_eq!((&mac.parts, &mac.vols), (&m5.parts, &m5.vols), "step {step}");
}

#[test]
fn partition_failing_at_any_step_says_the_way_back_and_uninstall_is_it() {
    let run: Flow = |m| partition(m, REC, NOW);
    let steps = each_step(prepared, run, false, |mut mac, step| {
        if mac.parts != Recorded::m5().parts {
            let way = ["sudo nonos-install-mac uninstall", "sudo diskutil apfs resizeContainer"];
            assert!(says(&mac, &way), "step {step}: {:?}", mac.logged);
        }
        assert_eq!(uninstall(&mut mac, REC), Ok(()), "step {step}");
        as_it_was(&mac, step);
    });
    assert!(steps > 30, "{steps}");
}

#[test]
fn uninstall_failing_at_any_step_is_finished_by_another() {
    let steps = each_step(
        whole,
        |m| uninstall(m, REC),
        false,
        |mut mac, step| {
            assert_eq!(mac.files[REC], mac.files[ROOT_RECORD], "step {step}");
            assert_eq!(uninstall(&mut mac, REC), Ok(()), "step {step}");
            as_it_was(&mac, step);
        },
    );
    assert!(steps > 20, "{steps}");
}

/// Killed between the two writes of a record with fewer lines than before,
/// it leaves the copy of the person ahead: the next run stops, and names
/// the command that goes on by that copy.
#[test]
fn uninstall_killed_at_any_step_is_finished_by_another() {
    let steps = each_step(
        whole,
        |m| uninstall(m, REC),
        true,
        |mut mac, step| {
            if mac.files[REC] != mac.files[ROOT_RECORD] {
                assert!(uninstall(&mut mac, REC).is_err(), "step {step}");
                assert!(says(&mac, &["uninstall --adopt-user-record`"]), "step {step}");
                assert_eq!(adopt(&mut mac, REC), Ok(()), "step {step}");
            }
            assert_eq!(uninstall(&mut mac, REC), Ok(()), "step {step}");
            as_it_was(&mac, step);
        },
    );
    assert!(steps > 20, "{steps}");
}
