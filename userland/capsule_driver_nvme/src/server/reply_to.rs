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
//! Where a reply goes. The client of the kernel (pid 0) reads its replies on
//! the kernel reply endpoint; every other sender gets its reply back itself.
//! Every reply went to the kernel endpoint, refusals and health checks
//! for any capsule included, with the request of the sender id, so any capsule
//! could plant a reply the storage client of the kernel took for its own
//! (NKA-2026-111).

use core::sync::atomic::{AtomicU32, Ordering};

use nonos_libc::{mk_ipc_reply, mk_ipc_send};

use super::reply_dest::{dest, Dest};
use crate::protocol::KERNEL_REPLY_ENDPOINT;

/// The sender of the request being served; the loop serves one at a time.
static SERVING: AtomicU32 = AtomicU32::new(0);

/// The request from `sender` is served next.
pub fn serving(sender: u32) {
    SERVING.store(sender, Ordering::Relaxed);
}

/// Send `len` bytes at `buf` to whoever sent the request being served.
pub fn send(buf: *const u8, len: usize) -> i64 {
    match dest(SERVING.load(Ordering::Relaxed)) {
        Dest::Kernel => mk_ipc_send(KERNEL_REPLY_ENDPOINT, buf, len),
        Dest::Sender(pid) => mk_ipc_reply(pid, buf, len),
    }
}
