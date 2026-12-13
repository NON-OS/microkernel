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

//! What a reprotect installs, by the rule of the kernel
//! (memory/paging/manager/mapping/reprotect_bits.rs): the access bits asked
//! for, the memory type of the leaf and of the record. MkMprotect and the foreign peer path
//! (span_protect_in_asid.rs) both reach it through reprotect_in_asid.

use super::super::reprotect_bits::reprotect_bits;
use crate::memory::paging::constants::{PTE_CACHE_DISABLE, PTE_DEVICE, PTE_WRITE_THROUGH};
use crate::memory::paging::types::PagePermissions as P;

const TYPES: [P; 3] = [P::NO_CACHE, P::WRITE_THROUGH, P::DEVICE];

fn memory_type() -> u32 {
    TYPES.iter().fold(0, |a, t| a | t.bits())
}

fn types(mask: u32) -> P {
    (0..3).filter(|i| mask & (1 << i) != 0).fold(P::empty(), |a, i| a.union(TYPES[i]))
}

fn asked() -> impl Iterator<Item = P> {
    let access = [P::READ, P::WRITE, P::EXECUTE, P::USER];
    (0u32..16).flat_map(move |a| {
        let base = (0..4).filter(|i| a & (1 << i) != 0).fold(P::empty(), |p, i| p.union(access[i]));
        (0u32..8).map(move |t| base.union(types(t)))
    })
}

#[test]
fn every_recorded_memory_type_is_kept_whatever_is_asked() {
    for recorded in 0u32..8 {
        let record = P::READ.union(P::USER).union(types(recorded));
        for ask in asked() {
            let got = reprotect_bits(ask, Some(record), P::empty());
            assert_eq!(got.bits() & memory_type(), types(recorded).bits(), "{ask:?} {record:?}");
            assert_eq!(got.bits() & !memory_type(), ask.bits() & !memory_type(), "{ask:?}");
        }
    }
}

#[test]
fn a_register_page_made_read_only_stays_a_register_page() {
    let device = P::USER.union(P::READ).union(P::WRITE).union(P::NO_CACHE).union(P::DEVICE);
    let got = reprotect_bits(P::USER.union(P::READ), Some(device), P::empty());
    assert_eq!(got, P::USER.union(P::READ).union(P::NO_CACHE).union(P::DEVICE));
}

#[test]
fn the_caller_cannot_give_ram_a_memory_type() {
    let ram = P::USER.union(P::READ).union(P::WRITE);
    for ask in asked() {
        assert_eq!(reprotect_bits(ask, Some(ram), P::empty()).bits() & memory_type(), 0, "{ask:?}");
        assert_eq!(reprotect_bits(ask, None, P::empty()).bits() & memory_type(), 0, "{ask:?}");
    }
}

const PTE_TYPES: [u64; 3] = [PTE_CACHE_DISABLE, PTE_WRITE_THROUGH, PTE_DEVICE];

#[test]
fn a_leaf_with_no_record_keeps_its_pcd_and_pwt() {
    let leaf = P::memory_type_of_pte(PTE_CACHE_DISABLE | PTE_WRITE_THROUGH);
    for ask in asked() {
        let got = reprotect_bits(ask, None, leaf);
        assert_eq!(got.bits() & memory_type(), P::NO_CACHE.union(P::WRITE_THROUGH).bits());
        assert_eq!(got.bits() & !memory_type(), ask.bits() & !memory_type(), "{ask:?}");
    }
}

#[test]
fn the_leaf_and_the_record_together_give_the_type() {
    for (leaf, recorded) in (0u32..8).flat_map(|l| (0u32..8).map(move |r| (l, r))) {
        let record = P::READ.union(types(recorded));
        let got = reprotect_bits(P::READ, Some(record), types(leaf));
        assert_eq!(got.bits() & memory_type(), types(leaf | recorded).bits());
    }
}

#[test]
fn the_type_of_a_leaf_is_read_back_from_its_flags_alone() {
    for mask in 0u32..8 {
        let pte = (0..3).filter(|i| mask & (1 << i) != 0).fold(0, |a, i| a | PTE_TYPES[i]);
        assert_eq!(P::memory_type_of_pte(pte), types(mask), "{mask}");
        assert_eq!(
            P::memory_type_of_pte(pte | !(PTE_TYPES.iter().fold(0, |a, t| a | t))),
            types(mask)
        );
        assert_eq!(P::memory_type_of_pte(types(mask).to_pte_flags()), types(mask), "{mask}");
    }
}
