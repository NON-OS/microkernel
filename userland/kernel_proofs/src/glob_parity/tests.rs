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

use super::{kernel_match, tool_match};

/// Every string over `a`, `b`, `.` and `*` up to four characters.
fn words() -> Vec<String> {
    let mut out = vec![String::new()];
    let mut layer = vec![String::new()];
    for _ in 0..4 {
        let next: Vec<String> = layer
            .iter()
            .flat_map(|w| ["a", "b", ".", "*"].iter().map(move |c| format!("{w}{c}")))
            .collect();
        out.extend(next.iter().cloned());
        layer = next;
    }
    out
}

#[test]
fn the_kernel_rule_names_what_a_wildcard_is() {
    let cases = [
        ("a.*", "a", true),
        ("a.*", "a.b", true),
        ("a.*", "a.b.c", true),
        ("a.*", "ab", false),
        ("a.*", "b.a", false),
        ("a.b.*", "a.b", true),
        (".*", "", true),
        ("a*", "ab", false),
        ("a*", "a*", true),
        ("*", "a", false),
        ("a.b*", "a.bc", false),
        ("systems.nonos.terminal", "systems.nonos.terminal", true),
        ("systems.nonos.terminal", "systems.nonos.terminal2", false),
    ];
    for (glob, name, want) in cases {
        assert_eq!(kernel_match(glob, name), want, "kernel: {glob} on {name}");
    }
}

#[test]
fn the_tool_decides_every_pair_as_the_kernel_does() {
    let w = words();
    for glob in &w {
        for name in &w {
            assert_eq!(tool_match(glob, name), kernel_match(glob, name), "{glob:?} on {name:?}");
        }
    }
}
