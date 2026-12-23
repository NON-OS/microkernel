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

//! Sending the confirmed power off. It takes the confirmation itself, which
//! only the answer of the router makes (state/power_off.rs), so nothing in the
//! shell can reach the call without one.

use nonos_libc::{ipc_call, slice::service::service_lookup_into};

use super::frame::{heard, request, Heard, HDR_LEN, SERVICE};
use crate::state::power_off::Confirmed;

/// A refusal answers at once; a power off that works never does. Before the
/// other CPUs stop, and this process with them, the firmware's prepare may
/// take 3 s and the disks' leave phase 15 s, so a shorter wait would tell the
/// person it failed while it was under way.
const TIMEOUT_MS: u64 = 30_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// No service is registered as `power.off`; nothing was sent.
    Missing,
    /// Sent, and this came back while the system still runs.
    Heard(Heard),
}

pub fn send(_go: Confirmed, request_id: u32) -> Sent {
    let mut port = 0u32;
    let rc = service_lookup_into(SERVICE, Some(&mut port), None);
    if rc < 0 || port == 0 {
        return Sent::Missing;
    }
    let tx = request(request_id);
    let mut rx = [0u8; HDR_LEN + 4];
    let rc = ipc_call(port as u64, &tx, &mut rx[..], TIMEOUT_MS);
    Sent::Heard(heard(rc, &rx, request_id))
}
