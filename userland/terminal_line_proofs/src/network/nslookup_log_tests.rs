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

//! The line `nslookup` leaves on the debug log: what a booted row judges a
//! lookup by, since its answer is painted on the screen only.

use super::nslookup_log::{line, Ended};

#[test]
fn each_end_is_said_in_one_line_and_never_the_name() {
    let cases: [(Ended, &[u8]); 7] = [
        (Ended::Answered, b"[TERM-DNS] lookup answered\n"),
        (Ended::NoService, b"[TERM-DNS] lookup not sent: no name service on this boot\n"),
        (Ended::NotDirect, b"[TERM-DNS] lookup not sent: the chosen network is not Direct\n"),
        (Ended::Offline, b"[TERM-DNS] lookup not sent: no network address\n"),
        (Ended::Refused(12), b"[TERM-DNS] lookup refused by net.dns with code 12\n"),
        (Ended::Refused(u16::MAX), b"[TERM-DNS] lookup refused by net.dns with code 65535\n"),
        (Ended::NotAnswered, b"[TERM-DNS] lookup not answered by net.dns\n"),
    ];
    for (ended, want) in cases {
        assert_eq!(line(ended), want, "{ended:?}");
    }
    assert_eq!(line(Ended::Refused(0)), b"[TERM-DNS] lookup refused by net.dns with code 0\n");
}

const RUN: &str = include_str!("../../../capsule_terminal/src/command/builtin/nox/nslookup.rs");
const GATE: &str =
    include_str!("../../../capsule_terminal/src/command/builtin/nox/nslookup_gate.rs");

/*
 * A lookup on Direct left nothing on serial, so a booted row could not tell
 * keys that never came from a lookup refused or one never answered. Every
 * way out of it now gives its end, and the end is said once.
 */
#[test]
fn every_way_a_lookup_ends_is_said_once() {
    let run = &RUN[RUN.find("pub fn run(").unwrap()..RUN.find("fn look_up(").unwrap()];
    assert!(run.contains("let ended = look_up(state, host);"));
    assert!(run.contains("debug_line(nslookup_log::line(ended).as_ref())"));
    assert!(run.contains("ended == Ended::Answered"));
    let body = &RUN[RUN.find("fn look_up(").unwrap()..];
    for end in [
        "return Ended::NoService;",
        "return why;",
        "return Ended::NotAnswered;",
        "return Ended::Refused(code);",
    ] {
        assert_eq!(body.matches(end).count(), 1, "{end}");
    }
    assert!(body.trim_end().ends_with("Ended::Answered\n}"));
    assert_eq!(RUN.matches("debug_line(").count(), 1);
    assert!(!body.contains("return false") && !body.contains("return true"));
    assert_eq!(GATE.matches("return Some(Ended::NotDirect);").count(), 1);
    assert_eq!(GATE.matches("return Some(Ended::Offline);").count(), 1);
}
