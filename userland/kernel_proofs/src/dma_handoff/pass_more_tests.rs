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

//! The DMA pass on a server whose record overflowed, and on a machine with
//! no display.

use super::dma::*;
use super::machines::{f, machine, pages, record};
use super::pass_tests::pass;

/// A server whose loader overflowed the table: all but the BMC display that
/// owns the framebuffer are blocked.
#[test]
fn a_server_with_several_units_and_an_overflowed_record() {
    let fb = (0xD000_0000, 0x30_0000);
    let mut bmc = f(0, 3, 0, 0x03, 0);
    bmc.bars = vec![(0xD000_0000, 0x100_0000)];
    let mut funcs = vec![f(0, 0, 0, 0x06, 0), bmc];
    funcs.extend((0..20u8).map(|i| f(0, 0x10 + i, 0, 0x02, 0)));
    let list: Vec<_> = (0..16u8).map(|i| (0u16, 0x10 + i, 0u8, 2u8)).collect();
    let mut rec = record(&list, (0, 0));
    rec.flags = DMA_FLAG_OVERFLOW;
    let mut m = machine(funcs, vec![], Some(fb), rec);
    let p = pass(&mut m);
    assert!(p.owner_found && m.stopped().is_empty());
    assert_eq!(p.blocked, 20, "every NIC, listed or not");
    assert!(m.all_but && m.owner == Some((0, 3, 0)), "and every function found later");
    assert_eq!(p.left, 2, "the host bridge and the owner");
}

/// A machine with no display and nothing left mastering.
#[test]
fn a_machine_with_no_display() {
    let funcs = vec![f(0, 0, 0, 0x06, 0), f(0, 2, 0, 0x02, 0), f(0, 4, 0, 0x01, 0)];
    let mut m = machine(funcs, vec![], None, record(&[], (0, 0)));
    let p = pass(&mut m);
    assert!(!p.owner_found && m.mapped.is_empty() && m.blocked.is_empty());
    assert_eq!(m.stopped(), vec![(0, 2, 0), (0, 4, 0)]);
}

/// Two functions whose windows both hold the framebuffer: no owner, so no
/// scanout is mapped for either.
#[test]
fn two_holders_of_the_framebuffer_leave_no_owner() {
    let fb = (0x8000_0000, 0x3F_4800);
    let mut a = f(0, 0, 0x10, 0x03, 0);
    a.stolen = Some((0x8000_0000, 0x400_0000));
    let mut b = f(0, 1, 0, 0x03, 0);
    b.bars = vec![(0x8000_0000, 0x1000_0000)];
    let rec = record(&[(0, 0, 0x10, 1), (0, 1, 0, 1)], (0, 0));
    let mut m = machine(vec![a, b], vec![(0x8000_0000, 0x400_0000)], Some(fb), rec);
    let p = pass(&mut m);
    assert!(!p.owner_found && m.mapped.is_empty());
}

/// An owner found by its stolen memory, with a scanout outside RAM and
/// reserved memory: nothing is mapped.
#[test]
fn a_scanout_outside_ram_is_not_mapped() {
    let fb = (0x8000_0000, 0x3F_4800);
    let mut igpu = f(0, 0, 0x10, 0x03, 0);
    igpu.stolen = Some((0x8000_0000, 0x400_0000));
    let mut m = machine(vec![igpu], vec![], Some(fb), record(&[(0, 0, 0x10, 1)], pages(fb)));
    let p = pass(&mut m);
    assert!(p.owner_found && m.mapped.is_empty());
    assert!(p.scanout_elsewhere, "and the log says so");
}
