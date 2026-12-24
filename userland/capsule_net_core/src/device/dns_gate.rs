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

//! The DNS reply check at the device (dns_reply.rs): each frame leaving is
//! shown to it, and each frame received is taken or dropped, and counted,
//! by it before smoltcp reads it.

use core::sync::atomic::{AtomicU32, Ordering};

use spin::Mutex;

use crate::device::dns_reply::{Noted, Verdict};

static NOTED: Mutex<Noted> = Mutex::new(Noted::new());
/// The replies dropped since boot.
static DROPPED: AtomicU32 = AtomicU32::new(0);

/// Note `frame` as it leaves, if it is a DNS query.
pub fn sent(frame: &[u8]) {
    NOTED.lock().sent(frame, nonos_libc::mk_uptime_ms());
}

/// Whether the received `frame` goes on to smoltcp.
pub fn admit(frame: &[u8]) -> bool {
    let verdict = NOTED.lock().received(frame, nonos_libc::mk_uptime_ms());
    if verdict == Verdict::Drop {
        DROPPED.fetch_add(1, Ordering::Relaxed);
        return false;
    }
    true
}
