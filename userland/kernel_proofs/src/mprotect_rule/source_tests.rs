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

//! The order the kernel takes the steps the model and the rules assume.

const MPROTECT: &str = include_str!("../../../../src/syscall/microkernel/memory/mprotect.rs");
const MUNMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/munmap.rs");
const VIEW: &str = include_str!("../../../../src/syscall/microkernel/memory/protect_view.rs");
const REPROTECT: &str =
    include_str!("../../../../src/memory/paging/manager/mapping/reprotect_in_asid.rs");
const SPAN: &str =
    include_str!("../../../../src/memory/paging/manager/api/span_reprotect_in_asid.rs");
const FOREIGN: &str =
    include_str!("../../../../src/memory/paging/manager/api/span_protect_in_asid.rs");
const RELRO: &str = include_str!("../../../../src/elf/loader/core/relro.rs");
const SPACE: &str = include_str!("../../../../src/memory/paging/types/address_space.rs");
const CLEANUP: &str =
    include_str!("../../../../src/memory/paging/manager/address_space/cleanup.rs");
const CAPS: &str = include_str!("../../../../src/syscall/contract/cap_table/mk_proc.rs");
const CHECKS: &str = include_str!("../../../../src/syscall/caps/checks/memory.rs");

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("{what:?} not in the kernel source"))
}

#[test]
fn mprotect_judges_every_page_under_the_lock_before_it_changes_any() {
    let order = [
        "call_pages(addr, length, prot)",
        "let (asid, _space) = match hold_own() {",
        "busy::begin(start,",
        "View::read(asid, at(first), count, between)",
        "let pages = (0..count as usize).map(|i| view.page(i));",
        "first_refusal(pages, prot)",
        "reprotect_span_in_asid(",
        "judge_then_change(pages, read, judge, change)",
    ];
    let places: Vec<usize> = order.iter().map(|w| at(MPROTECT, w)).collect();
    assert!(places.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    // Named, so the lock is held to the end of the call, after the round.
    assert!(!MPROTECT.contains("let (asid, _) = match hold_own()"));
}

#[test]
fn munmap_unmaps_under_the_same_lock() {
    let held = at(MUNMAP, "let held = match hold_own() {");
    let gone = at(MUNMAP, "let gone = unmap_range(pid, addr, pages);");
    let free = at(MUNMAP, "drop(held);");
    assert!(held < gone && gone < free);
}

#[test]
fn one_round_after_the_last_page_and_the_frame_kept() {
    let walk = at(SPAN, "for i in 0..pages {");
    let round = at(SPAN, "flush_tlb_range_smp(start, pages, asid);");
    assert!(walk < round && SPAN.contains("if changed > 0 {"));
    assert_eq!(SPAN.matches("flush_tlb_range_smp(").count(), 1);
    assert!(at(SPAN, "between(i);") < at(SPAN, "m.reprotect_in_asid("), "windows outside the lock");
    assert!(FOREIGN.contains("m.reprotect_in_asid(asid, va, permissions, None, &PAGING_STATS)"));
}

#[test]
fn a_reprotect_keeps_the_memory_type_and_the_record() {
    let kept = "reprotect_bits(permissions, recorded, leaf)";
    assert!(REPROTECT.contains(kept), "the rule of bits_tests.rs is what is installed");
    let leaf = at(REPROTECT, "self.leaf_in_asid(asid, va).ok_or(PagingError::PageNotMapped)?");
    let ruled = at(REPROTECT, kept);
    let install = at(REPROTECT, "self.install_mapping_in_asid(asid, va, frame,");
    let record = at(REPROTECT, "mapping.permissions = permissions;");
    assert!(leaf < ruled && ruled < install && install < record, "leaf, rule, install, record");
    let recorded = at(REPROTECT, "let recorded = self.mappings.get(&key).map(|m| m.permissions);");
    let typed = at(REPROTECT, "memory_type_of_pte(pte_memory_type(entry))");
    assert!(recorded < ruled && typed < ruled, "the type of the leaf and of the record");
    assert!(REPROTECT.contains("is_wx_violation()") && REPROTECT.contains("PagePermissions::COW"));
}

#[test]
fn the_view_holds_clock_surface_device_and_block_pages() {
    for held in [
        "clock::page::is_frame(frame)",
        "self.surfaces.binary_search(&(leaf & FRAME))",
        "touches_device_window(\n                            va.as_u64(),\n                            PAGE_SIZE as u64,",
        "held: true",
    ] {
        assert!(VIEW.contains(held), "{held}");
    }
    assert!(VIEW.contains("relro_in_asid(asid)"));
}

#[test]
fn relro_is_noted_with_the_space_and_goes_with_it() {
    let made_ro = at(RELRO, "map_page_in_asid(target_asid, VirtAddr::new(va), pa, ro)");
    let noted = at(RELRO, "api::note_relro_in_asid(");
    assert!(made_ro < noted);
    assert!(SPACE.contains("pub relro: Option<(u64, u64)>,") && SPACE.contains("relro: None"));
    assert!(CLEANUP.contains("self.address_spaces.remove(&asid)"));
}

#[test]
fn the_call_takes_the_memory_capability_as_munmap() {
    assert!(CAPS.contains("SyscallNumber::MkMprotect => caps.can_protect_memory(),"));
    let check = at(CHECKS, "pub fn can_protect_memory(&self) -> bool {");
    assert!(CHECKS[check..].contains("self.grants(Capability::Memory) && self.is_valid()"));
}
