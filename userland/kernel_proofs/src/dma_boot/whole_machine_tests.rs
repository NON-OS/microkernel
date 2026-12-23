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

//! Each machine ends with its disk's claim admitted wherever the record
//! lets the kernel know the disk is safe to confine: with no record, a
//! trusted one or a broken one (the pass does not run), and under an
//! overflowed one only the framebuffer owner's device is admitted.

use super::super::dma_handoff::dma_pass::DmaHw;
use super::super::dma_handoff::machines::{f, Function, Key};
use super::whole_machines::{admitted, boot, Rec, ALL};

fn class(mut fu: Function, sub: u8) -> Function {
    fu.ep.subclass = sub;
    fu
}

fn owner(seg: u16, bus: u8, devfn: u8, at: u64) -> Function {
    let mut d = f(seg, bus, devfn, 0x03, 0);
    d.bars = vec![(at, 0x1000_0000)];
    d
}

const FB_AT: u64 = 0xC000_0000;
const FB: Option<(u64, u64)> = Some((FB_AT, 0x7E_9000));

fn safe(rec: Rec) -> bool {
    !matches!(rec, Rec::Overflowed)
}

#[test]
fn a_laptop_nvme_behind_a_vmd() {
    let vmd: Key = (0, 0, 0x70);
    for rec in ALL {
        let mut v = f(0, 0, 0x70, 0x01, 0);
        v.ep.vmd = true;
        let mut nvme = f(0x1000, 0xE1, 0, 0x01, 0);
        nvme.via = Some(vmd);
        let funcs = vec![owner(0, 0, 0x10, FB_AT), v, nvme];
        let m = boot(funcs, FB, rec, &[]);
        assert_eq!(admitted(&m, ((0x1000, 0xE1, 0), vmd), &[], &[]), safe(rec), "{rec:?}");
    }
}

#[test]
fn intel_sata_beside_an_lpc_bridge_the_record_lists() {
    let lpc: Key = (0, 0, 0xF8);
    let sata: Key = (0, 0, 0xFA);
    let group = [(0, 0x1F, 0), (0, 0x1F, 4)];
    for rec in ALL {
        let funcs = vec![
            owner(0, 0, 0x10, FB_AT),
            class(f(0, 0, 0xF8, 0x06, 0), 1),
            f(0, 0, 0xFA, 0x01, 0),
            f(0, 0, 0xFC, 0x0C, 0),
        ];
        let m = boot(funcs, FB, rec, &[lpc]);
        assert_eq!(admitted(&m, (sata, sata), &group, &[]), safe(rec), "{rec:?}");
        assert_eq!(m.blocked(lpc), !safe(rec), "{rec:?}: the LPC bridge is left");
    }
}

#[test]
fn a_desktop_with_a_discrete_gpu_and_its_audio() {
    let gpu: Key = (0, 1, 0);
    let nvme: Key = (0, 2, 0);
    for rec in ALL {
        let mut audio = f(0, 1, 1, 0x04, 0);
        audio.ep.header = 0x80;
        let funcs = vec![owner(0, 1, 0, FB_AT), audio, f(0, 2, 0, 0x01, 0)];
        let m = boot(funcs, FB, rec, &[]);
        assert!(admitted(&m, (gpu, gpu), &[(1, 0, 1)], &[]), "{rec:?}: the GPU");
        assert_eq!(admitted(&m, (nvme, nvme), &[], &[]), safe(rec), "{rec:?}: the disk");
    }
}

#[test]
fn an_amd_machine_with_its_fch_lpc_listed() {
    let (lpc, sata): (Key, Key) = ((0, 0, 0xA3), (0, 0, 0x88));
    for rec in ALL {
        let funcs = vec![
            owner(0, 1, 0, FB_AT),
            class(f(0, 0, 0xA3, 0x06, 0), 1),
            f(0, 0, 0xA0, 0x0C, 0),
            f(0, 0, 0x88, 0x01, 0),
        ];
        let m = boot(funcs, FB, rec, &[lpc]);
        assert_eq!(admitted(&m, (sata, sata), &[], &[(0, 0x14, 3)]), safe(rec), "{rec:?}");
    }
}

#[test]
fn qemu_q35_with_ahci_on_its_ich9() {
    let sata: Key = (0, 0, 0xFA);
    let group = [(0, 0x1F, 0), (0, 0x1F, 3)];
    for rec in ALL {
        let funcs = vec![
            class(f(0, 0, 0, 0x06, 0), 0),
            owner(0, 0, 0x08, FB_AT),
            class(f(0, 0, 0xF8, 0x06, 0), 1),
            f(0, 0, 0xFA, 0x01, 0),
            f(0, 0, 0xFB, 0x0C, 0),
        ];
        let m = boot(funcs, FB, rec, &[]);
        assert_eq!(admitted(&m, (sata, sata), &group, &[]), safe(rec), "{rec:?}");
    }
}
