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

//! A line ended with end_unkept goes to the console's unkept write alone,
//! never through the kept one whose bytes MkLogTail hands back; so does a
//! fatal line ended with end_fatal_unkept, the line of a trap from user mode
//! and the page walk under it.

use super::line::Line;
use super::print::{UNKEPT, WRITES};

#[test]
fn an_unkept_line_never_reaches_the_kept_write() {
    let marker = b"  Confirmation code: 482913";
    let mut l = Line::new();
    l.str(b"  Confirmation code: ").dec(482913);
    l.end_unkept();
    assert!(UNKEPT.lock().unwrap().iter().any(|w| w == marker));
    assert!(
        !WRITES.lock().unwrap().iter().any(|w| w.windows(6).any(|x| x == b"482913")),
        "the code went through the kept write"
    );
}

#[test]
fn a_fatal_unkept_line_never_reaches_the_kept_write() {
    let marker = b"[TRAP PF] cpl=3 rip=0x0000000000402832 cr3=0x0000000001234000";
    let mut l = Line::new();
    l.str(&marker[..]);
    l.end_fatal_unkept();
    assert!(UNKEPT.lock().unwrap().iter().any(|w| w == marker));
    assert!(
        !WRITES.lock().unwrap().iter().any(|w| w == marker),
        "the trap line went through the kept write"
    );
}

const CORE: &str = include_str!("../../../../src/sys/serial/core.rs");
const TRAP: &str = include_str!("../../../../src/arch/x86_64/diag/dump_trap.rs");
const WALK: &str = include_str!("../../../../src/arch/x86_64/diag/walk_fault.rs");

/// The text of `src` from `from` to the first `to` after it.
fn from_to<'a>(src: &'a str, from: &str, to: &str) -> &'a str {
    let at = src.find(from).unwrap_or_else(|| panic!("no {from}"));
    let rest = &src[at..];
    &rest[..rest.find(to).unwrap_or_else(|| panic!("no {to} after {from}"))]
}

#[test]
fn the_fatal_unkept_writer_writes_the_console_alone() {
    // The same bounded writer of fatal.rs as the kept line, with the byte
    // writer that skips the tail in place of the one that keeps it.
    let unkept = from_to(CORE, "pub fn write_fatal_line_unkept(", "\n}\n");
    assert!(unkept.contains("speak();"), "{unkept}");
    assert!(
        unkept.contains("write_bounded(tries, &LOST, lock, write_byte_unkept, &parts)"),
        "{unkept}"
    );
    let kept = from_to(CORE, "pub fn write_fatal_line(", "\n}\n");
    assert!(kept.contains("write_bounded(tries, &LOST, lock, write_byte, &parts)"), "{kept}");
    let strip = |s: &str| s.replace("write_byte_unkept", "write_byte").replace("_unkept(", "(");
    assert_eq!(strip(unkept), strip(kept), "the two writers differ in the byte writer alone");
}

#[test]
fn a_user_trap_and_its_walk_end_unkept_and_a_kernel_trap_kept() {
    let ends = from_to(TRAP, "if cpl == 3 {", "if let (3, Some(c))");
    assert!(ends.contains("l.end_fatal_unkept();\n    } else {\n        l.end_fatal();"), "{ends}");
    // The walk is printed for a user-mode fault alone, and never kept.
    assert!(TRAP.contains(
        "if let (3, Some(c)) = (cpl, cr2) {\n        super::walk_fault::print_walk(cr3, c);"
    ));
    assert!(WALK.contains("l.end_fatal_unkept();") && !WALK.contains("l.end_fatal();"));
}
