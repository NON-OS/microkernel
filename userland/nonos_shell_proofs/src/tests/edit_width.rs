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

//! Character widths: the generated tables are well formed, and characters
//! of each kind take the cells the Unicode Character Database gives them.

use nonos_shell::edit::width::{escaped, is_unsafe, shown_width, width};
use nonos_shell::edit::width_table::{UNICODE, WIDE, ZERO};

fn well_formed(name: &str, t: &[(u32, u32)]) {
    assert!(!t.is_empty(), "{name}");
    for &(lo, hi) in t {
        assert!(lo <= hi && hi <= 0x10FFFF, "{name}: {lo:#x}..{hi:#x}");
    }
    for w in t.windows(2) {
        assert!(
            w[0].1 + 1 < w[1].0,
            "{name}: {:#x}..{:#x} then {:#x}, unsorted, overlapping or unjoined",
            w[0].0,
            w[0].1,
            w[1].0
        );
    }
}

#[test]
fn the_tables_are_sorted_disjoint_and_from_a_named_unicode() {
    well_formed("ZERO", ZERO);
    well_formed("WIDE", WIDE);
    assert!(!UNICODE.is_empty());
    // No character is both a mark and wide.
    for &(lo, hi) in ZERO {
        for &(wlo, whi) in WIDE {
            assert!(hi < wlo || lo > whi, "{lo:#x}..{hi:#x} is in both");
        }
    }
}

#[test]
fn each_kind_of_character_takes_its_cells() {
    let cases: &[(char, usize)] = &[
        ('a', 1),
        ('~', 1),
        ('é', 1),
        ('Ø', 1),
        ('\u{0301}', 0),  // combining acute accent, Mn
        ('\u{20DD}', 0),  // combining enclosing circle, Me
        ('\u{FE0F}', 0),  // variation selector-16, Mn
        ('\u{E0100}', 0), // variation selector-17, Mn, past the BMP
        ('漢', 2),
        ('가', 2),       // Hangul syllable
        ('\u{FF21}', 2), // fullwidth A
        ('\u{3000}', 2), // ideographic space
        ('😀', 2),
        ('\u{1F9EA}', 2), // test tube, an emoji added in Unicode 11
        ('\u{1FAE8}', 2), // shaking face, added in Unicode 15
        ('\u{20000}', 2), // CJK extension B
        ('\u{0E33}', 1),  // Thai sara am, Lo
        ('\u{1F1E6}', 1), // regional indicator A: East_Asian_Width N
    ];
    for &(c, w) in cases {
        assert_eq!(width(c), w, "U+{:04X}", c as u32);
    }
}

#[test]
fn unsafe_characters_are_measured_by_their_escaped_form() {
    for c in [
        '\0', '\x1b', '\x7f', '\u{0085}', '\u{200B}', '\u{200D}', '\u{202E}', '\u{2066}',
        '\u{FEFF}',
    ] {
        assert!(is_unsafe(c), "U+{:04X}", c as u32);
        let mut buf = [0u8; 10];
        assert_eq!(shown_width(c), escaped(c, &mut buf).len());
    }
    let mut buf = [0u8; 10];
    assert_eq!(escaped('\u{E0100}', &mut buf), b"<U+E0100>");
    assert_eq!(escaped('\u{10FFFF}', &mut buf), b"<U+10FFFF>");
    assert_eq!(escaped('\x1b', &mut buf), b"^[");
}
