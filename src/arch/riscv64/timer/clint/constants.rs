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

//! CLINT register offsets (MSIP, MTIMECMP, MTIME), the hart count they fit
//! and the default base address.

pub(super) const MSIP_BASE: u64 = 0x0000;
pub(super) const MTIMECMP_BASE: u64 = 0x4000;
pub(super) const MTIME: u64 = 0xBFF8;
/// Harts a CLINT serves: MTIMECMP words fit between 0x4000 and MTIME.
pub(super) const HARTS: usize = ((MTIME - MTIMECMP_BASE) / 8) as usize;
pub(super) const DEFAULT_BASE: u64 = 0x0200_0000;
