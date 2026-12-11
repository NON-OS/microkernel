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

pub(super) const MSR_AMD_SYSCFG: u32 = 0xC0010010;
/// SEV_STATUS: bit 0 set when the guest runs with SEV memory encryption.
pub(super) const MSR_AMD_SEV_STATUS: u32 = 0xC0010131;
pub(super) const SEV_STATUS_ENABLED: u64 = 1;
pub(super) const SYSCFG_MEM_ENCRYPT_BIT: u64 = 1 << 23;
