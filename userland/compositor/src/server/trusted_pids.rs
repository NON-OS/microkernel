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

//! The trusted sources' pids now (`trusted_rule::TRUSTED_SOURCES`), looked
//! up on every ask so a restarted shell is recognised at once.

use nonos_libc::slice::service::service_lookup_into;

use crate::state::trusted_rule::TRUSTED_SOURCES;

pub fn trusted_pids() -> [Option<u32>; TRUSTED_SOURCES.len()] {
    TRUSTED_SOURCES.map(|name| {
        let (mut port, mut pid) = (0u32, 0u32);
        let rc = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
        (rc >= 0 && pid != 0).then_some(pid)
    })
}
