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

//! The whole DMA pass over five recorded machines, each record checked by
//! the kernel's rule first, as at boot.

use super::dma_pass::{run, DmaPassed};
use super::dma_plan::Endpoint;
use super::dma_rule::{check, DmaVerdict};
use super::machines::{f, machine, pages, record, Machine};

pub(crate) fn pass(m: &mut Machine) -> DmaPassed {
    let DmaVerdict::Accepted(acc) = check(true, &m.rec, m.fb, false, |_| false) else {
        panic!("refused")
    };
    let blank = Endpoint {
        segment: 0,
        bus: 0,
        devfn: 0,
        class: 0,
        subclass: 0,
        header: 0,
        vmd: false,
        root: false,
    };
    let mut room = [blank; 64];
    let rec = m.rec;
    let fb = m.fb;
    run(m, &acc, &rec, fb, &mut room)
}

/// A laptop: host bridge, root port, the integrated display scanning out of
/// stolen memory under its RMRR, USB and an NVMe behind the port.
#[test]
fn a_laptop_with_integrated_graphics() {
    let fb = (0x7C00_0000, 0x7E_9000);
    let mut igpu = f(0, 0, 0x10, 0x03, 0);
    (igpu.bars, igpu.stolen, igpu.rmrrs) = (
        vec![(0x6000_0000, 0x100_0000)],
        Some((0x7B80_0000, 0x400_0000)),
        vec![(0x7B80_0000, 0x400_0000)],
    );
    let funcs = vec![
        f(0, 0, 0, 0x06, 0),
        igpu,
        f(0, 0, 0xA0, 0x0C, 0),
        f(0, 0, 0xE0, 0x06, 1),
        f(0, 1, 0, 0x01, 0),
    ];
    let mut m = machine(
        funcs,
        vec![(0x7B80_0000, 0x400_0000)],
        Some(fb),
        record(&[(0, 0, 0x10, 1)], pages(fb)),
    );
    let p = pass(&mut m);
    assert!(p.owner_found);
    assert_eq!(m.stopped(), vec![(0, 0, 0xA0), (0, 1, 0)], "USB and NVMe stopped, bridges left");
    assert!(m.blocked.is_empty());
    assert_eq!(
        m.mapped,
        vec![(m.funcs[1].ep, 0x7B80_0000, 0x400_0000)],
        "the RMRR, which holds the scanout"
    );
}

/// A desktop: the discrete card scans out of its own BAR, and a NIC the
/// loader could not stop.
#[test]
fn a_desktop_with_a_discrete_card() {
    let fb = (0xE000_0000, 0x7E_9000);
    let mut gpu = f(0, 1, 0, 0x03, 0x80);
    gpu.bars = vec![(0xE000_0000, 0x1000_0000), (0xF600_0000, 0x100_0000)];
    let funcs = vec![f(0, 0, 0, 0x06, 0), f(0, 0, 0x08, 0x06, 1), gpu, f(0, 3, 0, 0x02, 0)];
    let rec = record(&[(0, 1, 0, 1), (0, 3, 0, 2)], pages(fb));
    let mut m = machine(funcs, vec![(0, 0x8000_0000), (0xE000_0000, 0x1000_0000)], Some(fb), rec);
    let p = pass(&mut m);
    assert!(p.owner_found);
    assert_eq!(m.blocked, vec![(0, 3, 0)], "the NIC that would not stop");
    assert!(m.stopped().is_empty());
    assert!(m.mapped.is_empty(), "a card's own BAR is never mapped, even listed reserved");
}

/// A VMD machine: the NVMe sits behind the VMD, on segment 1, and reaches
/// memory through the VMD's requester id. The VMD is left mastering, since
/// nothing would turn it on again; the NVMe is stopped.
#[test]
fn a_vmd_machine() {
    let fb = (0x8000_0000, 0x3F_4800);
    let mut igpu = f(0, 0, 0x10, 0x03, 0);
    igpu.stolen = Some((0x8000_0000, 0x400_0000));
    let mut vmd = f(0, 0, 0x70, 0x01, 0);
    vmd.ep.vmd = true;
    let mut nvme = f(1, 0xE1, 0, 0x01, 0);
    nvme.via = Some((0, 0, 0x70));
    let funcs = vec![f(0, 0, 0, 0x06, 0), igpu, vmd, nvme];
    let rec = record(&[(0, 0, 0x10, 1)], pages(fb));
    let mut m = machine(funcs, vec![(0x8000_0000, 0x400_0000)], Some(fb), rec);
    let p = pass(&mut m);
    assert_eq!(m.stopped(), vec![(1, 0xE1, 0)], "the NVMe behind the VMD, not the VMD");
    assert_eq!(p.left, 3, "the host bridge, the display and the VMD");
    assert!(m.blocked.is_empty());
    assert_eq!(m.mapped, vec![(m.funcs[1].ep, 0x8000_0000, pages(fb).1)], "the scanout");
}

/// A boot disk is an endpoint like any other to the pass: named, and stopped.
#[test]
fn the_boot_disk_is_stopped_and_not_kept_out() {
    let funcs = vec![f(0, 0, 0, 0x06, 0), f(0, 1, 0, 0x01, 0), f(0, 2, 0, 0x01, 0)];
    let mut rec = record(&[(0, 1, 0, 3)], (0, 0));
    (rec.scanout_base, rec.scanout_len) = (0, 0);
    let mut m = machine(funcs, vec![], None, rec);
    let p = pass(&mut m);
    assert_eq!(m.stopped(), vec![(0, 1, 0), (0, 2, 0)]);
    assert!(m.blocked.is_empty() && p.blocked == 0);
}
