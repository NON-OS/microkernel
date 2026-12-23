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
//! What the kernel does with each PCI endpoint once a DMA hand-off record is
//! accepted (dma_rule.rs). Pure, and proven on the host
//! (kernel_proofs::dma_handoff).

use super::dma::{DmaHandoff, DMA_REASON_SCANOUT, DMA_REASON_UNSTOPPED};
use super::dma_verdict::DmaAccepted;

/// PCI base class 06h: host, ISA and other bridges. A host or ISA bridge is
/// header type 0, often with Bus Master fixed on, and is never touched.
pub const CLASS_BRIDGE: u8 = 0x06;

/// One function as the kernel's walk found it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub segment: u16,
    pub bus: u8,
    pub devfn: u8,
    pub class: u8,
    /// The header type byte, multi-function bit included.
    pub header: u8,
}

impl Endpoint {
    fn key(&self) -> (u16, u8, u8) {
        (self.segment, self.bus, self.devfn)
    }
}

/// What the kernel does with a function before the first domain is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaAction {
    /// Left as it is: a bridge, or the display that scans out.
    Leave,
    /// Bus Master cleared: an endpoint the loader did not leave mastering.
    Stop,
    /// Kept out of every domain and named on the log: it would not stop,
    /// or the record could not be trusted and it does not own the scanout.
    Block,
}

/// The action for `ep`. `owner`: the function whose BAR or stolen memory
/// holds the framebuffer, when the kernel could tell.
pub fn action(
    acc: &DmaAccepted,
    rec: &DmaHandoff,
    ep: &Endpoint,
    owner: Option<(u16, u8, u8)>,
) -> DmaAction {
    if ep.header & 0x7F != 0 || ep.class == CLASS_BRIDGE {
        return DmaAction::Leave;
    }
    let owns = owner == Some(ep.key());
    if !acc.entries_trusted {
        return if owns { DmaAction::Leave } else { DmaAction::Block };
    }
    let used = &rec.masters[..usize::from(rec.count).min(rec.masters.len())];
    match used.iter().find(|m| (m.segment, m.bus, m.devfn) == ep.key()).map(|m| m.reason) {
        Some(DMA_REASON_UNSTOPPED) => DmaAction::Block,
        Some(DMA_REASON_SCANOUT) => DmaAction::Leave,
        _ => DmaAction::Stop,
    }
}
