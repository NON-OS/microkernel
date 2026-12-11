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

//! `Acked`: an interrupt this CPU has acknowledged and not yet ended. It
//! keeps the INTID and the raw IAR value the EOI writes back; `RAW_GROUP0`
//! marks a GICv3 Group 0 acknowledge, which ends through ICC_EOIR0_EL1.

/// An interrupt this CPU has acknowledged and not yet finished.
///
/// `raw` is what the acknowledge register returned and what the end of
/// interrupt has to write back. On GICv3 that is the INTID itself; GICv2 adds
/// the sending CPU to the value of an SGI and refuses an EOI that leaves it out.
/// Set in `Acked::raw` for an interrupt acknowledged as Group 0, which ends
/// through ICC_EOIR0_EL1 rather than EOIR1. No INTID or GICv2 IAR value
/// reaches bit 31.
pub(super) const RAW_GROUP0: u32 = 1 << 31;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Acked {
    pub intid: u32,
    pub(super) raw: u32,
}
