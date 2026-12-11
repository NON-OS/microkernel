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

//! Whether the capability table of the kernel allows a call, as the gate
//! compares it with the allowlist.

/// The cap_table answer of the kernel for `n` under token `t`, for a caller that
/// is not the launcher.
pub fn tables_allow(
    t: &crate::capabilities::CapabilityToken,
    n: crate::syscall::numbers::SyscallNumber,
) -> bool {
    super::cap_table::is_allowed(t, n, false)
}
