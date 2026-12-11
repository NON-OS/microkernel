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

//! `AicVersion` and `AicInfo`: the revision of an Apple AIC, register blocks and
//! interrupt cell count as its device-tree node describes them.

/// The revision an AIC node declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AicVersion {
    V1,
    V2,
    V3,
}

impl AicVersion {
    pub fn number(self) -> u64 {
        match self {
            AicVersion::V1 => 1,
            AicVersion::V2 => 2,
            AicVersion::V3 => 3,
        }
    }
}

/// An AIC as its node describes it.
#[derive(Debug, Clone, Copy)]
pub struct AicInfo {
    pub version: AicVersion,
    /// The register block, `reg` 0 (`core` from AIC2 on).
    pub core: (u64, u64),
    /// The event register, `reg` 1 (`event`), from AIC2 on. AIC1 reads its
    /// events from the core block.
    pub event: Option<(u64, u64)>,
    /// 3: type, number, flags. 4: type, die, number, flags, on the SoCs
    /// built from more than one die.
    pub interrupt_cells: u32,
}
