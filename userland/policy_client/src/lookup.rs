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

//! Finding the store.

use core::ptr;

use nonos_libc::slice::service::service_lookup_into;
use nonos_policy_proto::POLICY_SERVICE_NAME;

/// The store port, or `None` while it has not announced itself yet.
///
pub fn lookup() -> Option<u32> {
    let mut port: u32 = 0;
    let rc = service_lookup_into(&POLICY_SERVICE_NAME, Some(&mut port), None);
    if rc != 0 || port == 0 {
        return None;
    }
    Some(port)
}
