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
//! A domain has one set of tables, built for the walk of the first DART a
//! device of it attaches to. A device behind two DARTs has both walk those
//! same tables, so they cannot differ; a DART of another walk is refused. A
//! flush that sticks turns every stream of the domain off. A map before the first
//! attach has no tables to go in, and is refused. A DART is probed at boot
//! without a write, and reset (every stream off) only when a device attaches
//! and no other uses it, so a DART firmware still uses keeps its streams until
//! then, and one that was off in between is set up anew.

extern crate alloc;
use alloc::vec::Vec;

use super::left::Left;
pub use super::set_domain::Domain;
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
    /// The DART walks other tables than those of the domain, or the domain
    /// serves as many DARTs as it can.
    OtherUnit,
    /// A flush stuck under the domain: it takes no more devices or maps.
    Failed,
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

    /// What firmware left `phandle` doing; None before its first reset.
    pub fn left(&self, phandle: u32) -> Option<&Left> {
        self.units[self.unit(phandle)?].left.as_ref()
    }

    /// What the DART `phandle` names does now, by reads alone; None once it was
    /// taken.
    pub fn look(&self, phandle: u32) -> Option<Left> {
        let unit = &self.units[self.unit(phandle)?];
        unit.dart.is_none().then(|| Left::read(&unit.regs, unit.geometry.streams))
    }

    /// The space the streams of a bound domain walk.
    pub fn space(&self, at: usize) -> Option<Space> {
        self.domains.get(at).copied().flatten()?.space
    }

    /// The device address width of the DART `phandle` names, in bits; None
    /// when it is not in service.
    pub fn width(&self, phandle: u32) -> Option<u32> {
        Some(self.units[self.unit(phandle)?].geometry.ias)
    }

    /// The narrowest device address width of the DARTs in service.
    pub fn ias(&self) -> Option<u32> {
        self.units.iter().map(|u| u.geometry.ias).min()
    }
}
