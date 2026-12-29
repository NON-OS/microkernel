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
//! that no pack's is. Taken out, the record goes first, so a crash or a
//! held part at any step never leaves a record over fewer parts than it
//! names.

use super::super::paths::{pack_path, part_of, part_path, parts_path};
use super::super::swap::take_all;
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

/// A package in three parts as the store holds it, each with its trailer,
/// and a pack of another package beside it.
fn parted() -> (Model, Vec<u8>, Vec<Vec<u8>>) {
    let f = ALL[1];
    let (record, parts) = (parts_path(f, b"core"), (1..=3).map(|n| part_path(f, "core", n)));
    let parts: Vec<Vec<u8>> = parts.collect();
    let mut m = Model::default();
    for at in parts.iter().chain([&record, &pack_path(f, "libc6")]) {
        m.files.insert(at.clone(), at.clone());
        m.files.insert(trailer_of(at), minted(at));
    }
    (m, record, parts)
}

#[test]
fn taking_parts_out_takes_the_record_first_and_every_part_after() {
    let (mut m, record, parts) = parted();
    assert_eq!(take_all(&mut m, &record, &parts), Ok(()));
    let left: Vec<_> = m.files.keys().cloned().collect();
    let libc = pack_path(ALL[1], "libc6");
    assert_eq!(left, [libc.clone(), trailer_of(&libc)], "the other package stays, all else goes");
}

#[test]
fn a_crash_at_any_step_leaves_no_record_over_fewer_parts() {
    let (whole, record, parts) = parted();
    for steps in 0..16 {
        let mut m = Model { steps: Some(steps), ..whole.clone() };
        let done = take_all(&mut m, &record, &parts).is_ok();
        let all_there = parts.iter().all(|p| m.files.contains_key(p));
        assert!(!m.files.contains_key(&record) || all_there, "step {steps}: a record over a gap");
        assert_eq!(done, parts.iter().all(|p| !m.files.contains_key(p)), "step {steps}");
    }
}

#[test]
fn a_held_part_stops_the_taking_with_the_record_already_gone() {
    let (whole, record, parts) = parted();
    let mut m = Model { held: Some(parts[1].clone()), ..whole };
    assert_eq!(take_all(&mut m, &record, &parts), Err(Held::InUse));
    assert!(!m.files.contains_key(&record), "no part is served once any is out");
    assert!(m.files.contains_key(&parts[1]), "the held part is left to its run");
}

/// The install's own steps (install/place/land.rs), read as written: a
/// package that fits one pack drops the parts of what it was before the
/// pack goes in, and one in parts takes all of what it was out first.
#[test]
fn an_install_never_serves_one_pack_beside_old_parts() {
    const LAND: &str =
        include_str!("../../../../../../capsule_linux/src/linux/install/place/land.rs");
    let body = |name: &str| {
        let at = LAND.find(&format!("fn {name}(")).expect(name);
        &LAND[at..at + LAND[at..].find("\n}\n").expect("end")]
    };
    let one = body("land");
    let (dropped, put) = (one.find("drop_parts(chosen(), name)"), one.find("put(chosen(), name,"));
    assert!(dropped.is_some() && put.is_some() && dropped < put, "{one}");
    let several = body("land_parts");
    let (removed, first) = (several.find("remove(chosen(), name)"), several.find("put_part("));
    assert!(removed.is_some() && first.is_some() && removed < first, "{several}");
}
