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

//! The give back of a terminal-run slot (`slot_rule.rs`): a spawn that held
//! its slot can still fail on the argv, its teardown frees the slot, and
//! another caller may reserve it first; the give back of the failed spawn
//! then leaves that reservation alone, and frees only its own.

use super::slot_rule::{cancel, Slot};

fn reserved(parent: u32) -> Slot {
    Slot::Reserved { parent, argv: vec!["tier".into()] }
}

#[test]
fn a_give_back_frees_only_the_reservation_of_its_own_caller() {
    let mut slot = reserved(7);
    cancel(&mut slot, 7);
    assert!(matches!(slot, Slot::Free), "the own reservation stays held");
}

#[test]
fn a_slot_freed_and_reserved_by_another_caller_is_left_alone() {
    let mut slot = reserved(9);
    cancel(&mut slot, 7);
    assert!(matches!(slot, Slot::Reserved { parent: 9, .. }), "the slot of another caller cleared");
    let mut held = Slot::Held { parent: 7, pid: 40 };
    cancel(&mut held, 7);
    assert!(matches!(held, Slot::Held { pid: 40, .. }), "a held slot given back by a spawn");
    let mut free = Slot::Free;
    cancel(&mut free, 7);
    assert!(matches!(free, Slot::Free));
}

#[test]
fn the_failed_spawn_gives_back_with_its_own_caller() {
    let run = include_str!("../../../../src/userspace/capsule_linux/terminal/run.rs");
    let slots = include_str!("../../../../src/userspace/capsule_linux/terminal/slots.rs");
    assert!(run.contains("slots::cancel(slot, parent);"), "the give back names no caller");
    assert!(slots.contains("super::slot_rule::cancel(s, parent);"), "the rule not asked");
    assert!(!slots.contains("Slot::Reserved { .. }"), "a second give back beside the rule");
}
