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

//! Where the tools partition lies on a believed table: the one partition of
//! its type, and none when the table names none or two.

use super::build::{disk, Part};
use crate::check;
use crate::hardware::block_device::gpt::places::{NONOS_PLAN, NONOS_STORE};
use crate::hardware::block_device::gpt::tools::{tools, NONOS_TOOLS};
use crate::hardware::block_device::gpt::{layout, Extent, Layout};

fn tools_of(parts: &[Part]) -> Option<Extent> {
    let laid = layout(check::table(&disk(parts, false)).expect("a disk"));
    let Layout::At { entries, .. } = laid else { panic!("crossed") };
    tools(&entries)
}

#[test]
fn the_one_tools_partition_gives_its_extent() {
    let parts = [(NONOS_STORE, 100, 199), (NONOS_PLAN, 200, 209), (NONOS_TOOLS, 300, 1323)];
    assert_eq!(tools_of(&parts), Some(Extent { first: 300, sectors: 1024 }));
}

#[test]
fn a_table_without_a_tools_partition_gives_none() {
    assert_eq!(tools_of(&[(NONOS_STORE, 100, 199), (NONOS_PLAN, 200, 209)]), None);
}

#[test]
fn two_tools_partitions_give_none() {
    let parts = [
        (NONOS_STORE, 100, 199),
        (NONOS_PLAN, 200, 209),
        (NONOS_TOOLS, 300, 399),
        (NONOS_TOOLS, 400, 499),
    ];
    assert_eq!(tools_of(&parts), None);
}

#[test]
fn the_tools_type_is_its_own() {
    assert_ne!(NONOS_TOOLS, NONOS_STORE);
    assert_ne!(NONOS_TOOLS, NONOS_PLAN);
    assert_eq!(NONOS_TOOLS[7] >> 4, 4, "a version 4 GUID");
    assert_eq!(NONOS_TOOLS[8] >> 6, 2, "the RFC 4122 variant");
}

#[test]
fn a_tools_partition_over_the_fixed_sectors_crosses_them() {
    // Without a store and a plan of its own the table falls to the fixed
    // sectors, and a tools partition over them is another system there:
    // the disk is Absent to the kernel (identify.rs), never kept.
    let laid = layout(check::table(&disk(&[(NONOS_TOOLS, 300, 400)], false)).expect("a disk"));
    assert!(matches!(laid, Layout::Crossed));
}
