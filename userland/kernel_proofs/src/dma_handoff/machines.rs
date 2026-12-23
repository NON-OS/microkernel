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

//! Recorded machines for the DMA pass: each function with its BARs, stolen
//! memory and RMRRs, the RAM and reserved spans, and a hand-off record as
//! the loader writes it there. `Machine` is the pass's `DmaHw`, and keeps
//! every stop, block and map the pass asks for.

use super::dma::*;
use super::dma_pass::DmaHw;
use super::dma_plan::Endpoint;

pub(super) struct Function {
    pub ep: Endpoint,
    pub bars: Vec<(u64, u64)>,
    pub stolen: Option<(u64, u64)>,
    pub rmrrs: Vec<(u64, u64)>,
}

pub(super) struct Machine {
    pub funcs: Vec<Function>,
    pub ram: Vec<(u64, u64)>,
    pub fb: Option<(u64, u64)>,
    pub rec: DmaHandoff,
    pub stopped: Vec<Endpoint>,
    pub blocked: Vec<Endpoint>,
    pub mapped: Vec<(Endpoint, u64, u64)>,
}

fn find<'a>(m: &'a Machine, ep: &Endpoint) -> &'a Function {
    m.funcs.iter().find(|f| f.ep == *ep).expect("a function the walk listed")
}

fn put(src: &[(u64, u64)], out: &mut [(u64, u64)]) -> usize {
    let n = src.len().min(out.len());
    out[..n].copy_from_slice(&src[..n]);
    n
}

impl DmaHw for Machine {
    fn endpoints(&self, out: &mut [Endpoint]) -> usize {
        let n = self.funcs.len().min(out.len());
        self.funcs.iter().zip(out.iter_mut()).for_each(|(f, o)| *o = f.ep);
        n
    }
    fn bars(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize {
        put(&find(self, ep).bars, out)
    }
    fn stolen(&self, ep: &Endpoint) -> Option<(u64, u64)> {
        find(self, ep).stolen
    }
    fn rmrrs(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize {
        put(&find(self, ep).rmrrs, out)
    }
    fn ram_or_reserved(&self, base: u64, len: u64) -> bool {
        self.ram.iter().any(|&(b, l)| b <= base && base + len <= b + l)
    }
    fn stop(&mut self, ep: &Endpoint) {
        self.stopped.push(*ep);
    }
    fn block(&mut self, ep: &Endpoint) {
        self.blocked.push(*ep);
    }
    fn map(&mut self, ep: &Endpoint, base: u64, len: u64) {
        self.mapped.push((*ep, base, len));
    }
}

pub(super) fn f(seg: u16, bus: u8, devfn: u8, class: u8, header: u8) -> Function {
    let ep = Endpoint { segment: seg, bus, devfn, class, header };
    Function { ep, bars: vec![], stolen: None, rmrrs: vec![] }
}

pub(super) fn record(masters: &[(u16, u8, u8, u8)], scanout: (u64, u64)) -> DmaHandoff {
    let mut r = DmaHandoff { magic: DMA_HANDOFF_MAGIC, ..Default::default() };
    for (i, &(segment, bus, devfn, reason)) in masters.iter().enumerate() {
        r.masters[i] = DmaMaster { segment, bus, devfn, reason, reserved: [0; 3] };
    }
    r.count = masters.len() as u8;
    (r.scanout_base, r.scanout_len) = scanout;
    r
}

pub(super) fn machine(
    funcs: Vec<Function>,
    ram: Vec<(u64, u64)>,
    fb: Option<(u64, u64)>,
    rec: DmaHandoff,
) -> Machine {
    Machine { funcs, ram, fb, rec, stopped: vec![], blocked: vec![], mapped: vec![] }
}

/// Round `fb` out to whole pages, as the loader writes the scanout.
pub(super) fn pages(fb: (u64, u64)) -> (u64, u64) {
    let base = fb.0 & !0xFFF;
    (base, ((fb.0 + fb.1 + 0xFFF) & !0xFFF) - base)
}
