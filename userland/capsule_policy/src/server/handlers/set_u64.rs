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

use crate::store::set_u64;
use nonos_policy_proto::{Field, E_BAD_LEN, E_INVAL, KIND_U64, OP_SET};

use super::super::respond;

pub fn handle(pid: u32, field: Field, payload: &[u8]) {
    let Ok(raw) = <[u8; 8]>::try_from(payload) else {
        respond::err(pid, OP_SET, field as u32, KIND_U64, E_BAD_LEN);
        return;
    };
    if !set_u64::set(field, u64::from_le_bytes(raw)) {
        respond::err(pid, OP_SET, field as u32, KIND_U64, E_INVAL);
        return;
    }
    crate::restore::chosen::set(field);
    respond::ok(pid, OP_SET, field as u32, KIND_U64, &[]);
}
