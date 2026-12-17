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

//! Control-op authorization. Resolves the project pid the registry bound
//! to a service and compares it to the kernel-attested `sender_pid`.
//! Lookup miss or pid 0 rejects (fail-closed).

use nonos_libc::slice::service::service_lookup_into;

const ADMIN_SERVICE: &[u8] = b"net.admin";
/// City, the one client that reads the agora mail sealed to the address of
/// this node.
const INBOX_SERVICE: &[u8] = b"app.city";

fn owner_pid(service: &[u8]) -> Option<u32> {
    let mut pid: u32 = 0;
    let rc = service_lookup_into(service, None, Some(&mut pid));
    if rc != 0 || pid == 0 {
        return None;
    }
    Some(pid)
}

/// Tier-2 administrative ops. No capsule is spawned as `net.admin`
/// today, so the lookup misses and every caller is denied
/// (deny-by-default). A future admin/settings principal registered
/// under that name enables these ops with no handler change.
pub fn admin(sender_pid: u32) -> bool {
    owner_pid(ADMIN_SERVICE) == Some(sender_pid)
}

/// The inbox (NKA-2026-154 part B): only the process the kernel registered
/// the City service to at spawn may take it.
pub fn inbox_reader(sender_pid: u32) -> bool {
    owner_pid(INBOX_SERVICE) == Some(sender_pid)
}
