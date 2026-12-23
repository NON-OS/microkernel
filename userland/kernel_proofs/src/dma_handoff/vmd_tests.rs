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

//! A drive behind a VMD that will not stop, or that the record lists
//! UNSTOPPED, carries the VMD's requester id: the VMD is blocked with it,
//! and so its sibling, whose domain would otherwise carry that DMA.

use super::machines::{f, machine, record, Function};
use super::pass_tests::pass;

const VMD: (u16, u8, u8) = (0, 0, 0x70);

fn behind(bus: u8) -> Function {
    let mut d = f(0x1000, bus, 0, 0x01, 0);
    d.via = Some(VMD);
    d
}

fn vmd() -> Function {
    let mut v = f(0, 0, 0x70, 0x01, 0);
    v.ep.vmd = true;
    v
}

#[test]
fn a_drive_that_will_not_stop_blocks_its_vmd_and_sibling() {
    let mut stuck = behind(0xE1);
    stuck.stuck = true;
    let mut m = machine(vec![vmd(), stuck, behind(0xE2)], vec![], None, record(&[], (0, 0)));
    let p = pass(&mut m);
    let mut blocked = m.blocked.clone();
    blocked.sort();
    assert_eq!(blocked, vec![VMD, (0x1000, 0xE1, 0), (0x1000, 0xE2, 0)]);
    assert_eq!(p.blocked, 3);
}

#[test]
fn a_drive_listed_unstopped_blocks_its_vmd_too() {
    let rec = record(&[(0x1000, 0xE1, 0, 2)], (0, 0));
    let mut m = machine(vec![vmd(), behind(0xE1), behind(0xE2)], vec![], None, rec);
    pass(&mut m);
    assert!(m.blocked.contains(&VMD) && m.blocked.contains(&(0x1000, 0xE2, 0)));
}

#[test]
fn drives_that_stop_leave_the_vmd_alone() {
    let mut m = machine(vec![vmd(), behind(0xE1), behind(0xE2)], vec![], None, record(&[], (0, 0)));
    let p = pass(&mut m);
    assert!(m.blocked.is_empty());
    assert_eq!((p.left, p.stopped), (1, 2));
}

#[test]
fn the_drives_of_a_blocked_vmd_are_stopped_as_they_are_blocked() {
    let rec = record(&[(0, 0, 0x70, 2)], (0, 0));
    let mut port = behind(0xE0);
    port.ep.header = 1;
    let mut m = machine(vec![vmd(), port, behind(0xE1)], vec![], None, rec);
    pass(&mut m);
    let cleared: Vec<_> = m.cleared.iter().map(|e| e.key()).collect();
    assert!(cleared.contains(&(0x1000, 0xE1, 0)), "{cleared:?}");
    assert!(cleared.contains(&(0x1000, 0xE0, 0)), "a bridge behind it, left by the plan");
    assert!(m.blocked.contains(&(0x1000, 0xE0, 0)));
    assert!(cleared.contains(&VMD), "the VMD listed UNSTOPPED is asked to stop");
}
