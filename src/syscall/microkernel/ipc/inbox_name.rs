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

//! `resolve_for_recv` maps the endpoint argument of a receive syscall to the
//! registry name to drain: 0 is the caller `proc.<pid>` inbox; any other
//! endpoint must be registered and held by the caller.

extern crate alloc;

use alloc::string::String;

use crate::services::registry::{lookup_port, lookup_service};
use crate::syscall::microkernel::errnos::{ERRNO_ACCES, ERRNO_NOENT};
use crate::syscall::microkernel::narrow::u32_arg;

// Resolve a syscall `endpoint` argument to the registry name the
// receive path should drain. `0` means "my own per-process inbox";
// anything else must be a registry endpoint the caller owns.
pub(super) fn resolve_for_recv(endpoint: u64, pid: u32) -> Result<String, i64> {
    if endpoint == 0 {
        return Ok(alloc::format!("proc.{}", pid));
    }
    let numeric = alloc::format!("endpoint.{}", endpoint);
    let ep = lookup_service(&numeric).or_else(|| u32_arg(endpoint).and_then(lookup_port));
    match ep {
        None => Err(ERRNO_NOENT),
        Some(ep) if ep.pid == pid => {
            Ok(if ep.name == numeric { numeric } else { alloc::format!("proc.{}", pid) })
        }
        Some(_) => Err(ERRNO_ACCES),
    }
}
