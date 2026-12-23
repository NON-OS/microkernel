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

//! The boot DMA pass, run once just before the remapping units are probed.
//! The record is judged again by the same rule the hand-off was accepted
//! under (types/dma_rule.rs); a loader that sent none leaves nothing to run.

extern crate alloc;

use super::hw::KernelHw;
use crate::boot::handoff::flags;
use crate::boot::handoff::types::dma_pass::{run, DmaPassed};
use crate::boot::handoff::types::dma_plan::Endpoint;
use crate::boot::handoff::types::dma_rule::{check, DmaVerdict};
use crate::sys::serial::Line;
use alloc::vec;

pub fn run_boot_pass() {
    let Some(h) = crate::boot::handoff::get_handoff() else { return };
    let fb = h.framebuffer().map(|f| (f.ptr, f.size));
    let present = h.has_flag(flags::DMA_HANDOFF);
    let hardened = h.has_flag(flags::PROFILE_HARDENED);
    let acc = match check(present, &h.dma, fb, hardened, crate::boot::handoff::chipset_bridge) {
        DmaVerdict::Accepted(acc) => acc,
        DmaVerdict::Absent => {
            crate::sys::serial::println(b"[DMA] no DMA record from the loader; pass not run");
            return;
        }
        DmaVerdict::Refused(why) => {
            let mut line = Line::new();
            line.str(b"[DMA] DMA record refused, ").str(why.as_str().as_bytes());
            line.str(b"; pass not run").end();
            return;
        }
    };
    // SAFETY: the loader left this map and the hand-off's pointers were
    // checked when it was accepted (api/init.rs); entries() reads it only
    // where the direct map holds it whole.
    let map = unsafe { h.mmap.entries() };
    let devices = crate::drivers::pci::scan_and_collect();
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
    let mut room = vec![blank; devices.len()];
    let mut hw = KernelHw { devices, map };
    if !acc.entries_trusted {
        crate::sys::serial::println(
            b"[DMA] record overflowed: all but the owner kept out, no disk",
        );
    }
    say(run(&mut hw, &acc, &h.dma, fb, &mut room));
}

fn say(done: DmaPassed) {
    let mut line = Line::new();
    line.str(b"[DMA] boot pass left=").hex(u64::from(done.left));
    line.str(b" stopped=").hex(u64::from(done.stopped));
    line.str(b" kept_out=").hex(u64::from(done.blocked));
    line.str(b" owner_ranges=").hex(u64::from(done.mapped));
    line.str(if done.owner_found { b" owner found" } else { b" no owner" }).end();
    if done.scanout_mismatch != 0 {
        let mut line = Line::new();
        line.str(b"[DMA] SCANOUT entries for neither a display nor the owner, stopped=");
        line.hex(u64::from(done.scanout_mismatch)).end();
    }
    if done.scanout_elsewhere {
        crate::sys::serial::println(b"[DMA] scanout outside the owner's BARs and reserved memory");
    }
    if done.rmrrs_cut {
        crate::sys::serial::println(b"[DMA] the owner has more RMRRs than are kept");
    }
}

pub(super) fn say_blocked((segment, bus, devfn): (u16, u8, u8)) {
    let mut line = Line::new();
    line.str(b"[DMA] kept out of every domain ")
        .hex(u64::from(segment))
        .str(b":")
        .hex(u64::from(bus));
    line.str(b":").hex(u64::from(devfn >> 3)).str(b".").hex(u64::from(devfn & 7)).end();
}

pub(super) fn say_full((segment, bus, devfn): (u16, u8, u8)) {
    let mut line = Line::new();
    line.str(b"[DMA] no room to name ").hex(u64::from(segment)).str(b":").hex(u64::from(bus));
    line.str(b":").hex(u64::from(devfn >> 3)).str(b".").hex(u64::from(devfn & 7));
    line.str(b"; every function but the owner is now kept out").end();
}
