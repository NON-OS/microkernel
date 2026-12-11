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

//! The keyring operations for the kept release roots
//! (`nonos_lock::roots_wire`): the hand-over at start and the ask for a
//! newer sealed list. The bytes pass through as they are.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{ipc_call, mk_getpid};
use nonos_lock::roots_wire::{load_request, state_request, Handed, ROOTS_MAX};
use nonos_lock::wire::{reply, REPLY_HDR_LEN};

/// The shell asks these on its own, on the thread that serves its frame
/// loop: the budget of what the desktop asks vfs on its own
/// (vfs_client/constants.rs). An answer that comes later is not lost: the
/// hand-over is asked again and the keyring says it was settled.
const TIMEOUT_MS: u64 = 300;
/// A state answer: the generation, then at most a hand-over of bytes.
const REPLY_MAX: usize = REPLY_HDR_LEN + 8 + ROOTS_MAX;

/// The status and body of the keyring answer, or None when it gave none.
fn call(request: &[u8], seq: u32) -> Option<(i32, Vec<u8>)> {
    let port = super::port()?;
    let mut rx = vec![0u8; REPLY_MAX];
    let n = ipc_call(port as u64, &request, &mut rx[..], TIMEOUT_MS);
    let n = usize::try_from(n).ok().filter(|&n| n >= REPLY_HDR_LEN)?;
    let (status, body) = reply(&rx[..n.min(rx.len())], seq)?;
    Some((status, body.to_vec()))
}

/// Whether the keyring is started, so an ask can reach it.
pub fn up() -> bool {
    super::port().is_some()
}

/// Hand over the file, or no file. None also for a file past the bound.
pub fn load(seq: u32, handed: Handed<'_>) -> Option<(i32, Vec<u8>)> {
    call(&load_request(seq, mk_getpid(), handed)?, seq)
}

/// Ask for a sealed list newer than generation `written`.
pub fn state(seq: u32, written: u64) -> Option<(i32, Vec<u8>)> {
    call(&state_request(seq, mk_getpid(), written), seq)
}
