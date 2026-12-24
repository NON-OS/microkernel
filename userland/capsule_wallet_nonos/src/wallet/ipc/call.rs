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

use alloc::{vec, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use nonos_libc::ipc_call;

use super::constants::HDR_LEN;
use super::keyring_wait::KEYRING_TIMEOUT_MS;

/// The keyring's answer to a key id made by an earlier run of it: every id
/// this window holds is of that run (capsule_keyring store/generation.rs).
pub const ESTALE: i32 = -116;

/* Set by any keyring call answered ESTALE, taken by the window's tick. */
static STALE: AtomicBool = AtomicBool::new(false);

/// Note a keyring status: an ESTALE is kept for the tick to act on.
pub fn note(status: i32) {
    if status == ESTALE {
        STALE.store(true, Ordering::Relaxed);
    }
}

/// Whether a keyring call was answered ESTALE since this was last asked.
pub fn take_stale() -> bool {
    STALE.swap(false, Ordering::Relaxed)
}

pub fn keyring_call(port: u32, op: u16, payload: &[u8], rx_len: usize) -> Result<Vec<u8>, i32> {
    let mut tx = Vec::with_capacity(HDR_LEN + payload.len());
    tx.extend_from_slice(&1u32.to_le_bytes());
    tx.extend_from_slice(&op.to_le_bytes());
    tx.extend_from_slice(&0u16.to_le_bytes());
    tx.extend_from_slice(payload);
    let mut rx = vec![0u8; HDR_LEN + rx_len];
    let rc = ipc_call(port as u64, &tx, &mut rx[..], KEYRING_TIMEOUT_MS);
    /* The request may carry a secret (an imported key, recovery words): no
     * copy of it stays in the heap. Nor does an answer that is not handed
     * on. */
    wipe(&mut tx);
    if rc < HDR_LEN as i64 {
        wipe(&mut rx);
        return Err(-11);
    }
    rx.truncate(rc as usize);
    let status = i32::from_le_bytes([rx[4], rx[5], rx[6], rx[7]]);
    if status != 0 {
        wipe(&mut rx);
        note(status);
        return Err(status);
    }
    Ok(rx)
}

/// Zero a buffer so the write is not optimised away: zeroize volatile
/// writes and fence, with no unsafe in the wallet.
pub fn wipe(buf: &mut [u8]) {
    zeroize::Zeroize::zeroize(buf);
}
