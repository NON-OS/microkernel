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

//! A kept setting policy has not restored yet ("not ready") is shown as
//! waiting and read again, never as a default the pass gave up on. Before,
//! it ended the pass for good with "those shown are defaults", and the
//! window showed defaults for every kept setting while it stayed open.

use nonos_policy_proto::E_NOT_READY;

use super::hydrate_rig::*;
use crate::ipc::error::IpcError;
use crate::ipc::hydrate_pass::{hydrate_final, hydrate_report};

const WAITING: IpcError = IpcError::Status(E_NOT_READY);

#[test]
fn a_pass_that_met_a_value_not_restored_yet_runs_again() {
    assert!(!hydrate_final(Some(WAITING)), "read again once the restore is done");
    assert!(!hydrate_final(Some(IpcError::RecvTimeout)));
    assert!(hydrate_final(Some(IpcError::Status(22))), "a refusal stays a refusal");
    assert!(hydrate_final(None));
}

#[test]
fn waiting_is_what_the_strip_says_even_after_another_error() {
    let answer = |f| match f {
        1 => Err(IpcError::KindMismatch),
        2 => Err(WAITING),
        _ => Ok(f),
    };
    let (stored, reads, err) = run(&[1, 2, 3], answer);
    assert!(matches!(err, Some(e) if e == WAITING), "the pass is run again");
    assert_eq!((stored, reads), (vec![(3, 3)], 3), "every other field still read");
    let said = hydrate_report(WAITING);
    assert!(said.starts_with(b"The saved settings are not read yet"));
    assert_ne!(said, hydrate_report(IpcError::KindMismatch), "said apart from a field not read");
    assert!(said.len() <= STATUS_CAP);
}

#[test]
fn silence_still_ends_the_pass_and_is_what_is_said() {
    let (_, reads, err) =
        run(&[1, 2, 3], |f| if f == 1 { Err(WAITING) } else { Err(IpcError::RecvTimeout) });
    assert_eq!(reads, 2, "the silent read ends the pass");
    assert!(matches!(err, Some(IpcError::RecvTimeout)));
}
