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

use super::super::wire::{call, lookup_pid, lookup_port};
use super::constants::{MAGIC, OP_LIFECYCLE_SUBSCRIBE, SERVICE};

/// Ask the window manager for its lifecycle notices, the focus notice
/// among them: the pid of the window manager that took the subscription,
/// None when none did.
pub fn subscribe(port_slot: &mut u32, request_id: u32) -> Option<u32> {
    let pid = lookup_pid(SERVICE)?;
    if *port_slot == 0 {
        *port_slot = lookup_port(SERVICE)?;
    }
    if call(*port_slot, MAGIC, OP_LIFECYCLE_SUBSCRIBE, request_id, &[], &mut []).ok()? != 0 {
        *port_slot = 0;
        return None;
    }
    Some(pid)
}

/// The pid the window manager runs as now, None when none is announced.
pub fn running() -> Option<u32> {
    lookup_pid(SERVICE)
}
