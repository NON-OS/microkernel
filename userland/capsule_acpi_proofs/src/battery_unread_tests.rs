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

//! A battery the firmware would not let be read (power/unread_words.rs):
//! each cause has its sentence, is said once while it lasts and again if
//! it comes back, and one line says the battery reads again.

#[path = "../../capsule_acpi/src/power/unread_words.rs"]
mod unread_words;

use unread_words::{due, unread, words, AGAIN, ALL, INFO, STA, STATUS};

#[test]
fn what_cannot_be_read_is_named() {
    assert_eq!(unread(false, true, true, true), 0, "read whole");
    assert_eq!(unread(false, false, false, false), 0, "no battery, nothing to read");
    assert_eq!(unread(false, true, false, true), INFO);
    assert_eq!(unread(false, true, true, false), STATUS);
    assert_eq!(unread(false, true, false, false), INFO | STATUS);
    for (present, info, status) in [(true, true, true), (false, false, false), (true, false, false)]
    {
        assert_eq!(unread(true, present, info, status), STA, "_STA faulted: nothing else asked");
    }
}

#[test]
fn each_cause_is_said_once_while_it_lasts_and_again_if_it_returns() {
    let mut said = 0;
    let mut lines = Vec::new();
    for now in [STATUS, STATUS, STATUS | INFO, INFO, 0, 0, STA, STA, 0] {
        let (say, again, next) = due(now, said);
        lines.push((say, again));
        said = next;
    }
    let want = [
        (STATUS, false),
        (0, false),
        (INFO, false),
        (0, false),
        (0, true),
        (0, false),
        (STA, false),
        (0, false),
        (0, true),
    ];
    assert_eq!(lines, want);
    assert_eq!(due(STATUS, 0), (STATUS, false, STATUS));
    let (say, _, said) = due(INFO, INFO | STATUS);
    assert_eq!((say, said), (0, INFO), "a cleared cause is forgotten");
    assert_eq!(due(STATUS, said).0, STATUS, "and said again when it comes back");
}

#[test]
fn every_cause_has_plain_words_that_fit_a_line() {
    let mut seen = Vec::new();
    for bit in ALL {
        let w = words(bit);
        assert!(w.starts_with(b"Battery: ") && w.len() < 256, "{bit}");
        assert!(!seen.contains(&w), "{bit} has its own sentence");
        seen.push(w);
    }
    let names = [(STA, &b"_STA"[..]), (INFO, b"_BIX or _BIF"), (STATUS, b"_BST")];
    for (bit, m) in names {
        assert!(words(bit).windows(m.len()).any(|x| x == m), "{bit} names its method");
    }
    assert!(words(0).is_empty() && words(1 << 7).is_empty());
    assert!(AGAIN.starts_with(b"Battery: ") && AGAIN.len() < 256);
}
