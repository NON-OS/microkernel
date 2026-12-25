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
//! A device's name made safe to show: what is not text, every control
//! The name a device advertised, made safe to show (panel/name.rs), fed
//! names cut short, grown past their end, with octets set to their
//! extremes and runs repeated, from `corpus/names`. Whatever comes, it
//! shows no control character and none that reorders or hides text, at
//! most `SHOWN_MAX` characters, no run of spaces and no space at either
//! end, or shows none at all; and it never panics.

use crate::bluetooth::panel::name::{shown, SHOWN_MAX};
use crate::fuzz_mut::{each, inputs};

const NAMES: [&str; 5] = [
    include_str!("../../corpus/names/plain.hex"),
    include_str!("../../corpus/names/accents.hex"),
    include_str!("../../corpus/names/tricks.hex"),
    include_str!("../../corpus/names/broken_utf8.hex"),
    include_str!("../../corpus/names/longest.hex"),
];

/// The characters that reorder or hide text: the bidirectional embeddings,
/// overrides and isolates, the marks, and the zero-width space, joiners
/// and byte-order mark.
fn hides(c: char) -> bool {
    matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        || c == '\u{feff}'
}

#[test]
fn names_cut_grown_and_repeated_are_shown_safe_or_not_at_all() {
    each(&inputs(&NAMES, 0x5eed_a3e5, 6_000), |raw| {
        let Some(s) = shown(raw) else { return };
        let t = s.as_str();
        assert!(!t.is_empty() && t.chars().count() <= SHOWN_MAX, "{t:?}");
        assert!(t.chars().all(|c| !c.is_control() && !hides(c)), "{t:?}");
        assert!(!t.contains("  ") && !t.starts_with(' ') && !t.ends_with(' '), "{t:?}");
    });
}
