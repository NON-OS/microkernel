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

//! Who may start a program this machine built, and with what
//! (rules_admit.rs).

use super::rules::{
    local_admit, Refusal, CORE_EXEC, DEBUG, FILE_SYSTEM, IPC, LOCAL_CEILING, LOCAL_SIGN, MEMORY,
    NETWORK, PROCESS_SPAWN,
};

/// A parent that may start local builds: ProcessSpawn, LocalSign and the
/// whole ceiling, and Network and Debug, which it must not hand on.
const PARENT: u64 = LOCAL_CEILING | PROCESS_SPAWN | LOCAL_SIGN | NETWORK | DEBUG;

#[test]
fn only_this_machines_local_build_root_admits() {
    assert_eq!(local_admit(false, CORE_EXEC, PARENT), Err(Refusal::NotLocalBuild));
    assert_eq!(local_admit(true, CORE_EXEC, PARENT), Ok(CORE_EXEC));
}

#[test]
fn the_caller_must_hold_process_spawn() {
    assert_eq!(local_admit(true, CORE_EXEC, PARENT & !PROCESS_SPAWN), Err(Refusal::NoProcessSpawn));
}

#[test]
fn no_bit_outside_the_ceiling_is_ever_granted() {
    for bit in (0..64).map(|b| 1u64 << b).filter(|b| b & LOCAL_CEILING == 0) {
        assert_eq!(local_admit(true, bit, u64::MAX), Err(Refusal::BeyondCeiling), "bit {bit:#x}");
        assert_eq!(local_admit(true, LOCAL_CEILING | bit, u64::MAX), Err(Refusal::BeyondCeiling));
    }
    for named in [NETWORK, DEBUG, PROCESS_SPAWN, LOCAL_SIGN] {
        assert_eq!(LOCAL_CEILING & named, 0, "{named:#x} is in the ceiling");
    }
    assert_eq!(LOCAL_CEILING, CORE_EXEC | IPC | MEMORY | FILE_SYSTEM);
}

#[test]
fn a_child_never_holds_what_its_parent_lacks() {
    let parent = PROCESS_SPAWN | CORE_EXEC | IPC | MEMORY;
    assert_eq!(local_admit(true, FILE_SYSTEM, parent), Err(Refusal::BeyondCaller));
    assert_eq!(local_admit(true, CORE_EXEC | IPC | MEMORY, parent), Ok(CORE_EXEC | IPC | MEMORY));
    // Every subset of the ceiling the parent holds is granted exactly.
    for set in 0u64..16 {
        let asked = [CORE_EXEC, IPC, MEMORY, FILE_SYSTEM]
            .iter()
            .enumerate()
            .filter(|(i, _)| set & (1 << i) != 0)
            .fold(0, |a, (_, b)| a | b);
        assert_eq!(local_admit(true, asked, PARENT), Ok(asked));
    }
}
