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

//! Every place that makes or frees an x86_64 page table does it through
//! `table_frames`: none takes a frame from the allocator, zeroes a table
//! with a raw write, or frees a table frame itself. Teardown frees one
//! other kind of frame, the RAM a user leaf named. The files are read whole.

const SITES: [(&str, &str); 6] = [
    (
        "paging/manager/mapping/tables.rs",
        include_str!("../../../../../src/memory/paging/manager/mapping/tables.rs"),
    ),
    (
        "paging/manager/address_space/kernel_half.rs",
        include_str!("../../../../../src/memory/paging/manager/address_space/kernel_half.rs"),
    ),
    (
        "paging/manager/address_space/create.rs",
        include_str!("../../../../../src/memory/paging/manager/address_space/create.rs"),
    ),
    (
        "paging/manager/address_space/cleanup.rs",
        include_str!("../../../../../src/memory/paging/manager/address_space/cleanup.rs"),
    ),
    ("mmu/mmu/page_tables.rs", include_str!("../../../../../src/memory/mmu/mmu/page_tables.rs")),
    ("mmu/mmu/mapping/page.rs", include_str!("../../../../../src/memory/mmu/mmu/mapping/page.rs")),
];
const TEARDOWN: &str =
    include_str!("../../../../../src/memory/paging/manager/address_space/teardown.rs");

#[test]
fn no_table_site_takes_zeroes_or_frees_a_frame_itself() {
    for (name, text) in SITES {
        for raw in ["allocate_frame(", "deallocate_frame(", "write_bytes("] {
            assert!(!text.contains(raw), "{name} calls {raw}");
        }
    }
    let uses = |t: &str| t.contains("table_frames::take()") || t.contains("table_frames::give(");
    assert!(SITES.iter().filter(|(n, _)| !n.ends_with("page.rs")).all(|(_, t)| uses(t)));
}

#[test]
fn teardown_gives_tables_back_and_frees_only_leaf_ram() {
    assert_eq!(TEARDOWN.matches("table_frames::give(").count(), 2, "subtree and PDPT");
    assert_eq!(TEARDOWN.matches("deallocate_frame(").count(), 1, "the leaf's RAM");
    let flat: String = TEARDOWN.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(flat.contains("||_=frame_alloc::deallocate_frame(PhysAddr::new(next_phys)),);"));
}

#[test]
fn a_table_is_zeroed_before_it_is_linked_and_before_it_goes_back() {
    let text = include_str!("../../../../../src/memory/paging/table_frames.rs");
    let flat: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let take =
        &flat[flat.find("pubfntake()").expect("take")..flat.find("pubfngive(").expect("give")];
    assert!(take.contains("super::entry_store::clear(unsafe{table(pa)});Some(pa)"));
    let give = &flat[flat.find("pubfngive(").expect("give")..];
    let zero = give.find("super::entry_store::clear(unsafe{table(pa)});").expect("zeroed");
    assert!(zero < give.find("super::table_pool::give(pa)").expect("back to the pool"));
    assert!(
        take.contains("#[cfg(feature=\"nonos-ro-page-tables\")]letpa=super::table_pool::take()?;")
    );
}
