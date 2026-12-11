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

//! `caller_has_register_right`: whether the current process token may
//! register service names, either by the register right or as admin.

/// True if the current process is allowed to register a service name it does
/// not already own.
pub(crate) fn caller_has_register_right() -> bool {
    let token = crate::syscall::capabilities::current_caps_or_default();
    token.can_register_service() || token.is_admin()
}
