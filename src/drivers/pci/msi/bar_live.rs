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

//! The MSI-X table and PBA are written through a BAR the caller described
//! once. The device may since have stopped decoding it, or been given
//! another base, and a write then lands in whatever owns that physical
//! address now. Each access asks config space first.

use super::super::config::ConfigSpace;
use super::super::constants::{bar_offset, CFG_COMMAND};
use super::super::types::PciAddress;
use super::bar_match::decodes_at;

/// Whether `address` BAR `index` decodes memory at `base` now. Config
/// space that cannot be read answers no.
pub(super) fn still_decodes(address: &PciAddress, index: u8, base: u64) -> bool {
    let cfg = ConfigSpace::new(*address);
    let (Ok(command), Ok(lo)) = (cfg.read16(CFG_COMMAND), cfg.read32(bar_offset(index))) else {
        return false;
    };
    let hi = if index < 5 { cfg.read32(bar_offset(index + 1)).unwrap_or(0) } else { 0 };
    decodes_at(command, lo, hi, base)
}
