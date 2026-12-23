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

/// PCI base class 06h, bridges. A host bridge (subclass 00h) or an ISA
/// bridge (01h) on bus 0 of segment 0 is part of the chipset, often with Bus
/// Master fixed on: it is always left, whatever the record says of it.
pub const CLASS_BRIDGE: u8 = 0x06;
/// PCI base class 03h, displays: the only class a SCANOUT entry may name
/// besides the framebuffer owner the kernel found.
pub const CLASS_DISPLAY: u8 = 0x03;

/// One function as the kernel's walk found it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub segment: u16,
    pub bus: u8,
    pub devfn: u8,
    pub class: u8,
    pub subclass: u8,
    /// The header type byte, multi-function bit included.
    pub header: u8,
    /// An Intel VMD: the bridge its children reach memory through, whose
    /// Bus Master the kernel turned on to use them.
    pub vmd: bool,
}

impl Endpoint {
    pub fn key(&self) -> (u16, u8, u8) {
        (self.segment, self.bus, self.devfn)
    }

    /// A host or ISA bridge of the chipset.
    pub fn chipset_bridge(&self) -> bool {
        bridge_of_chipset(self.segment, self.bus, self.class, self.subclass)
    }
}

/// Whether a function of `class` and `subclass` at `segment` and `bus` is a
/// host or ISA bridge of the chipset.
pub const fn bridge_of_chipset(segment: u16, bus: u8, class: u8, subclass: u8) -> bool {
    class == CLASS_BRIDGE && subclass <= 1 && segment == 0 && bus == 0
}

/// Whether `key` is a function of the same device as `owner`: the other
/// functions of a discrete GPU, such as its HDMI audio.
pub fn same_device(owner: Option<(u16, u8, u8)>, key: (u16, u8, u8)) -> bool {
    owner.is_some_and(|o| (o.0, o.1, o.2 >> 3) == (key.0, key.1, key.2 >> 3))
}

/// What the kernel does with a function before the first domain is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaAction {
    /// Left as it is: a bridge, a VMD, or the display that scans out; a
    /// chipset bridge even when the record lists it.
    Leave,
    /// Bus Master cleared: an endpoint the loader did not leave mastering.
    Stop,
    /// Kept out of every domain and named on the log: it would not stop,
    /// or the record could not be trusted and it does not own the scanout.
    Block,
}

/// The action for `ep`, the record looked up first. `owner`: the function
/// whose BAR or stolen memory holds the framebuffer, when the kernel could
/// tell. A SCANOUT entry for neither a display nor that owner is stopped
/// (`scanout_mismatch` says so).
pub fn action(
    acc: &DmaAccepted,
    rec: &DmaHandoff,
    ep: &Endpoint,
    owner: Option<(u16, u8, u8)>,
) -> DmaAction {
    if ep.header & 0x7F != 0 || ep.chipset_bridge() {
        return DmaAction::Leave;
    }
    let owns = owner == Some(ep.key());
    let kept = owns || ep.vmd;
    // Untrusted: the owner's other functions are stopped, so its group admits it.
    if !acc.entries_trusted {
        return match (kept, same_device(owner, ep.key())) {
            (true, _) => DmaAction::Leave,
            (false, true) => DmaAction::Stop,
            (false, false) => DmaAction::Block,
        };
    }
    match listed(rec, ep) {
        Some(DMA_REASON_UNSTOPPED) => DmaAction::Block,
        Some(DMA_REASON_SCANOUT) if ep.class == CLASS_DISPLAY || owns => DmaAction::Leave,
        Some(DMA_REASON_SCANOUT) => DmaAction::Stop,
        _ if kept => DmaAction::Leave,
        _ => DmaAction::Stop,
    }
}

/// A SCANOUT entry naming a function that is neither a display nor the owner.
pub fn scanout_mismatch(rec: &DmaHandoff, ep: &Endpoint, owner: Option<(u16, u8, u8)>) -> bool {
    listed(rec, ep) == Some(DMA_REASON_SCANOUT)
        && ep.class != CLASS_DISPLAY
        && owner != Some(ep.key())
}

/// The reason the record lists `ep` with, if it lists it.
pub fn listed(rec: &DmaHandoff, ep: &Endpoint) -> Option<u8> {
    let used = &rec.masters[..usize::from(rec.count).min(rec.masters.len())];
    used.iter().find(|m| (m.segment, m.bus, m.devfn) == ep.key()).map(|m| m.reason)
}
