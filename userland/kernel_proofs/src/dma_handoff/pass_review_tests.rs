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

//! The pass on the machines the review named: a function that will not
//! stop, a chipset bridge and other bridges the record lists, a display
//! the record does not list, a SCANOUT entry for something else, an
//! UNSTOPPED entry the walk never meets, a blocked VMD and its children,
//! and an owner with more RMRRs than are kept.

use super::machines::{f, machine, pages, record};
use super::pass_tests::pass;

#[test]
fn a_function_that_will_not_read_back_stopped_is_blocked() {
    let mut nic = f(0, 3, 0, 0x02, 0);
    nic.stuck = true;
    let mut m = machine(vec![f(0, 2, 0, 0x01, 0), nic], vec![], None, record(&[], (0, 0)));
    let p = pass(&mut m);
    assert_eq!((p.stopped, p.blocked), (1, 1));
    assert_eq!(m.blocked, vec![(0, 3, 0)]);
    assert_eq!(m.stopped(), vec![(0, 2, 0)]);
}

#[test]
fn a_chipset_bridge_is_left_even_when_the_record_lists_it() {
    let mut isa = f(0, 0, 0xF8, 0x06, 0);
    isa.ep.subclass = 1;
    let mut other = f(0, 0, 0x08, 0x06, 0);
    other.ep.subclass = 0x80;
    let far = f(0, 5, 0, 0x06, 0);
    let seg = f(2, 0, 0, 0x06, 0);
    let host = f(0, 0, 0, 0x06, 0);
    let rec = record(&[(0, 0, 0, 2), (0, 0, 0xF8, 2), (0, 5, 0, 2)], (0, 0));
    let mut m = machine(vec![host, isa, other, far, seg], vec![], None, rec);
    let p = pass(&mut m);
    assert_eq!(m.blocked, vec![(0, 5, 0)], "a host bridge off bus 0 the record lists UNSTOPPED");
    let stopped = vec![(0, 0, 0x08), (2, 0, 0)];
    assert_eq!(m.stopped(), stopped, "an other bridge, and a host bridge off segment 0");
    assert_eq!(p.left, 2, "the host and ISA bridges on bus 0, listed UNSTOPPED");
}

#[test]
fn the_display_found_is_left_and_a_scanout_entry_must_name_one() {
    let fb = (0xE000_0000, 0x7E_9000);
    let mut gpu = f(0, 1, 0, 0x03, 0);
    gpu.bars = vec![(0xE000_0000, 0x1000_0000)];
    let rec = record(&[(0, 3, 0, 1)], (0, 0));
    let mut m = machine(vec![gpu, f(0, 3, 0, 0x02, 0)], vec![], Some(fb), rec);
    let p = pass(&mut m);
    assert_eq!(p.left, 1, "the owner, though the record does not list it");
    assert_eq!(m.stopped(), vec![(0, 3, 0)], "a NIC listed SCANOUT");
    assert_eq!(p.scanout_mismatch, 1);
    assert_eq!(m.owner, Some((0, 1, 0)), "an owner with no RMRR is still recorded");
    assert!(!p.scanout_elsewhere, "no scanout range, so none placed elsewhere");
}

#[test]
fn an_unstopped_entry_the_walk_never_meets_is_kept_out() {
    let rec = record(&[(0, 9, 0x08, 2)], (0, 0));
    let mut m = machine(vec![f(0, 2, 0, 0x01, 0)], vec![], None, rec);
    pass(&mut m);
    assert_eq!(m.blocked, vec![(0, 9, 0x08)]);
}

#[test]
fn the_children_of_a_blocked_vmd_are_blocked() {
    let mut vmd = f(0, 0, 0x70, 0x01, 0);
    vmd.ep.vmd = true;
    let mut a = f(1, 0xE1, 0, 0x01, 0);
    a.via = Some((0, 0, 0x70));
    let mut b = f(1, 0xE2, 0, 0x01, 0);
    b.via = Some((0, 0, 0x70));
    let rec = record(&[(0, 0, 0x70, 2)], (0, 0));
    let mut m = machine(vec![a, vmd, b], vec![], None, rec);
    let p = pass(&mut m);
    assert_eq!(m.blocked, vec![(0, 0, 0x70), (1, 0xE1, 0), (1, 0xE2, 0)]);
    assert_eq!(p.blocked, 3);
    assert!(m.stopped().is_empty());
}

#[test]
fn an_owner_with_more_rmrrs_than_kept_says_so() {
    let fb = (0x7C00_0000, 0x7E_9000);
    let mut igpu = f(0, 0, 0x10, 0x03, 0);
    igpu.stolen = Some((0x7B80_0000, 0x400_0000));
    igpu.rmrrs = (0..20u64).map(|i| (0x1000_0000 + (i << 20), 0x1000)).collect();
    let mut m = machine(vec![igpu], vec![], Some(fb), record(&[(0, 0, 0x10, 1)], pages(fb)));
    let p = pass(&mut m);
    assert!(p.rmrrs_cut);
    assert_eq!(p.mapped, 16, "sixteen RMRRs; the scanout lies in no reserved memory");
}
