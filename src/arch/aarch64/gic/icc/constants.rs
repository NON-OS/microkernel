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

//! ICC_SRE_EL1 bits: SRE, DFB, DIB and Enable, which `init` sets together to
//! use the system-register CPU interface.

pub(super) const ICC_SRE_SRE: u64 = 1 << 0;
pub(super) const ICC_SRE_DFB: u64 = 1 << 1;
pub(super) const ICC_SRE_DIB: u64 = 1 << 2;
pub(super) const ICC_SRE_ENABLE: u64 = 1 << 3;
