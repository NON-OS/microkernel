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

//! The shell's save now to the Linux personality (nonos_serve_wire::save):
//! once the screen is locked and before Power Off, a kept home goes to the
//! disk whole. The shell asks the run role, the one peer it already has
//! among the apps, and waits no longer than the wait the reason names; it
//! goes on whatever comes back, so a personality that hangs holds up
//! neither a lock nor Power Off.

use nonos_libc::{ipc_call, slice::service::service_lookup_into};
use nonos_serve_wire::save::{save_request, saved_of, wait_ms, SAVE_LEN};

const RUN_ROLE: &[u8] = b"app.linux.run";

/// What came of a save asked for `why`; None when no run role is up or
/// none answered in time.
pub fn save_now(why: u8) -> Option<u8> {
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(RUN_ROLE, Some(&mut port), Some(&mut pid)) < 0 || port == 0 {
        return None;
    }
    let mut rx = [0u8; SAVE_LEN];
    let n = ipc_call(port as u64, &save_request(why), &mut rx, wait_ms(why));
    usize::try_from(n).ok().and_then(|n| saved_of(&rx[..n.min(SAVE_LEN)]))
}
