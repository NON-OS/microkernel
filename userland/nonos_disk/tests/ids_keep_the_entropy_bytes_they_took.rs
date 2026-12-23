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

//! The identifiers a disk is given keep the entropy bytes they took before
//! a disk could have a tools partition, and a disk without one carries no
//! tools GUID, so an update reads back exactly the identifiers written.

use nonos_disk::{Guid, Ids, Layout, Region, ENTROPY_BYTES, MIN_DISK_SECTORS, TOOLS_SECTORS};

fn entropy() -> [u8; ENTROPY_BYTES] {
    core::array::from_fn(|i| i as u8)
}

fn at(e: &[u8; ENTROPY_BYTES], from: usize) -> Guid {
    Guid::from_random(e[from..from + 16].try_into().expect("16 bytes"))
}

#[test]
fn each_identifier_takes_its_own_bytes() {
    let (e, ids) = (entropy(), Ids::from_entropy(&entropy()));
    assert_eq!(ids.disk, at(&e, 0));
    let old = [(Region::Store, 16), (Region::Plan, 32), (Region::Data, 48), (Region::Esp, 64)];
    for (region, from) in old {
        assert_eq!(ids.partitions[region.index()], at(&e, from), "{region:?}");
    }
    assert_eq!(ids.partitions[Region::Tools.index()], at(&e, 84));
    assert_eq!(ids.volume_id, u32::from_le_bytes([80, 81, 82, 83]));
}

#[test]
fn a_disk_without_tools_has_no_tools_guid() {
    let without = Layout::plan(MIN_DISK_SECTORS, 50_000, 0).expect("a layout");
    let with = Layout::plan(MIN_DISK_SECTORS + TOOLS_SECTORS, 50_000, TOOLS_SECTORS).expect("one");
    let ids = Ids::from_entropy(&entropy());
    let tools = Region::Tools.index();
    assert_eq!(ids.for_layout(&without).partitions[tools], Guid([0; 16]));
    assert_eq!(ids.for_layout(&with).partitions, ids.partitions);
    let rest = |i: Ids| (i.disk, i.volume_id, i.partitions[Region::Esp.index()]);
    assert_eq!(rest(ids.for_layout(&without)), rest(ids));
}
