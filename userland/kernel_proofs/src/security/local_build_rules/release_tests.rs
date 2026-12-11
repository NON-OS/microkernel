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

//! Who may start a release built on another machine, and with what
//! (rules_release.rs).

use super::rules::{
    release_admit, Refusal, CORE_EXEC, DEBUG, FILE_SYSTEM, IPC, LOCAL_CEILING, LOCAL_SIGN, MEMORY,
    NETWORK, PROCESS_SPAWN,
};

const PARENT: u64 = LOCAL_CEILING | PROCESS_SPAWN | LOCAL_SIGN | NETWORK | DEBUG;
const PINNED: u64 = CORE_EXEC | IPC | MEMORY;

#[test]
fn not_enrolled_and_not_folding_are_one_refusal() {
    assert_eq!(release_admit(None, PINNED, 0, PARENT), Err(Refusal::NotLocalBuild));
    assert_eq!(release_admit(Some(PINNED), PINNED, 0, PARENT), Ok(PINNED));
}

#[test]
fn the_caps_asked_are_the_pinned_caps_exactly() {
    for bit in (0..64).map(|b| 1u64 << b) {
        let other = PINNED ^ bit;
        assert_eq!(release_admit(Some(PINNED), other, 0, u64::MAX), Err(Refusal::NotLocalBuild));
    }
}

#[test]
fn the_caller_must_hold_process_spawn() {
    let parent = PARENT & !PROCESS_SPAWN;
    assert_eq!(release_admit(Some(PINNED), PINNED, 0, parent), Err(Refusal::NoProcessSpawn));
}

#[test]
fn the_ceiling_is_the_pinned_caps_inside_the_local_ceiling() {
    // A grant at the console adds nothing past the pinned caps.
    assert_eq!(
        release_admit(Some(PINNED), PINNED, FILE_SYSTEM, PARENT),
        Err(Refusal::BeyondCeiling)
    );
    assert_eq!(release_admit(Some(PINNED), PINNED, IPC, PARENT), Ok(PINNED));
    // A pinned cap past the local ceiling is never held, wherever it came from.
    for bit in (0..64).map(|b| 1u64 << b).filter(|b| b & LOCAL_CEILING == 0) {
        let pinned = PINNED | bit;
        let got = release_admit(Some(pinned), pinned, 0, u64::MAX);
        assert_eq!(got, Err(Refusal::BeyondCeiling), "bit {bit:#x}");
    }
}

#[test]
fn a_child_never_holds_what_its_parent_lacks() {
    let parent = PROCESS_SPAWN | CORE_EXEC | IPC;
    assert_eq!(release_admit(Some(PINNED), PINNED, 0, parent), Err(Refusal::BeyondCaller));
    for set in 0u64..16 {
        let pinned: u64 = [CORE_EXEC, IPC, MEMORY, FILE_SYSTEM]
            .iter()
            .enumerate()
            .filter(|(i, _)| set >> i & 1 == 1)
            .map(|(_, b)| b)
            .sum();
        assert_eq!(release_admit(Some(pinned), pinned, 0, PARENT), Ok(pinned));
    }
}
