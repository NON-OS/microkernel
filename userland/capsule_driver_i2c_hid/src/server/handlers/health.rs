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

//! OP_HEALTHCHECK: the state of the driver, the keyboard it drives or found
//! and cannot read, and the counts of its polls and reports. The kernel gets
//! the whole answer; any other sender, setup asking whether a keyboard is
//! there, gets the found flag and the keyboard byte with every other field
//! zero, so it learns nothing of what is typed or when.

use crate::protocol::{Request, E_OK};
use crate::server::respond;
use crate::state::State;

pub fn handle(state: &State, sender_pid: u32, req: &Request, out: &mut [u8]) {
    let mut body = [0u8; 56];
    body[0] = state.found() as u8;
    body[1] = state.addr;
    body[2] = state.keyboard_bits();
    body[4..8].copy_from_slice(&state.i2c_port.to_le_bytes());
    body[8..12].copy_from_slice(&state.i2c_pid.to_le_bytes());
    body[16..24].copy_from_slice(&state.probes.to_le_bytes());
    body[24..26].copy_from_slice(&state.input_register.to_le_bytes());
    body[26..28].copy_from_slice(&(state.input_len as u16).to_le_bytes());
    body[32..40].copy_from_slice(&state.input_polls.to_le_bytes());
    body[40..48].copy_from_slice(&state.input_reports.to_le_bytes());
    body[48..56].copy_from_slice(&state.post_failures.to_le_bytes());
    if sender_pid != 0 {
        let (found, keyboard) = (body[0], body[2]);
        body = [0u8; 56];
        (body[0], body[2]) = (found, keyboard);
    }
    let _ = respond::send(sender_pid, req, E_OK, &body, out);
}
