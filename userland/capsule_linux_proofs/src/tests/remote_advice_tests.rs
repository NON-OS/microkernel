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

//! What process_madvise refuses after its array is read
//! (call/mem/remote_rule.rs), in the Linux order, and the advice the call
//! itself hands to madvise, held to that table.

use crate::calls::remote_rule::{bar, Bar, REMOTE_ADVICE};

const ADVISE: &str = include_str!("../../../capsule_linux/src/linux/call/mem/advise.rs");
const REMOTE: &str = include_str!("../../../capsule_linux/src/linux/call/mem/remote.rs");

#[test]
fn the_advice_is_the_four_linux_gives_another_process() {
    assert_eq!(REMOTE_ADVICE, [3, 20, 21, 25], "WILLNEED, COLD, PAGEOUT, COLLAPSE");
    let hints = ADVISE.split("const HINTS").nth(1).unwrap();
    let hints = &hints[hints.find("= [").unwrap() + 3..hints.find("];").unwrap()];
    let hints: Vec<u64> = hints.split(", ").map(|n| n.parse().unwrap()).collect();
    assert!(REMOTE_ADVICE.iter().all(|a| hints.contains(a)), "madvise takes each as a hint");
}

#[test]
fn a_gone_process_is_esrch_before_the_advice_is_looked_at() {
    assert_eq!(bar(4, 0, 7), Some(Bar::Gone));
    assert_eq!(bar(3, 0, 7), Some(Bar::Gone));
}

#[test]
fn other_advice_is_invalid_before_privilege() {
    for a in [0, 1, 2, 4, 9, 14, 24, 100] {
        assert_eq!(bar(a, 8, 7), Some(Bar::Invalid), "{a}");
        assert_eq!(bar(a, 7, 7), Some(Bar::Invalid), "{a}");
    }
}

#[test]
fn only_the_caller_itself_is_advised() {
    for a in REMOTE_ADVICE {
        assert_eq!(bar(a, 8, 7), Some(Bar::Privilege));
        assert_eq!(bar(a, 7, 7), None);
    }
}

#[test]
fn flags_and_the_array_come_before_the_pidfd() {
    let at = |n: &str| REMOTE.find(n).unwrap_or_else(|| panic!("{n}"));
    assert!(at("flags as u32 != 0") < at("iovecs(&*guest, vec, vlen)"));
    assert!(at("iovecs(&*guest, vec, vlen)") < at("child(guest, pidfd)"));
    assert!(at("child(guest, pidfd)") < at("bar(advice, target, guest.pid)"));
}
