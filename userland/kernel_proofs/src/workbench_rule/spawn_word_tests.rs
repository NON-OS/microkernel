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

//! The word a process installs with, against the formal model's `spawnWord`,
//! and which workbenches still take new members.

use super::rule::caps::{spawn_word, FOREIGN_EXEC, IPC, WB_CEILING, WB_ROLE_CAPS, WORKBENCH};
use super::rule::record::{admits_members, pause, resume, revoke, Record};

/// Every bit, so a test sees what the rule keeps of a word that asks for all.
const ALL: u64 = u64::MAX;
/// Bits outside the ceiling a manifest might ask for: Admin, Network,
/// FileSystem, LocalSign.
const WIDE: u64 = (1 << 1) | (1 << 5) | (1 << 6) | (1 << 40);

/// `formal/`'s `spawnWord`, transcribed.
fn model(workbench_role: bool, requested: u64, member: Option<u64>) -> u64 {
    let role = if workbench_role { WB_ROLE_CAPS } else { requested & !WORKBENCH };
    match member {
        Some(g) => role & (WB_CEILING | g),
        None => role,
    }
}

#[test]
fn spawn_word_is_the_model_on_a_spread_of_inputs() {
    let words = [0, ALL, WIDE, WB_ROLE_CAPS, WORKBENCH, IPC | WIDE, 0x5555_5555_5555_5555];
    for role in [false, true] {
        for &w in &words {
            for member in [None, Some(0), Some(1 << 5), Some(ALL)] {
                assert_eq!(spawn_word(role, w, member), model(role, w, member));
            }
        }
    }
}

#[test]
fn nothing_outside_the_workbench_role_installs_the_workbench_bit() {
    for member in [None, Some(0), Some(ALL)] {
        assert_eq!(spawn_word(false, ALL, member) & WORKBENCH, 0);
    }
}

#[test]
fn an_unlabelled_process_keeps_every_other_bit_it_asked_for() {
    assert_eq!(spawn_word(false, ALL, None), ALL & !WORKBENCH);
    assert_eq!(spawn_word(false, WIDE, None), WIDE);
}

#[test]
fn a_member_gets_no_more_than_the_ceiling_and_its_grants() {
    assert_eq!(spawn_word(false, ALL, Some(0)), WB_CEILING & !WORKBENCH);
    assert_eq!(spawn_word(false, WIDE, Some(0)), 0);
    assert_eq!(spawn_word(false, IPC | FOREIGN_EXEC | WIDE, Some(0)), IPC | FOREIGN_EXEC);
    // A grant brings back exactly its own bits, and only those asked for.
    assert_eq!(spawn_word(false, WIDE, Some(1 << 5)), 1 << 5);
    assert_eq!(spawn_word(false, IPC, Some(1 << 5)), IPC);
}

#[test]
fn a_live_workbench_takes_members_and_a_stopped_one_does_not() {
    let r = Record::fresh();
    assert!(admits_members(&r));
    let paused = pause(r);
    assert!(!admits_members(&paused));
    assert!(admits_members(&resume(paused).unwrap()));
    assert!(!admits_members(&revoke(r)));
    assert!(!admits_members(&revoke(paused)));
}
