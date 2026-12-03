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


//! A developer root's confirmation code reaches the console and never the
//! serial tail, which MkLogTail hands to any AttestRead holder on the
//! standard and desktop images. With the code in the tail, a capsule that
//! asks to enrol a root (EnrolDevRoot) and reads the tail (AttestRead), or
//! two that collude, approve their own root with no one at the machine.

const CONSENT: &str = include_str!("../../../src/security/dev_roots/consent.rs");
const CORE: &str = include_str!("../../../src/sys/serial/core.rs");
const PRINT: &str = include_str!("../../../src/sys/serial/print.rs");
const LINE: &str = include_str!("../../../src/sys/serial/line.rs");

/// The body of `fn name` in `src`, to its closing brace at column 0 or 4.
fn body<'a>(src: &'a str, name: &str) -> &'a str {
    let at = src.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("fn {name}"));
    let rest = &src[at..];
    let end = rest.find("\n}\n").or_else(|| rest.find("\n    }\n")).expect("end of fn");
    &rest[..end]
}

#[test]
fn the_code_goes_out_by_the_unkept_line_alone() {
    let code: Vec<&str> =
        CONSENT.lines().filter(|l| l.contains("challenge") && !l.trim_start().starts_with("//")).collect();
    let printed: Vec<&&str> = code.iter().filter(|l| l.contains(".dec(")).collect();
    assert_eq!(printed.len(), 1, "the code is printed once: {code:?}");
    assert!(printed[0].trim_end().ends_with(".end_unkept();"), "{}", printed[0]);
    // Nothing else in the file hands the code to a print.
    for l in &code {
        for p in ["println(", "print(", "line(", "log::", "log_"] {
            assert!(!l.contains(p), "the code reaches {p}: {l}");
        }
    }
}

#[test]
fn the_unkept_path_never_touches_the_tail() {
    let unkept = body(CORE, "write_byte_unkept");
    assert!(!unkept.contains("tail"), "{unkept}");
    assert!(unkept.contains("console::write_byte"));
    let line = body(PRINT, "line_unkept");
    assert!(line.contains("write_byte_unkept(") && !line.contains("write_byte(ch)"), "{line}");
    assert!(!line.contains("tail"));
    let end = body(LINE, "end_unkept");
    assert!(end.contains("line_unkept("), "{end}");
    // The kept path still keeps: only the secret line skips the tail.
    let kept = body(CORE, "write_byte");
    assert!(kept.contains("tail::keep(ch)"), "{kept}");
}
