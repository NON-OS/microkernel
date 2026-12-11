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

//! A confirm word chooses a disk only when exactly one disk answers to it:
//! two disks whose serials end alike are both refused, never the first
//! erased (NKA-2026-134).

use crate::word::{serial_word, the_one};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

/// Every list of up to four disks drawn from three words, asked each word.
#[test]
fn a_word_chooses_the_one_disk_that_answers_and_no_other() {
    let pool = ["a1b2", "c3d4", "scsi"];
    let mut lists: Vec<Vec<&str>> = vec![vec![]];
    for _ in 0..4 {
        let next: Vec<Vec<&str>> = lists
            .iter()
            .filter(|l| l.len() == lists.iter().map(Vec::len).max().unwrap_or(0))
            .flat_map(|l| pool.iter().map(move |w| [l.as_slice(), &[*w]].concat()))
            .collect();
        lists.extend(next);
    }
    assert_eq!(lists.len(), 1 + 3 + 9 + 27 + 81);
    for list in &lists {
        for asked in pool.iter().chain(&["zzzz"]) {
            let at: Vec<usize> = (0..list.len()).filter(|i| list[*i] == *asked).collect();
            let want = match at.as_slice() {
                [one] => Ok(*one),
                many => Err(many.len()),
            };
            assert_eq!(the_one(words(list), asked), want, "{list:?} {asked}");
        }
    }
}

#[test]
fn two_serials_that_end_alike_choose_neither() {
    let a = serial_word("S4EWNX0R123456A1B2").unwrap_or_default();
    let b = serial_word("WD-WX11A1B2").unwrap_or_default();
    assert_eq!((a.as_str(), b.as_str()), ("a1b2", "a1b2"));
    assert_eq!(the_one([a, b], "a1b2"), Err(2));
}

#[test]
fn install_write_asks_for_the_one_disk_before_anything_is_planned() {
    let src = include_str!("../../../tool_install/src/cli/write.rs");
    let at = |s: &str| src.find(s).unwrap_or(usize::MAX);
    assert!(at("the_one(disks.iter().map(|d| d.confirm_word()), word)") < at("Image::load()"));
    assert!(at("Err(n) =>") < at("Image::load()"));
    assert!(!src.contains(".find(|d| d.confirm_word() == word)"));
}
