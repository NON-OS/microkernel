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

//! What the ADT DARTs and mappers are read into (adt_dart.rs).

use crate::adt::AdtError;

/// DARTs and mappers kept. An Apple M5 Mac has up to 37 DART instances in
/// 30 nodes, and 110 mappers.
pub const MAX_DARTS: usize = 40;
pub const MAX_MAPPERS: usize = 160;
/// Streams on a t8110 DART.
pub const STREAMS: u32 = 256;
/// The least window that holds the registers of 256 streams.
pub const WINDOW_MIN: u64 = 0x1800;
/// The phandle the kernel tree gives DART `i`: `PHANDLE_BASE + i`, clear of
/// those of the AIC.
pub const PHANDLE_BASE: u32 = 0x100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dart {
    pub base: u64,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mapper {
    /// What a device `iommu-parent` names it by.
    pub phandle: u32,
    /// The DART it belongs to, as an index into `Darts::units`.
    pub dart: usize,
    pub stream: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DartError {
    Adt(AdtError),
    TooMany,
    /// A `vm-base` neither four nor eight bytes long.
    VmBase,
    /// A window too small for the registers of 256 streams, or one whose
    /// end runs past the address space.
    Window,
    /// A mapper without a phandle, or whose stream is past that of the DART.
    Mapper,
    /// An `instance` not 16 bytes a window, or naming no DART window.
    Instance,
}

/// The first node left out because it reads wrongly: its name, why, and the
/// lengths of the properties the rules hold, for the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    pub name: [u8; 32],
    pub why: DartError,
    /// `reg`, `vm-base` and `instance`, in bytes; zero when absent.
    pub lens: [usize; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Darts {
    pub units: [Option<Dart>; MAX_DARTS],
    pub count: usize,
    pub mappers: [Option<Mapper>; MAX_MAPPERS],
    pub mapper_count: usize,
    /// Nodes whose mappers were left out (several DART windows) or that
    /// were left out whole (several windows and no `instance`, or read
    /// wrongly).
    pub left_out: usize,
    /// Of those, the nodes read wrongly, and the first of them.
    pub refused_count: usize,
    pub refused: Option<Refused>,
}

impl Darts {
    pub const EMPTY: Self = Darts {
        units: [None; MAX_DARTS],
        count: 0,
        mappers: [None; MAX_MAPPERS],
        mapper_count: 0,
        left_out: 0,
        refused_count: 0,
        refused: None,
    };

    /// Mappers a device can name.
    pub fn live_mappers(&self) -> usize {
        self.mappers[..self.mapper_count].iter().flatten().count()
    }

    /// The DART and stream a device `iommu-parent` names, if any.
    pub fn resolve(&self, iommu_parent: u32) -> Option<(usize, u8)> {
        let m = self.mappers[..self.mapper_count].iter().flatten();
        m.clone().find(|m| m.phandle == iommu_parent).map(|m| (m.dart, m.stream))
    }
}
