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

//! The form word of the named start (src/security/local_build/named_word.rs):
//! a bit of its own beside the routes alone, with a root, no certificate,
//! no trailer and a name of 1 to NAME_MAX bytes in the elf field; anything
//! else is EINVAL. The named bit is not the `elf_len == 0` of the tool form
//! (form_word_tests.rs). `MkProcSpawn` answers the bit EPERM before this
//! word is read (named_site_tests.rs).

use super::named_fixture::GOOD;
use crate::security::local_build::named_word::{well_formed, Word, NAMED_FORM, NAME_MAX, ROOT_MAX};
use crate::stdio_route::route::Routes;

use super::form::{self, RELEASE_FORM, TOOL_FORM};

#[test]
fn the_named_bit_is_its_own() {
    assert_eq!(NAMED_FORM, 1 << 10);
    assert_eq!(NAMED_FORM & (RELEASE_FORM | TOOL_FORM | 0x3f), 0);
    assert_eq!(ROOT_MAX, form::ROOT_MAX);
}

#[test]
fn the_well_formed_word_and_its_bounds() {
    assert!(well_formed(GOOD));
    assert!(well_formed(Word { manifest_len: 1, ..GOOD }));
    assert!(well_formed(Word { manifest_len: ROOT_MAX, ..GOOD }));
    assert!(well_formed(Word { reserved: NAMED_FORM | 0x11, ..GOOD }), "stdio routes beside");
    assert!(well_formed(Word { elf_len: 1, ..GOOD }));
    assert!(well_formed(Word { elf_len: NAME_MAX, ..GOOD }));
}

#[test]
fn a_bit_no_form_claims_or_stdin_route_3_is_einval() {
    for b in [6, 7].into_iter().chain(11..32) {
        assert!(!well_formed(Word { reserved: NAMED_FORM | 1 << b, ..GOOD }), "bit {b}");
    }
    assert!(!well_formed(Word { reserved: NAMED_FORM | 3 << 4, ..GOOD }), "stdin 3");
    assert!(!well_formed(Word { reserved: NAMED_FORM | 2 << 4, ..GOOD }), "stdin 2");
    // Beside the named bit, the word holds what the routes word reads, alone.
    let highs = (11..32).map(|b| 1u32 << b);
    for r in (0..1u32 << 12).filter(|r| r & NAMED_FORM == 0).chain(highs) {
        let w = Word { reserved: NAMED_FORM | r, ..GOOD };
        assert_eq!(well_formed(w), Routes::from_request(r).is_some(), "{r:#x}");
    }
}

#[test]
fn each_field_beside_the_named_form_is_einval() {
    let bad = [
        Word { reserved: 0, ..GOOD },
        Word { reserved: NAMED_FORM | RELEASE_FORM, ..GOOD },
        Word { reserved: NAMED_FORM | TOOL_FORM, ..GOOD },
        Word { cert_len: 64, ..GOOD },
        Word { trailer_len: 64, ..GOOD },
        Word { elf_len: 0, ..GOOD },
        Word { elf_len: NAME_MAX + 1, ..GOOD },
        Word { elf_len: u32::MAX, ..GOOD },
        Word { manifest_len: 0, ..GOOD },
        Word { manifest_len: ROOT_MAX + 1, ..GOOD },
        Word { manifest_len: u32::MAX, ..GOOD },
    ];
    for w in bad {
        assert!(!well_formed(w), "{w:?}");
    }
}
