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

//! Control-op authorization. A sensitive op is allowed only when the
//! kernel-attested `sender_pid` matches the project pid the registry
//! bound to an authorized caller service. Lookup miss or pid 0 rejects.

use nonos_libc::slice::service::service_lookup_into;

fn owner_pid(service: &[u8]) -> Option<u32> {
    let mut pid: u32 = 0;
    let rc = service_lookup_into(service.as_ref(), None, Some(&mut pid));
    if rc != 0 || pid == 0 {
        return None;
    }
    Some(pid)
}

pub fn authorized(sender_pid: u32, service: &[u8]) -> bool {
    owner_pid(service) == Some(sender_pid)
}

pub fn authorized_any(sender_pid: u32, services: &[&[u8]]) -> bool {
    services.iter().any(|s| authorized(sender_pid, s))
}
