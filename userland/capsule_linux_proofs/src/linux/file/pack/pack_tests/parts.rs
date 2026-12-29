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

//! A package laid down in several packs (store/pack/paths.rs, parted.rs):
//! each part's name reads back as its package and number, the closure of a
//! run names a part by its package, and the record is a name of its own
//! that no pack's is.

use super::super::paths::{pack_path, part_of, part_path, parts_path};
use super::*;

const ALL: [Family; 3] = [Family::Alpine, Family::Debian, Family::Pacman];

#[test]
fn a_part_reads_back_as_its_package_and_number() {
    for f in ALL {
        for n in [1, 2, 9, 10, 256] {
            let at = part_path(f, "simplex-chat", n);
            assert_eq!(part_of(f, &at), Some((&b"simplex-chat"[..], n)), "{f:?} {n}");
            assert_eq!(package_of(f, &at), Some(&b"simplex-chat"[..]), "the closure names it");
        }
        assert_eq!(part_of(f, &pack_path(f, "simplex-chat")), None, "a whole pack is no part");
        for other in ALL.into_iter().filter(|o| *o != f) {
            assert_eq!(part_of(other, &part_path(f, "vim", 1)), None, "another family's");
        }
    }
}

#[test]
fn only_a_plain_number_after_the_mark_is_a_part() {
    let f = ALL[0];
    let dir =
        |tail: &str| [pack_path(f, "x").strip_suffix(b"x.pack").unwrap(), tail.as_bytes()].concat();
    for not in ["vim~0.pack", "vim~01.pack", "vim~.pack", "vim~1a.pack", "~1.pack", "vim~1000.pack"]
    {
        assert_eq!(part_of(f, &dir(not)), None, "{not}");
    }
    assert_eq!(part_of(f, &dir("a~b~3.pack")), Some((&b"a~b"[..], 3)), "the last mark");
    assert_eq!(part_of(f, &trailer_of(&part_path(f, "vim", 1))), None, "a trailer is no part");
}

#[test]
fn the_record_of_parts_is_no_pack() {
    for f in ALL {
        let at = parts_path(f, b"simplex-chat");
        assert_eq!(package_of(f, &at), None);
        assert_eq!(part_of(f, &at), None);
        assert!(at.starts_with(b"/linux-packs/"));
    }
}
