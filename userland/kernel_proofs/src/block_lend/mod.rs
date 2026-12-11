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
//! The kernel lend of the surface of a reader to a block device for one read
//! (src/hardware/broker/dma/import): what a lend is refused for, held
//! exhaustively.

#[path = "../../../../src/hardware/broker/dma/import/lend_rule.rs"]
pub mod rule;

/// the read surface of engine.tide, which one lend carries whole.
#[cfg(test)]
#[path = "../../../capsule_tide/src/direct/blocks.rs"]
pub mod tide_blocks;

#[cfg(test)]
mod tests;
