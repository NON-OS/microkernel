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

//! `nonos dev grant` and `nonos dev confirm` on the host: a phrase is
//! asked for only from the `may ask for` line, a confirm shows back exactly
//! the phrases its bits hold, and every answer the kernel gives a request
//! or a confirm has a line of its own, read from the kernel source so the
//! two cannot drift apart.

use nonos_dev::grant::{asked_said, asks, confirm_refused, grantable, granted};
use nonos_dev::{bits_of, parse, WORDS};

const KERNEL: &str = include_str!("../../../src/syscall/microkernel/dev_grant.rs");
const ERRNOS: &str = include_str!("../../../src/syscall/microkernel/errnos.rs");

fn asker() -> nonos_dev::Manifest {
    let text = "name: asker\nlanguage: rust\nneeds: run, talk to system services\n\
                may ask for: keep its own files\n";
    parse(text.as_bytes()).unwrap()
}

#[test]
fn only_a_phrase_of_may_ask_for_is_asked() {
    let m = asker();
    assert_eq!(grantable(&m, "keep its own files"), bits_of("keep its own files"));
    for phrase in ["run", "talk to system services", "use the network", "keep its files", ""] {
        assert_eq!(grantable(&m, phrase), None, "{phrase:?}");
    }
    assert_eq!(asks(&m), ["keep its own files"]);
    let none = parse(b"name: a\nlanguage: c\nneeds: run\n").unwrap();
    assert!(asks(&none).is_empty());
}

#[test]
fn a_confirm_shows_back_exactly_what_its_bits_hold() {
    for (word, bits) in WORDS {
        assert_eq!(granted(*bits), [*word]);
    }
    let window = bits_of("show a window").unwrap();
    assert!(granted(window & (window - 1)).is_empty(), "part of a window is no window");
    assert!(granted(0).is_empty());
}

/// The value the kernel gives `name` in errnos.rs.
fn errno(name: &str) -> i64 {
    let at = ERRNOS.find(&format!("pub const {name}: i64 = ")).expect(name);
    let rest = &ERRNOS[at..];
    let value = rest[rest.find('=').unwrap() + 1..rest.find(';').unwrap()].trim();
    value.parse().unwrap()
}

/// The errno name the kernel answers `error` with, from its `errno` match.
fn answered(error: &str) -> i64 {
    let at = KERNEL.find(&format!("GrantError::{error} => ")).expect(error);
    let rest = &KERNEL[at..];
    errno(rest[rest.find("=> ").unwrap() + 3..rest.find(',').unwrap()].trim())
}

#[test]
fn every_answer_to_a_request_has_its_own_line() {
    let errors = ["NotLocalBuild", "NotAskable", "NoCode", "Busy", "Spent"];
    let mut lines: Vec<&str> = errors.iter().map(|e| asked_said(answered(e)).expect(e)).collect();
    lines.push(asked_said(0).unwrap());
    let all = lines.len();
    lines.sort_unstable();
    lines.dedup();
    assert_eq!(lines.len(), all, "two answers share a line");
    assert_eq!(asked_said(-14), None, "a fault is said by its number");
}

#[test]
fn a_full_table_is_not_said_as_a_wrong_code() {
    let wrong = confirm_refused(answered("NotConfirmed"));
    assert!(wrong.starts_with("not the code"));
    let full = confirm_refused(answered("Full"));
    assert_ne!(full, wrong);
    assert!(full.starts_with("the code was right"));
}
