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

//! OP_DESCRIPTOR: the address of the bound device and its HID descriptor.

use crate::protocol::{Request, E_NOT_FOUND, E_OK};
use crate::server::respond;
use crate::state::State;

pub fn handle(state: &State, sender_pid: u32, req: &Request, out: &mut [u8]) {
    if !state.found() {
        let _ = respond::send(sender_pid, req, E_NOT_FOUND, &[], out);
        return;
    }
    let mut body = [0u8; 34];
    body[0] = state.addr;
    body[2..4].copy_from_slice(&(state.descriptor_len as u16).to_le_bytes());
    body[4..4 + state.descriptor_len].copy_from_slice(&state.descriptor[..state.descriptor_len]);
    let _ = respond::send(sender_pid, req, E_OK, &body[..4 + state.descriptor_len], out);
}
