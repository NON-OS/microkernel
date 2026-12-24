// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A command the controller never completes: the driver gives it up within
//! its bound, answers E_TIMEDOUT, and says so on the console in plain words,
//! once for each command given up. Every other failure says nothing new.

use super::model::io_queue;
use crate::error::NvmeError;
use crate::fake::registers;
use crate::protocol::{E_IO, E_TIMEDOUT};

const LINE: &str = "[NVME] the controller did not answer in time; the command was given up\n";

fn said_after(before: usize) -> Vec<String> {
    nonos_libc::logged()[before..].to_vec()
}

#[test]
fn a_command_the_controller_never_answered_is_said_in_plain_words() {
    nonos_libc::set_clock(1_000);
    let (regs, mut io) = (registers(), io_queue());
    let r = io.transfer(regs, 0, 1, false);
    assert!(matches!(r, Err(NvmeError::ControllerTimeout)), "{r:?}");
    let before = nonos_libc::logged().len();
    assert_eq!(io.failure_status(NvmeError::ControllerTimeout), E_TIMEDOUT);
    assert_eq!(said_after(before), [LINE]);
    assert_eq!(io.failure_status(NvmeError::ControllerTimeout), E_TIMEDOUT);
    assert_eq!(said_after(before), [LINE, LINE], "once for each command given up");
}

#[test]
fn the_other_failures_say_nothing_new() {
    let io = io_queue();
    let before = nonos_libc::logged().len();
    assert_eq!(io.failure_status(NvmeError::ClockFailed), E_TIMEDOUT);
    assert_eq!(io.failure_status(NvmeError::ControllerFatal), E_IO);
    assert!(said_after(before).is_empty(), "{:?}", said_after(before));
}
