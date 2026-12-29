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

//! The walk for the boot disk over its groups
//! (src/hardware/block_device/boot_walk_rule.rs), run over made-up groups:
//! it ends at the first group or disk it cannot decide and never asks a
//! disk past it.

use std::cell::RefCell;

use super::boot_class::GroupClass::{self, Ask, Skip, Unknown};
use super::boot_row_rule::RowClass::{self, Empty, Keep, NotIt, Other, Unread};
use super::boot_walk_rule::{walk_rule, Group, Step, Why};
use super::BlockDeviceError as E;

type Walked = Step<u8, char, usize>;

/// A disk number and its class.
type Row = (u8, RowClass<char>);

/// Walks groups `(class, departed, rows)`, named by their index, each row
/// named by its disk number, for a loader that named no partition; gives
/// the end and every disk asked.
fn walk(groups: &[(GroupClass, bool, &[Row])]) -> (Walked, Vec<u8>) {
    walk_as(groups, false)
}

/// The same walk; `named` when the loader named its partition.
pub(super) fn walk_as(groups: &[(GroupClass, bool, &[Row])], named: bool) -> (Walked, Vec<u8>) {
    let asked = RefCell::new(Vec::new());
    let groups = groups.iter().enumerate().map(|(at, &(class, departed, rows))| Group {
        at,
        class,
        departed,
        rows: rows.iter().inspect(|r| asked.borrow_mut().push(r.0)).copied(),
    });
    let end = walk_rule(groups, named);
    (end, asked.into_inner())
}

#[test]
fn groups_known_to_hold_nothing_are_passed_over_unasked() {
    let (end, asked) = walk(&[(Skip, false, &[(1, Keep('a'))]), (Ask, false, &[(2, Keep('b'))])]);
    assert_eq!(end, Step::Match(2, 'b'));
    assert_eq!(asked, [2], "a skipped group asked");
}

#[test]
fn an_undecided_group_ends_the_walk_before_any_disk_behind_it() {
    let later: &[Row] = &[(9, Keep('z'))];
    let (end, asked) =
        walk(&[(Unknown { terminal: false }, false, &[(1, Keep('a'))]), (Ask, false, later)]);
    assert_eq!(end, Step::Pending(None));
    assert!(asked.is_empty(), "{asked:?}");
    let (end, asked) = walk(&[(Unknown { terminal: true }, false, &[]), (Ask, false, later)]);
    assert_eq!((end, asked.len()), (Step::Off(Why::DriverEnded, 0), 0));
    let (end, _) =
        walk(&[(Ask, false, &[]), (Unknown { terminal: true }, true, &[]), (Ask, false, later)]);
    assert_eq!(end, Step::Off(Why::Departed, 1));
}

#[test]
fn an_undecided_disk_ends_the_walk_and_a_caller_refusal_is_the_callers() {
    let rows: &[Row] = &[(1, NotIt), (2, Unread(E::NotReady)), (3, Keep('c'))];
    let (end, asked) = walk(&[(Ask, false, rows)]);
    assert_eq!((end, asked), (Step::Pending(Some((2, E::NotReady))), vec![1, 2]));
    for e in [E::AccessDenied, E::NoCallerPid] {
        let rows: &[Row] = &[(1, Unread(e)), (2, Keep('b'))];
        assert_eq!(walk(&[(Ask, false, rows)]).0, Step::Caller(e));
    }
}

#[test]
fn the_boot_disk_without_its_places_ends_the_boot() {
    let rows: &[Row] = &[(1, Other('a')), (2, Empty), (3, Keep('c'))];
    assert_eq!(walk(&[(Ask, false, &[]), (Ask, false, rows)]).0, Step::Off(Why::NoPlaces, 1));
}

#[test]
fn a_departed_group_without_the_boot_disk_ends_the_boot() {
    let rows: &[Row] = &[(1, Other('a')), (2, NotIt)];
    let later: &[Row] = &[(3, Keep('c'))];
    let (end, asked) = walk(&[(Ask, true, rows), (Ask, false, later)]);
    assert_eq!((end, asked), (Step::Off(Why::Departed, 0), vec![1, 2]));
    let found: &[Row] = &[(1, Keep('a'))];
    assert_eq!(walk(&[(Ask, true, found)]).0, Step::Match(1, 'a'), "found before it left");
}

#[test]
fn with_every_group_answered_the_first_other_nonos_disk_is_the_end() {
    let one: &[Row] = &[(1, NotIt), (2, Other('b'))];
    let two: &[Row] = &[(3, Other('c'))];
    assert_eq!(
        walk(&[(Ask, false, one), (Skip, false, &[]), (Ask, false, two)]).0,
        Step::NoBootDisk(Some((2, 'b')))
    );
    assert_eq!(walk(&[(Ask, false, &[(1, NotIt)]), (Skip, false, &[])]).0, Step::NoBootDisk(None));
    let later_keep: &[Row] = &[(3, Keep('c'))];
    assert_eq!(walk(&[(Ask, false, two), (Ask, false, later_keep)]).0, Step::Match(3, 'c'));
}
