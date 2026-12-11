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

//! The DARTs in service and the translation domains over them, as the
//! the IOMMU contract of kernel sees them (memory::iommu). Pure over `DartRegs`
//! and `Tables`, tested against models in userland/apple_proofs.
//!
//! A domain takes the walk of the first DART a device of it attaches to and
//! serves that DART alone: its tables are built for the geometry of that DART,
//! and a device behind another DART is refused. A map before that first
//! attach has no tables to go in, and is refused. A DART is probed at boot
//! without a write, and reset (every stream off) only when its first device
//! attaches, so a DART firmware still uses keeps its streams until then.

extern crate alloc;
use alloc::vec::Vec;

pub use super::set_unit::Unit;
use super::table::{MapError, Space};
use super::unit::{DartError, DartRegs};

/// Domains the set keeps at once.
pub const MAX_DOMAINS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetError {
    /// Every domain slot is taken.
    Exhausted,
    /// No live domain has that id.
    NoDomain,
    /// No DART in service has that phandle.
    NoUnit,
    /// The domain serves another DART.
    OtherUnit,
    /// Another domain holds the stream.
    Held,
    /// The domain has no tables yet: no device has attached to it.
    Unbound,
    /// A device address, physical address or length off a 16 KiB page.
    Unaligned,
    /// Part of an unmapped range had nothing mapped.
    NotMapped,
    /// A failed map whose pages a stream may still reach: the memory
    /// behind it is never to be reused.
    Stranded,
    NoMemory,
    Map(MapError),
    Dart(DartError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Domain {
    /// The DART it serves and its tables, from its first attach on.
    pub(super) bound: Option<(usize, Space)>,
    /// The streams of that DART attached to it, one bit each.
    pub(super) streams: [u64; 4],
}

impl Domain {
    pub(super) fn holds(&self, sid: u8) -> bool {
        self.streams[usize::from(sid / 64)] & (1 << (sid % 64)) != 0
    }

    pub(super) fn set(&mut self, sid: u8, on: bool) {
        let (word, bit) = (usize::from(sid / 64), 1u64 << (sid % 64));
        self.streams[word] = if on { self.streams[word] | bit } else { self.streams[word] & !bit };
    }
}

pub struct DartSet<R: DartRegs + Copy> {
    pub units: Vec<Unit<R>>,
    pub(super) domains: [Option<Domain>; MAX_DOMAINS],
}

impl<R: DartRegs + Copy> DartSet<R> {
    pub fn new(units: Vec<Unit<R>>) -> Self {
        DartSet { units, domains: [None; MAX_DOMAINS] }
    }

    pub fn unit(&self, phandle: u32) -> Option<usize> {
        self.units.iter().position(|u| u.phandle == phandle)
    }

    /// True when `phandle` names a DART in service with stream `sid`.
    pub fn translates(&self, phandle: u32, sid: u32) -> bool {
        self.unit(phandle).is_some_and(|u| sid < self.units[u].geometry.streams)
    }

    /// The space the streams of a bound domain walk.
    pub fn space(&self, at: usize) -> Option<Space> {
        Some(self.domains.get(at).copied().flatten()?.bound?.1)
    }

    /// The narrowest device address width of the DARTs in service.
    pub fn ias(&self) -> Option<u32> {
        self.units.iter().map(|u| u.geometry.ias).min()
    }
}
