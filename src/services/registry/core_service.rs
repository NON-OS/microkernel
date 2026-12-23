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

//! Whether a process is a core service: one that owns the endpoint of a name
//! the registry keeps for them (reserved.rs), which only an Admin holder may
//! end (syscall/microkernel/kill_rule.rs).

use super::lookup_service;
use super::reserved::RESERVED_NAMES;

/// Whether process `group` owns the endpoint of a core service.
pub(crate) fn owns_core_service(group: u32) -> bool {
    group != 0
        && RESERVED_NAMES.iter().any(|name| lookup_service(name).is_some_and(|ep| ep.pid == group))
}
