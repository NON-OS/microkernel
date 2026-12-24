// NONOS Operating System (AGPL-3.0-or-later)
//! A command the drive never finishes: the driver gives it up within its
//! bound, answers E_TIMEDOUT, and says so on the console in plain words,
//! once for each command given up. Every other failure says nothing new.

use super::failure::status;
use crate::error::AhciError;
use crate::model::Rig;
use crate::protocol::{E_IO, E_NODEV, E_TIMEDOUT};

const LINE: &str = "[AHCI] the drive did not answer in time; the command was given up";

fn said_after(before: usize) -> Vec<String> {
    nonos_libc::said()[before..].to_vec()
}

#[test]
fn a_command_the_drive_never_finished_is_said_in_plain_words() {
    let rig = Rig::new(vec![], true);
    let before = nonos_libc::said().len();
    assert_eq!(status(&rig.port, AhciError::Timeout), E_TIMEDOUT);
    assert_eq!(said_after(before), [LINE]);
    assert_eq!(status(&rig.port, AhciError::Timeout), E_TIMEDOUT);
    assert_eq!(said_after(before), [LINE, LINE], "once for each command given up");
}

#[test]
fn the_other_failures_say_nothing_new() {
    let rig = Rig::new(vec![], true);
    let before = nonos_libc::said().len();
    assert_eq!(status(&rig.port, AhciError::Wedged), E_NODEV);
    assert_eq!(status(&rig.port, AhciError::NoDisk), E_IO);
    assert!(said_after(before).is_empty(), "{:?}", said_after(before));
}
