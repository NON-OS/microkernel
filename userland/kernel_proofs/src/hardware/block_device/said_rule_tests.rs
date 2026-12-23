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

//! How many disk lines a boot says (src/hardware/block_device/said_rule.rs,
//! said.rs): a disk that alternates between two answers on every pass is
//! said at most `LINES` times, then once that the rest are withheld.

use super::said_rule::{next, spend, Spend, LINES};
use crate::proofs_8::transport_takeover::text::code;

const SAID: &str = include_str!("../../../../../src/hardware/block_device/said.rs");

#[test]
fn an_alternating_disk_is_said_at_most_lines_times_then_once_withheld() {
    let (mut said, mut lines, mut last) = (0u32, 0u32, 0u32);
    for _ in 0..100_000 {
        match spend(said) {
            Spend::Line => lines += 1,
            Spend::Last => last += 1,
            Spend::Quiet => {}
        }
        said = next(said).unwrap_or(said);
    }
    assert_eq!((lines, last), (LINES, 1));
    assert_eq!(next(LINES + 1), None, "the count runs on past its hold");
    assert_eq!(next(u32::MAX), None);
}

#[test]
fn a_disk_line_is_said_only_on_a_change_and_within_the_bound() {
    let s = code(SAID);
    let at = |t: &str| s.find(&code(t)).unwrap_or_else(|| panic!("no {t}"));
    let same = "if slot.swap(hash, Ordering::Relaxed) == hash { return; }";
    let count = "let (Ok(said) | Err(said)) = \
                 SAID.fetch_update(Ordering::Relaxed, Ordering::Relaxed, next);";
    let line = "Spend::Line => crate::sys::serial::println(text.as_bytes()),";
    assert!(at(same) < at(count) && at(count) < at("match spend(said) {"));
    assert!(at("match spend(said) {") < at(line));
    assert_eq!(s.matches("println(").count(), 2, "a disk line past the bound");
}
