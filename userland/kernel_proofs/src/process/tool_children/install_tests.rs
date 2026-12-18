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

//! A child put in the table while its tool ends (adr/0006-clang-lld-image-bound-tool-children.md):
//! in every order of the insert and the parent check of the install
//! against the zombie store, the list and the reparent of the finalize, the
//! child is refused or listed. A check made before the insert, or of the
//! parent the record names once a finalize gave it to pid 1, lets one through.
//! Each step is one section of a lock, so the orders are the interleavings.

#[derive(Clone, Copy)]
enum Step {
    Insert,
    Check,
    Zombie,
    List,
    Reparent,
}

/// The parent the check reads: the one the child entered under, or the
/// one its record names when the check runs.
#[derive(Clone, Copy, PartialEq)]
enum Read {
    Entered,
    Record,
}

/// Whether the child ends refused or listed, for the install steps in
/// `install` interleaved with the teardown and finalize of the tool, a step
/// of the tool where `picks` is true.
fn caught(read: Read, install: [Step; 2], picks: [bool; 5]) -> bool {
    let tool = [Step::Zombie, Step::List, Step::Reparent];
    let (mut i, mut t) = (0, 0);
    let (mut inserted, mut zombie, mut gone, mut to_init) = (false, false, false, false);
    let (mut refused, mut listed) = (false, false);
    for take_tool in picks {
        let step = if (take_tool && t < 3) || i == 2 {
            t += 1;
            tool[t - 1]
        } else {
            i += 1;
            install[i - 1]
        };
        match step {
            Step::Insert => inserted = true,
            Step::Check => {
                let names_tool = !to_init;
                refused = match read {
                    Read::Entered => zombie || gone || !names_tool,
                    Read::Record => names_tool && (zombie || gone),
                }
            }
            Step::Zombie => zombie = true,
            Step::List => listed = inserted,
            Step::Reparent => (to_init, gone) = (inserted, true),
        }
    }
    refused || listed
}

fn every_order(read: Read, install: [Step; 2]) -> bool {
    (0..32u8).all(|m| caught(read, install, core::array::from_fn(|k| m & (1 << k) != 0)))
}

#[test]
fn a_check_of_the_entered_parent_after_the_insert_holds_in_every_order() {
    assert!(every_order(Read::Entered, [Step::Insert, Step::Check]));
}

#[test]
fn a_check_before_the_insert_lets_a_child_through() {
    assert!(!every_order(Read::Entered, [Step::Check, Step::Insert]));
}

#[test]
fn a_check_of_the_parent_the_record_names_is_passed_by_a_reparent() {
    assert!(!every_order(Read::Record, [Step::Insert, Step::Check]));
}
