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

//! A new image pages and a new stack are installed only where nothing is
//! mapped (NKA-2026-042). Installed over a mapped page, the old leaf was
//! replaced and its frame held by nothing for good. RELRO remap of a page
//! it mapped itself still replaces.

const INSTALL: &str = include_str!("../../../src/memory/paging/manager/mapping/install_in_asid.rs");
const POPULATE: &str = include_str!("../../../src/elf/loader/core/load_segment/populate_page.rs");
const STACK: &str = include_str!("../../../src/kernel_core/process_spawn/user_stack.rs");
const RELRO: &str = include_str!("../../../src/elf/loader/core/relro.rs");

#[test]
fn the_installer_refuses_a_present_leaf_before_it_writes() {
    let refuse = INSTALL.find("if fresh && pte_is_present(old) {").expect("the refusal");
    let write = INSTALL.find("store(&mut l1[l1_idx], descriptor::leaf(").expect("the write");
    assert!(refuse < write);
}

#[test]
fn image_pages_and_stack_pages_are_fresh_and_relro_still_replaces() {
    assert!(POPULATE.contains("map_page_fresh_in_asid(target_asid, page_va, frame, perms)"));
    assert!(STACK.contains("map_page_fresh_in_asid(asid, va, frame, perms)"));
    assert!(!POPULATE.contains("map_page_in_asid(") && !STACK.contains(" map_page_in_asid("));
    assert!(RELRO.contains("map_page_in_asid(target_asid, VirtAddr::new(va), pa, ro)"));
}
