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

//! The mapping records of the paging manager (NKA-2026-002, NKA-2026-078): one
//! map for the whole machine keyed by virtual address, so two processes at
//! one address shared a record, MkMunmap in one deleted those of the other, and an
//! address space that went left its records behind. Each use of the map is
//! held to the key of the tables it is made in, and a taken address space
//! takes its records with it. The model below is the audit two-capsule
//! run over the same map with each key.

use std::collections::BTreeMap;

const MANAGER: &str = "../../src/memory/paging/manager";
const USES: [&str; 5] =
    ["mapping/map.rs", "query.rs", "faults/cow.rs", "protection/update.rs", "mapping/unmap.rs"];

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{MANAGER}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn every_use_of_the_records_goes_through_the_key() {
    for path in USES {
        let text = read(path);
        assert!(text.contains("record_key(page_addr)"), "{path} does not key by the tables");
        for bare in [".mappings.get(&page_addr)", ".mappings.insert(page_addr", ".mappings.remove(&page_addr)", ".mappings.get_mut(&page_addr)"] {
            assert!(!text.contains(bare), "{path} keys by the address alone");
        }
    }
    assert!(read("core/types.rs").contains("pub(crate) mappings: BTreeMap<(u64, u64), PageMapping>,"));
}

#[test]
fn an_address_space_taken_down_takes_its_records() {
    let cleanup = read("address_space/cleanup.rs");
    let take = &cleanup[cleanup.find("fn take_address_space(").expect("take")..];
    assert!(take.contains("self.mappings.retain(|&(owner, _), _| owner != root);"));
}

#[test]
fn unmap_clears_the_leaf_before_it_drops_the_record() {
    let unmap = read("mapping/unmap.rs");
    let leaf = unmap.find("self.remove_mapping(virtual_addr)?").expect("the leaf");
    let record = unmap.find("self.mappings.remove(").expect("the record");
    assert!(leaf < record);
}

/// Two capsules map one address; the first unmaps it. With the address
/// alone as the key the record of the second is gone; with the tables in the key
/// it stays, and a teardown of the first leaves the second alone.
#[test]
fn the_audits_two_capsules_at_one_address() {
    const VA: u64 = 0x8000_0000;
    let (a, b) = (0x10_0000u64, 0x20_0000u64);
    let mut by_va: BTreeMap<u64, u64> = BTreeMap::new();
    by_va.insert(VA, a);
    by_va.insert(VA, b);
    by_va.remove(&VA);
    assert!(by_va.get(&VA).is_none(), "the second capsule's record went with the first's unmap");
    let mut keyed: BTreeMap<(u64, u64), u64> = BTreeMap::new();
    keyed.insert((a, VA), 1);
    keyed.insert((b, VA), 2);
    keyed.remove(&(a, VA));
    assert_eq!(keyed.get(&(b, VA)), Some(&2));
    keyed.insert((a, VA + 0x1000), 3);
    keyed.retain(|&(owner, _), _| owner != a);
    assert_eq!(keyed.len(), 1, "the first's teardown left only the second's record");
}
