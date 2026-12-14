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

//! Where the kernel takes the lock of the address space besides MkMprotect
//! and MkMunmap, and the frame check the change makes all the same.

const MMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/mmap.rs");
const MPROTECT: &str = include_str!("../../../../src/syscall/microkernel/memory/mprotect.rs");
const MUNMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/munmap.rs");
const HELD: &str = include_str!("../../../../src/kernel_core/surface_registry/pin/held_frames.rs");
const REPROTECT: &str =
    include_str!("../../../../src/memory/paging/manager/mapping/reprotect_in_asid.rs");
const SPAN: &str =
    include_str!("../../../../src/memory/paging/manager/api/span_reprotect_in_asid.rs");

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("{what:?} not in the kernel source"))
}

/// The rollback of map_fresh unmaps pages, so sys_mmap holds the lock from
/// the check of the range to the end of the rollback (model_rollback_tests).
#[test]
fn mmap_checks_maps_and_rolls_back_under_the_lock() {
    let held = at(MMAP, "let held = match hold_own() {");
    let checked = at(MMAP, "any_mapped(base, pages)");
    let reserved = at(MMAP, "reserve_fixed(base, pages)");
    let mapped = at(MMAP, "let mapped = map_fresh(base, pages, perms);");
    let dropped = at(MMAP, "drop(held);");
    // The last release is the rollback; one before the lock gives back a
    // range only when no slot was found, before anything was mapped.
    let released = MMAP.rfind("release_va(base, pages)").unwrap_or(0);
    assert!(at(MMAP, "release_va(base, pages)") < checked, "the EAGAIN release maps nothing");
    assert!(held < checked && checked < reserved && reserved < mapped, "lock first");
    assert!(mapped < dropped && dropped < released, "held to the end of the rollback");
}

#[test]
fn the_change_asks_for_the_frame_judged_and_stops_at_another() {
    assert!(MPROTECT.contains("|i| view.frame(i), between)"));
    let frame = at(SPAN, "let frame = judged(i);");
    let asked = at(SPAN, "permissions, Some(frame), &PAGING_STATS)");
    let stop = at(SPAN, "if done.is_err() {\n            break;\n        }");
    assert!(frame < asked && asked < stop);
    let leaf = at(REPROTECT, "let frame = PhysAddr::new(pte_address(entry));");
    let judged = at(REPROTECT, "if judged.is_some_and(|j|");
    let install = at(REPROTECT, "self.install_mapping_in_asid(");
    assert!(leaf < judged && judged < install, "refused before anything is written");
}

#[test]
fn surface_frames_are_looked_up_for_the_range_under_the_gate() {
    let busy = at(MPROTECT, "busy::begin(start,");
    let view = at(MPROTECT, "protect(&own, start, pages, prot)");
    assert!(busy < view, "busy before the gate, as before");
    let gate = at(HELD, "let _gate = lock_responsive(&GATE);");
    let slots = at(HELD, "let slots = lock_responsive(&SLOTS);");
    let orphans = at(HELD, "let orphans = lock_responsive(&ORPHANS);");
    assert!(gate < slots && slots < orphans, "GATE, then SLOTS, then ORPHANS");
    assert!(!HELD.contains(".lock()"), "every lock taken the responsive way");
    let found = at(HELD, "held(frame.as_u64() & !0xFFF);");
    let freed = at(HELD, "drop(orphans);");
    assert!(orphans < found && found < freed, "each frame told under every lock");
    assert!(!HELD.contains("Vec") && !HELD.contains(".collect()"), "no copy of any frame held");
}

#[test]
fn munmap_trims_the_relro_span_under_the_lock() {
    let gone = at(MUNMAP, "let gone = unmap_range(pid, addr, pages);");
    let trim = at(MUNMAP, "trim_relro_in_asid(*asid, addr, addr + pages * PAGE_SIZE as u64);");
    let free = at(MUNMAP, "drop(held);");
    assert!(gone < trim && trim < free);
}
