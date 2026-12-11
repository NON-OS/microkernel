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

use core::sync::atomic::{AtomicU32, Ordering};

use super::super::wire::{lookup_pid, send_to};
use super::constants::{MAGIC, OP_CURSOR_UPDATE, SERVICE};

static COMPOSITOR_PID: AtomicU32 = AtomicU32::new(0);

/// Move the drawn pointer to (x, y), shown or not, for the compositor
/// frame trace with when the input that moved it was posted (uptime ms, kept
/// to 32 bits; 0 for none), the cycle counter when this router took it
/// from the input ring of the kernel, its earliest reading of it (0 where the
/// clock page gives no counter), and the post in whole nanoseconds on the
/// uptime clock, as the kernel dated it. The 32-byte body is the third
/// version; a compositor that reads 24 or 16 takes the words it knows.
pub fn cursor_update(
    _port_slot: &mut u32,
    request_id: u32,
    (x, y): (u32, u32),
    visible: bool,
    ((posted_ms, posted_ns), ticks): ((u32, u64), u64),
) -> bool {
    let mut pid = COMPOSITOR_PID.load(Ordering::Relaxed);
    if pid == 0 {
        match lookup_pid(SERVICE) {
            Some(found) => {
                COMPOSITOR_PID.store(found, Ordering::Relaxed);
                pid = found;
            }
            None => return false,
        }
    }
    let mut payload = [0u8; 32];
    payload[0..4].copy_from_slice(&x.to_le_bytes());
    payload[4..8].copy_from_slice(&y.to_le_bytes());
    payload[8..12].copy_from_slice(&(visible as u32).to_le_bytes());
    payload[12..16].copy_from_slice(&posted_ms.to_le_bytes());
    payload[16..24].copy_from_slice(&ticks.to_le_bytes());
    payload[24..32].copy_from_slice(&posted_ns.to_le_bytes());
    send_to(pid, MAGIC, OP_CURSOR_UPDATE, request_id, &payload)
}
