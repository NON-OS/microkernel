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

//! What a page MkMmap maps may do, by the rule of page_bits.rs, and
//! that MkMmap asks it (perms.rs, mmap.rs).

use super::consts::{MAP_GUARDED, PROT_EXEC, PROT_READ, PROT_WRITE};
use super::page_bits::{page_bits, PageBits};

const PERMS: &str = include_str!("../../../../src/syscall/microkernel/memory/perms.rs");
const MMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/mmap.rs");

const fn bits(user: bool, write: bool, exec: bool) -> PageBits {
    PageBits { user, write, exec }
}

#[test]
fn prot_none_gives_a_page_the_program_cannot_touch() {
    assert_eq!(page_bits(0), bits(false, false, false));
}

#[test]
fn each_protection_gives_its_bits_and_read_with_them() {
    assert_eq!(page_bits(PROT_READ), bits(true, false, false));
    assert_eq!(page_bits(PROT_WRITE), bits(true, true, false), "write is read and write");
    assert_eq!(page_bits(PROT_READ | PROT_WRITE), bits(true, true, false));
    assert_eq!(page_bits(PROT_EXEC), bits(true, false, true), "execute is read and execute");
    assert_eq!(page_bits(PROT_READ | PROT_EXEC), bits(true, false, true));
}

#[test]
fn only_read_write_and_execute_reach_the_page() {
    for prot in 0..8u32 {
        assert_eq!(page_bits(prot), page_bits(prot | 0x8 | 0x10 | 0x80), "{prot:#x}");
        let b = page_bits(prot);
        assert_eq!(b.user, prot != 0, "{prot:#x}: the user bit only with a protection");
    }
}

#[test]
fn mmap_masks_the_guard_bit_and_maps_through_the_rule() {
    assert!(MMAP.contains("let perms = page_permissions(prot & !MAP_GUARDED);"));
    assert!(!MMAP.contains("PagePermissions::USER"), "no user bit set outside the rule");
    assert_eq!(page_bits(MAP_GUARDED), page_bits(0), "the guard bit alone is no protection");
}

#[test]
fn the_kernel_side_sets_user_only_from_the_rule() {
    let user = PERMS.find("if bits.user {").expect("the user bit is asked of the rule");
    let set = PERMS.find("perms | PagePermissions::USER").expect("and set there");
    assert!(user < set);
    assert_eq!(PERMS.matches("PagePermissions::USER").count(), 1, "nowhere else");
    assert!(PERMS.contains("let mut perms = PagePermissions::READ;"), "present, frame kept");
}
