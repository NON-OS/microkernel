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

use nonos_libc::slice::bytes::admin_policy_push;

pub fn submit(field_id: u32, kind: u32, value: &[u8]) -> i64 {
    admin_policy_push(field_id, kind, value)
}

/// True when the kernel took the value; a refusal is said on serial.
pub fn took(field_id: u32, kind: u32, value: &[u8]) -> bool {
    if submit(field_id, kind, value) == 0 {
        return true;
    }
    let line = b"[POLICY] the kernel refused a setting; it stays as it was\n";
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    false
}
