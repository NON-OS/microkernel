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

//! The network a caller leaves through: its app when its grant names
//! one (O-N3), the default of the person otherwise.

use nonos_libc::slice::service::service_lookup_into;
use nonos_route_choice::Chosen;

use super::app_service::service_of;

/// The network `pid` leaves through, asked afresh.
pub fn chosen_for(pid: u32) -> Chosen {
    match service_of(pid, registered_pid) {
        Some(service) => nonos_route_choice::read_for(service),
        None => nonos_route_choice::read(),
    }
}

fn registered_pid(service: &[u8]) -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(service.as_ref(), Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}
