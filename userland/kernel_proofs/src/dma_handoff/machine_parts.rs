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

//! Building the recorded machines and records the pass tests run on.

use super::dma::*;
use super::dma_plan::Endpoint;
use super::machines::{Function, Machine};

/// A function of class `class` and header type `header`; subclass 0.
pub(crate) fn f(seg: u16, bus: u8, devfn: u8, class: u8, header: u8) -> Function {
    let ep =
        Endpoint { segment: seg, bus, devfn, class, subclass: 0, header, vmd: false, root: false };
    Function { ep, bars: vec![], stolen: None, rmrrs: vec![], stuck: false, via: None }
}

pub(crate) fn record(masters: &[(u16, u8, u8, u8)], scanout: (u64, u64)) -> DmaHandoff {
    let mut r = DmaHandoff { magic: DMA_HANDOFF_MAGIC, ..Default::default() };
    for (i, &(segment, bus, devfn, reason)) in masters.iter().enumerate() {
        r.masters[i] = DmaMaster { segment, bus, devfn, reason, reserved: [0; 3] };
    }
    r.count = masters.len() as u8;
    (r.scanout_base, r.scanout_len) = scanout;
    r
}

pub(crate) fn machine(
    funcs: Vec<Function>,
    ram: Vec<(u64, u64)>,
    fb: Option<(u64, u64)>,
    rec: DmaHandoff,
) -> Machine {
    let (cleared, blocked, mapped) = (vec![], vec![], vec![]);
    Machine { funcs, ram, fb, rec, cleared, blocked, all_but: false, owner: None, mapped }
}

pub(crate) fn pages(fb: (u64, u64)) -> (u64, u64) {
    let base = fb.0 & !0xFFF;
    (base, ((fb.0 + fb.1 + 0xFFF) & !0xFFF) - base)
}
