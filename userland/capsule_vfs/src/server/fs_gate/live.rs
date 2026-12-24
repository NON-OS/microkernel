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

//! The kernel and registry calls the gates make (refuse.rs `Asks`), kept
//! apart so every rule the gates hold is pure and runs on the host.

use nonos_libc::{mk_cap_check, slice::service::service_lookup_into};

use super::refuse::Asks;

/// The asks of a running vfs, each made at the need.
pub struct Live;

impl Asks for Live {
    fn holds(&self, pid: u32, cap: u64) -> bool {
        mk_cap_check(pid, cap)
    }

    /// The pid and port the registry holds `name` under, asked now and kept
    /// nowhere, so an owner that ended is not followed to the next holder of its pid.
    fn owner(&self, name: &[u8]) -> Option<(u32, u32)> {
        let (mut port, mut pid) = (0u32, 0u32);
        let rc = service_lookup_into(name, Some(&mut port), Some(&mut pid));
        (rc == 0 && pid != 0).then_some((pid, port))
    }
}
