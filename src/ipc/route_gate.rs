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

//! The capability check of the router, the last gate before a message is queued.

use crate::process::caps;
use crate::services::registry::{routes, ServiceEndpoint};

/*
 * The capability check of the route, by the rule every gate of a send applies
 * (services/registry/send_rule.rs routes). It is the last before the message
 * is queued, and a refusal here is said: the gates before it admitted the
 * send, so a refusal means they and the route disagree.
 */
pub(super) fn route_admits(caller_pid: u32, target: &str, endpoint: &ServiceEndpoint) -> bool {
    let held = caps::bits(caller_pid);
    if routes(target, endpoint.caps_required, held) {
        return true;
    }
    crate::log::warn!(
        "[ROUTE-DENY] pid={} ipc to {} needs caps {:#x}, holds {:#x}",
        caller_pid,
        target,
        endpoint.caps_required,
        held.unwrap_or(0)
    );
    false
}
