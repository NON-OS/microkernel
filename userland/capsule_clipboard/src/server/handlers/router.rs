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

use super::{clear, clear_if, copy, generation, health, paste};
use crate::protocol::{
    parse, E_BAD_OP, OP_CLEAR, OP_CLEAR_IF, OP_COPY, OP_GENERATION, OP_HEALTHCHECK, OP_PASTE,
    RETIRED_OPS,
};
use crate::server::respond;
use crate::state::Clipboard;

pub fn route(
    clipboard: &mut Clipboard,
    sender_pid: u32,
    input: &[u8],
    out: &mut [u8],
    now_ms: u64,
) -> usize {
    let (req, payload) = match parse(input) {
        Ok(parsed) => parsed,
        Err((req, status)) => return respond::status(out, &req, status),
    };
    match req.op {
        OP_HEALTHCHECK => health::run(out, &req),
        OP_COPY => copy::run(clipboard, &req, sender_pid, payload, out, now_ms),
        OP_PASTE => paste::run(clipboard, &req, payload, out, now_ms),
        OP_CLEAR => clear::run(clipboard, &req, out, now_ms),
        OP_CLEAR_IF => clear_if::run(clipboard, &req, payload, out, now_ms),
        OP_GENERATION => generation::run(clipboard, &req, sender_pid, out),
        // Retired ops are refused like any unknown one, named so that no
        // later op takes their numbers (ops.rs).
        op if RETIRED_OPS.contains(&op) => respond::status(out, &req, E_BAD_OP),
        _ => respond::status(out, &req, E_BAD_OP),
    }
}
