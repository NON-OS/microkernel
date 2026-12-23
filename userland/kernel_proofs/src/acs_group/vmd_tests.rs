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

//! A drive behind a VMD: its walk starts at the VMD on segment 0, whose
//! requester id its DMA carries, so it has the VMD's group and aliases and
//! is confined as the VMD is. The VMD and the drive itself are no members.

use super::acs_path::path;
use super::acs_place::{other, start};
use super::acs_reach::group_by_hop;
use super::acs_tree::{Bdf, Func};
use super::machine::{machine, ROOT_PORT, SATA};

const VMD: Bdf = (0, 0x0e, 0);

fn with_vmd() -> Vec<Func> {
    let mut all = machine();
    all.push(Func { at: VMD, buses: None, conventional: false, alias: None });
    all
}

#[test]
fn a_drive_behind_a_vmd_starts_at_the_vmd() {
    assert_eq!(start((0, 0, 0x0e, 0)), Some(VMD), "the VMD a child's DMA names");
    assert_eq!(start((0x1000, 0, 0, 0)), None, "a requester no VMD carries");
    assert_eq!(start((0, 2, 0, 0)), Some((2, 0, 0)), "a function on segment 0");
}

#[test]
fn the_vmd_on_bus_0_has_a_path_and_its_group_is_read() {
    let all = with_vmd();
    let hops = path(VMD, &all).expect("an RCiEP on bus 0 reaches the root");
    let none = |_: Bdf, _: u16| None;
    let reached: Vec<(Bdf, Bdf)> = group_by_hop(hops, none);
    assert!(reached.iter().all(|(m, _)| *m != VMD));
    assert!(reached.iter().all(|(m, _)| *m != ROOT_PORT && *m != SATA), "{reached:?}");
}

#[test]
fn neither_the_drive_nor_its_vmd_is_a_member() {
    let (drive, vmd_id, sata_id) = (7u64, 8u64, 9u64);
    assert!(!other(drive, (0x80, 0, 0), drive, VMD), "the drive claimed");
    assert!(!other(vmd_id, VMD, drive, VMD), "the VMD it starts at");
    assert!(other(sata_id, SATA, drive, VMD), "another function");
}

#[test]
fn the_kernels_walk_starts_where_the_requester_id_is() {
    let text: String = include_str!("../../../../src/hardware/broker/confine/acs.rs")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert!(text.contains(
        "letme=pci_index::lookup(device_id)?;\
         letr=crate::drivers::pci::vmd::dma_requester(me.address);\
         letat=start((r.segment,r.bus,r.device,r.function))?;"
    ));
    assert!(text.contains("lethops=path(at,&all)?;"));
    assert!(text.contains("Some(Reach{group,aliases:aliases(at,&all)})"));
    assert!(text.contains("other(h.device_id,bdf(h),device_id,at)"));
}
