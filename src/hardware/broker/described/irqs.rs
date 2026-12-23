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

//! The interrupt lines of a described device, in the order its own node lists
//! them: the only ones its driver may bind.

/// Lines kept of one device. The rest of a longer list cannot be bound.
const MAX_DESCRIBED_IRQS: usize = 8;

/// Each place of the node, `None` where no device can raise what it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DescribedIrqs(pub [Option<(u32, bool)>; MAX_DESCRIBED_IRQS]);

impl DescribedIrqs {
    /// The line its record names: the first of the node, or 0.
    pub fn first(&self) -> u32 {
        self.0[0].map_or(0, |(line, _)| line)
    }

    /// Whether `line` is edge triggered, `None` when the node does not list it.
    pub fn trigger(&self, line: u32) -> Option<bool> {
        self.0.iter().flatten().find(|(l, _)| *l == line).map(|(_, edge)| *edge)
    }
}
