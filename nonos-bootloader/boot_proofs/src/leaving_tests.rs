// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The loader leaves the firmware only through tables that keep its own code
//! and stack in place and hold the entry, the stack and the handoff of the
//! kernel. The tables here have the shape map_identity.rs and
//! map_directmap.rs give them, held in a map from frame to entries.

#[path = "leaving_tables.rs"]
mod leaving_tables;

use crate::paging::constants::*;
use crate::paging::leaving::{Leaving, Stays, STACK_ROOM};
use crate::paging::walk::{walk, Reached};
use leaving_tables::{leaving, Tables, KERNEL, ROOT};

#[test]
fn a_loader_in_the_low_window_may_leave() {
    assert_eq!(Tables::of_the_loader().check(&leaving()), Ok(()));
}

#[test]
fn five_level_paging_is_refused_first() {
    let l = Leaving { five_level: true, image: (0, 0), ..leaving() };
    assert_eq!(Tables::of_the_loader().check(&l), Err(Stays::FiveLevel));
}

#[test]
fn every_page_of_the_image_has_to_stay() {
    let t = Tables::of_the_loader();
    let size = 0x10_0000;
    let last = IDENTITY_LOW_BYTES - size;
    assert_eq!(t.check(&Leaving { image: (last, size), ..leaving() }), Ok(()));
    for image in [
        (last, size + 1),
        (IDENTITY_LOW_BYTES, size),
        (0x80_0000_0000, size),
        (u64::MAX - 4, size),
        (last, 0),
    ] {
        assert_eq!(t.check(&Leaving { image, ..leaving() }), Err(Stays::Image), "{image:x?}");
    }
}

#[test]
fn an_image_that_would_not_run_or_would_move_is_refused() {
    let page = 0x18_0000_0000;
    for (phys, flags) in [(page, PTE_RW | PTE_NX), (page, 0), (page + 0x1000, PTE_RW)] {
        let mut t = Tables::of_the_loader();
        t.map(page, phys, 12, flags);
        let l = Leaving { image: (page, 0x1000), ..leaving() };
        assert_eq!(t.check(&l), Err(Stays::Image), "{flags:x}");
    }
}

#[test]
fn the_stack_has_to_stay_with_room_on_both_sides() {
    let t = Tables::of_the_loader();
    let top = IDENTITY_LOW_BYTES - STACK_ROOM;
    assert_eq!(t.check(&Leaving { stack: top, ..leaving() }), Ok(()));
    for stack in [top + 1, IDENTITY_LOW_BYTES + 0x1000_0000] {
        assert_eq!(t.check(&Leaving { stack, ..leaving() }), Err(Stays::Stack));
    }
}

#[test]
fn the_kernel_has_to_find_its_entry_its_stack_and_the_handoff() {
    let t = Tables::of_the_loader();
    for entry in [KERNEL + 0x1000, KERNEL + 0x2000, DIRECTMAP_BASE + 0x20_0000] {
        assert_eq!(t.check(&Leaving { entry, ..leaving() }), Err(Stays::Entry), "{entry:x}");
    }
    let past = DIRECTMAP_BASE + DIRECTMAP_SIZE;
    assert_eq!(t.check(&Leaving { kernel_stack: past, ..leaving() }), Ok(()));
    assert_eq!(t.check(&Leaving { kernel_stack: past + 16, ..leaving() }), Err(Stays::Handoff));
    assert_eq!(t.check(&Leaving { handoff: past, ..leaving() }), Err(Stays::Handoff));
    assert_eq!(t.check(&Leaving { handoff: KERNEL, ..leaving() }), Err(Stays::Handoff));
}

#[test]
fn a_walk_joins_what_each_level_allows() {
    let mut t = Tables::of_the_loader();
    let read = |t: &Tables, v| walk(&|a, i| t.read(a, i), ROOT, v);
    let inside = Reached { phys: 0x4012_3456, writable: true, runs: true };
    assert_eq!(read(&t, 0x4012_3456), Some(inside));
    let top = t.0.get_mut(&ROOT).unwrap();
    top[0] = top[0] & !PTE_RW | PTE_NX;
    assert_eq!(read(&t, 0x4012_3456), Some(Reached { writable: false, runs: false, ..inside }));
    t.0.get_mut(&ROOT).unwrap()[0] |= PTE_PS;
    assert_eq!(read(&t, 0x4012_3456), None);
}

#[test]
fn each_refusal_has_words_of_its_own_under_one_advice() {
    let all = [Stays::FiveLevel, Stays::Image, Stays::Stack, Stays::Entry, Stays::Handoff];
    for (i, a) in all.iter().enumerate() {
        assert!(a.words().starts_with("Memory layout: "));
        assert!(all[..i].iter().all(|b| b.words() != a.words()));
    }
}
