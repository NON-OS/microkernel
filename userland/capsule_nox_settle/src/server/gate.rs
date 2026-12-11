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

//! the caller table of settle_proto (v1.4.7), asked of the registry now: which
//! pid owns each name the op admits.

use nonos_libc::slice::service::service_lookup_into;
use nonos_settle_proto::{admits, admits_flags, fetch_callers};

fn owner_of(name: &[u8]) -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
    (rc == 0 && pid != 0).then_some(pid)
}

pub fn admitted(op: u16, sender: u32) -> bool {
    admits(op, sender, owner_of)
}

/// ASYNC (flags bit 0) from payment or market.index pid, or a wallet
/// for BROADCAST, READ and INTENT (v1.4.23, v1.4.53).
pub fn flags_admitted(flags: u16, op: u16, sender: u32) -> bool {
    admits_flags(flags, op, sender, owner_of)
}

/// The callers of a FETCH form: ESCROW from payment alone (v1.4.24).
pub fn fetch_admitted(body: &[u8], sender: u32) -> bool {
    sender != 0 && fetch_callers(body).iter().any(|n| owner_of(n) == Some(sender))
}
