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

//! The kept release roots on the keyring loop: the shell requests on the
//! wire (`nonos_lock::roots_wire`), and the one kernel ask of each turn.

use alloc::vec::Vec;

use nonos_libc::mk_uptime_ms;
use nonos_libc::slice::bytes::debug_line;
use nonos_libc::slice::kept_roots::KEPT_ROOTS_LEN;
use nonos_libc::slice::kept_roots::{mk_read_kept_roots, mk_restore_release_roots, KEPT_READ_LEN};
use nonos_lock::roots_wire::{parse_load, parse_state, state_answer, OP_ROOTS_LOAD};
use nonos_lock::wire::{E_INVAL, OK};

use super::kept::Kept;
use crate::protocol::{encode_response, Request};

fn now() -> u64 {
    u64::try_from(mk_uptime_ms()).unwrap_or(0)
}

pub fn start() -> Kept {
    Kept::new(now())
}

/// One turn of the loop: never waits on the shell.
pub fn tick(kept: &mut Kept) {
    let read = |held: u64| {
        let mut out = [0u8; KEPT_READ_LEN];
        match mk_read_kept_roots(held, &mut out) {
            Ok(Some(generation)) => Some((out[..KEPT_ROOTS_LEN].to_vec(), generation)),
            _ => None,
        }
    };
    if let Some(line) = kept.tick(now(), read) {
        let _ = debug_line(line);
    }
}

/// A request of the shell, already let through by its caller check.
pub fn handle(kept: &mut Kept, req: Request<'_>) -> Vec<u8> {
    if req.op == OP_ROOTS_LOAD {
        let Some((_, handed)) = parse_load(req.payload) else {
            return encode_response(req.seq, E_INVAL, &[]);
        };
        let (status, restored) = kept.load(handed, mk_restore_release_roots);
        return encode_response(req.seq, status, &restored.to_le_bytes());
    }
    match parse_state(req.payload) {
        Some((_, written)) => {
            let (generation, bytes) = kept.state(written);
            encode_response(req.seq, OK, &state_answer(generation, bytes))
        }
        None => encode_response(req.seq, E_INVAL, &[]),
    }
}
