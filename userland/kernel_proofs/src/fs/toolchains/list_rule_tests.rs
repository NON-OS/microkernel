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

//! What the list read comes to in each case: held for the boot, or asked
//! again, and the disk read only when the partition holds the page.

use std::cell::Cell;

use super::list_rule::{decide, Outcome, PAGE, SECTOR};

type Got = Outcome<u64, &'static str>;

/// The decision for the inputs given, with how many reads it made.
fn run(records: usize, kept: bool, tools: Option<(u64, u64)>, page: Option<u8>) -> (Got, u32) {
    let reads = Cell::new(0);
    let read = |lba: u64| {
        reads.set(reads.get() + 1);
        assert_eq!(lba, tools.map_or(0, |t| t.0), "the page at the partition start");
        page
    };
    let parse = |p: u8, len: u64| if p == 0 { Err("refused") } else { Ok(len) };
    (decide(records, kept, tools, read, parse), reads.get())
}

const TOOLS: Option<(u64, u64)> = Some((2048, 64));

#[test]
fn no_records_is_held_and_reads_nothing() {
    assert_eq!(run(0, true, TOOLS, Some(1)), (Outcome::NoRecords, 0));
    assert_eq!(run(0, false, None, None), (Outcome::NoRecords, 0));
}

#[test]
fn nothing_kept_is_asked_again_and_reads_nothing() {
    assert_eq!(run(1, false, TOOLS, Some(1)), (Outcome::NotYet, 0));
}

#[test]
fn no_tools_partition_is_held() {
    assert_eq!(run(1, true, None, Some(1)), (Outcome::NoTools, 0));
}

#[test]
fn a_partition_short_of_the_page_is_held_and_never_read() {
    let short = Some((2048, PAGE / SECTOR - 1));
    assert_eq!(run(1, true, short, Some(1)), (Outcome::Short, 0));
    assert_eq!(run(1, true, Some((2048, 0)), Some(1)), (Outcome::Short, 0));
    assert_eq!(run(1, true, Some((2048, u64::MAX)), Some(1)), (Outcome::Short, 0));
    let exact = Some((2048, PAGE / SECTOR));
    assert_eq!(run(1, true, exact, Some(1)), (Outcome::Bundles(PAGE), 1));
}

#[test]
fn a_failed_read_is_asked_again() {
    assert_eq!(run(1, true, TOOLS, None), (Outcome::NotYet, 1));
}

#[test]
fn a_refused_list_is_held() {
    assert_eq!(run(1, true, TOOLS, Some(0)), (Outcome::Refused("refused"), 1));
}

#[test]
fn a_parsed_list_gets_the_partition_length_in_bytes() {
    assert_eq!(run(3, true, TOOLS, Some(1)), (Outcome::Bundles(64 * SECTOR), 1));
}
