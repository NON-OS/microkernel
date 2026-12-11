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

//! The report file of capsule_hwreport: its path, the name chosen so no
//! file is overwritten, and the words for each refused argument.

use std::collections::HashSet;

use crate::pure::args::{Refused, PRINT, SEAL, SEND, WITH_RECEIPT};
use crate::pure::save::{build_word, free, path, NoPath, MAX_N, RECEIPT, REPORT};

fn text(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}

#[test]
fn the_path_is_in_the_home_directory_with_the_build_and_n() {
    assert_eq!(
        text(path(b"3a0b048baa1b", 1, REPORT).bytes()),
        "/home/nonos/hwreport-3a0b048baa1b-1.txt"
    );
    assert_eq!(text(path(b"c", 9999, RECEIPT).bytes()), "/home/nonos/hwreport-c-9999.receipt");
    assert_eq!(text(path(b"c", 0, b"sh").bytes()), "/home/nonos/hwreport-c-0.txt");
    assert_eq!(text(path(b"c", u32::MAX, REPORT).bytes()), "/home/nonos/hwreport-c-4294967295.txt");
    let long = [b'a'; 40];
    assert!(path(&long, u32::MAX, RECEIPT).bytes().len() <= 255);
}

#[test]
fn a_build_word_outside_the_rule_is_unknown() {
    for (w, want) in [
        (&b"3a0b048ba"[..], &b"3a0b048ba"[..]),
        (b"v0.9_rc-1", b"v0.9_rc-1"),
        (b"", b"unknown"),
        (b"../../etc", b"unknown"),
        (b"a/b", b"unknown"),
        (b"a b", b"unknown"),
        (&[b'a'; 41], b"unknown"),
    ] {
        assert_eq!(build_word(w), want, "{w:?}");
        assert!(!path(w, 1, REPORT).bytes()[12..].contains(&b'/'), "{w:?}");
    }
}

#[test]
fn the_first_free_name_is_taken_and_no_file_is_overwritten() {
    let mut taken: HashSet<Vec<u8>> = HashSet::new();
    for round in 1..=50u32 {
        let p = free::<()>(b"c", REPORT, |p| Ok(taken.insert(p.to_vec()))).unwrap();
        assert_eq!(p, path(b"c", round, REPORT));
        assert_eq!(taken.len(), round as usize, "one file made a round");
    }
    taken.remove(path(b"c", 7, REPORT).bytes());
    let p = free::<()>(b"c", REPORT, |p| Ok(taken.insert(p.to_vec()))).unwrap();
    assert_eq!(p, path(b"c", 7, REPORT), "a gap is filled first");
    let receipt = free::<()>(b"c", RECEIPT, |p| Ok(taken.insert(p.to_vec()))).unwrap();
    assert_eq!(receipt, path(b"c", 1, RECEIPT), "a receipt is named apart");
}

#[test]
fn a_name_another_writer_takes_at_once_is_passed_over() {
    // The look said free, but another writer made name 1 before the
    // create-only open: the claim fails there and name 2 is written.
    let mut tried = Vec::new();
    let p = free::<()>(b"c", REPORT, |p| {
        tried.push(p.to_vec());
        Ok(tried.len() > 1)
    });
    assert_eq!(p, Ok(path(b"c", 2, REPORT)));
    assert_eq!(tried, [path(b"c", 1, REPORT).bytes(), path(b"c", 2, REPORT).bytes()]);
}

#[test]
fn a_full_home_and_a_store_that_does_not_answer_are_named() {
    let mut asked = 0;
    let full = free::<()>(b"c", REPORT, |_| {
        asked += 1;
        Ok(false)
    });
    assert_eq!(full, Err(NoPath::Full));
    assert_eq!(asked, MAX_N);
    let mut asked = 0;
    let down = free(b"c", REPORT, |_| {
        asked += 1;
        if asked == 3 {
            Err("vfs timeout")
        } else {
            Ok(false)
        }
    });
    assert_eq!(down, Err(NoPath::Store("vfs timeout")));
    assert_eq!(asked, 3, "nothing is asked after the store failed");
}

#[test]
fn every_refusal_names_every_flag() {
    for r in [Refused::Unknown, Refused::TooMany] {
        let w = r.words();
        for flag in [PRINT, SEAL, SEND, WITH_RECEIPT] {
            assert!(w.contains(&text(flag)), "{r:?}: {w}");
        }
    }
    assert_ne!(Refused::Unknown.words(), Refused::TooMany.words());
}
