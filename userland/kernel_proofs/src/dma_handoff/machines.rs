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

use super::dma::DmaHandoff;
use super::dma_pass::DmaHw;
use super::dma_plan::{same_device, Endpoint};
pub(crate) use super::machine_parts::{f, machine, pages, record};

pub(crate) type Key = (u16, u8, u8);

pub(crate) struct Function {
    pub ep: Endpoint,
    pub bars: Vec<(u64, u64)>,
    pub stolen: Option<(u64, u64)>,
    pub rmrrs: Vec<(u64, u64)>,
    /// Bus Master will not read back clear.
    pub stuck: bool,
    /// The function whose requester id its DMA carries.
    pub via: Option<Key>,
}

pub(crate) struct Machine {
    pub funcs: Vec<Function>,
    /// Reserved memory, base and length.
    pub ram: Vec<(u64, u64)>,
    pub fb: Option<(u64, u64)>,
    pub rec: DmaHandoff,
    pub cleared: Vec<Endpoint>,
    pub blocked: Vec<Key>,
    pub all_but: bool,
    pub owner: Option<Key>,
    pub mapped: Vec<(Endpoint, u64, u64)>,
}

impl Machine {
    /// The functions stopped and not blocked.
    pub fn stopped(&self) -> Vec<Key> {
        let keys = self.cleared.iter().map(|e| e.key());
        keys.filter(|k| !self.blocked.contains(k)).collect()
    }
}

fn find<'a>(m: &'a Machine, ep: &Endpoint) -> &'a Function {
    m.funcs.iter().find(|f| f.ep == *ep).expect("a function the walk listed")
}

fn put(src: &[(u64, u64)], out: &mut [(u64, u64)]) -> usize {
    let n = src.len().min(out.len());
    out[..n].copy_from_slice(&src[..n]);
    src.len()
}

impl DmaHw for Machine {
    fn endpoints(&self, out: &mut [Endpoint]) -> usize {
        let n = self.funcs.len().min(out.len());
        self.funcs.iter().zip(out.iter_mut()).for_each(|(f, o)| *o = f.ep);
        n
    }
    fn bars(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize {
        put(&find(self, ep).bars, out).min(out.len())
    }
    fn stolen(&self, ep: &Endpoint) -> Option<(u64, u64)> {
        find(self, ep).stolen
    }
    fn rmrrs(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize {
        put(&find(self, ep).rmrrs, out)
    }
    fn reserved(&self, base: u64, len: u64) -> bool {
        self.ram.iter().any(|&(b, l)| b <= base && base + len <= b + l)
    }
    fn requester(&self, ep: &Endpoint) -> Option<Key> {
        find(self, ep).via
    }
    fn stop(&mut self, ep: &Endpoint) -> bool {
        if find(self, ep).stuck {
            return false;
        }
        self.cleared.push(*ep);
        true
    }
    fn block(&mut self, key: Key) {
        if !self.blocked.contains(&key) {
            self.blocked.push(key);
        }
    }
    fn blocked(&self, key: Key) -> bool {
        self.blocked.contains(&key) || (self.all_but && !same_device(self.owner, key))
    }
    fn block_all_but(&mut self, owner: Option<Key>) {
        self.all_but = true;
        self.owner = self.owner.or(owner);
    }
    fn own(&mut self, ep: &Endpoint) {
        self.owner = self.owner.or(Some(ep.key()));
    }
    // As the kernel's record: the owner's alone, as many as it holds.
    fn map(&mut self, ep: &Endpoint, base: u64, len: u64) -> bool {
        let kept = self.owner == Some(ep.key()) && self.mapped.len() < 17;
        if kept {
            self.mapped.push((*ep, base, len));
        }
        kept
    }
}
