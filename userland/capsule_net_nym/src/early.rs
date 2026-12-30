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

//! A caller that arrives before the gateway transport is up is answered, not
//! dropped. The wait read each early request into one byte, which destroyed
//! it, and its caller waited out its whole timeout for an answer that was
//! never coming; every request lost so held a place of its caller's at this
//! service until the caller exited.

use crate::protocol::{E_NO_TCP, MAGIC};

/// The reply header: magic, version, op, errno, request id, length.
pub const HDR_LEN: usize = 20;
pub const RETRY_BACKOFF_MS: u64 = 250;

/// Wait until `ready`, answering each request `take` hands over with
/// `answer` meanwhile. `take` fills the buffer and says how much it took and
/// from whom (a sender of 0 is the kernel, never answered).
pub fn wait_with(
    mut ready: impl FnMut() -> bool,
    mut take: impl FnMut(&mut [u8]) -> (i64, u32),
    mut answer: impl FnMut(u32, &[u8]),
) {
    let mut rx = [0u8; HDR_LEN + 64];
    loop {
        if ready() {
            return;
        }
        rx.fill(0);
        let (n, sender) = take(&mut rx[..]);
        if n > 0 && sender != 0 {
            answer(sender, &refusal(&rx));
        }
    }
}

/// The answer to an early request: no transport under it yet, under its op and id.
pub fn refusal(rx: &[u8]) -> [u8; HDR_LEN] {
    let mut tx = [0u8; HDR_LEN];
    tx[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&1u16.to_le_bytes());
    tx[6..8].copy_from_slice(&rx[6..8]);
    tx[8..10].copy_from_slice(&E_NO_TCP.to_le_bytes());
    tx[12..16].copy_from_slice(&rx[12..16]);
    tx
}
