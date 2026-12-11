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
//! Notifications for a thread: `signal` ORs bits in and names the threads
//! waiting on the notification; `wait` takes the bits, and with none
//! pending lists the thread to be woken by the next signal.

use alloc::vec::Vec;

use super::ipc::{self, ix};
use super::life::Held;
use super::rendezvous::enter;
use super::types::{Handle, Pid};
use super::waits::Refused;

fn object(h: &Held, group: Pid, n: Handle) -> usize {
    named(h, group, n).map_or(0, ix)
}

/// The object the capability at `group` slot `n` names, if any.
fn named(h: &Held, group: Pid, n: Handle) -> Option<u64> {
    h.tables.get(group as usize)?.slots.get(n as usize).copied().flatten().map(|k| k.object)
}

/// `signal` `bits` on the notification at `n` by thread `tid`; the threads
/// to wake.
pub fn signal(
    h: &mut Held,
    group: Pid,
    key: usize,
    tid: Pid,
    n: Handle,
    bits: u64,
) -> Result<Vec<Pid>, Refused> {
    enter(h, group, key, tid)?;
    ipc::signal(&h.tables, &h.ipc, &mut h.notes, &mut h.clock, tid, n, bits)
        .map_err(Refused::Ipc)?;
    let i = object(h, group, n);
    Ok(h.waits.take_note(i))
}

/// `wait` on the notification at `n` by thread `tid`: the pending bits,
/// cleared. With none pending and `list` set, `tid` is listed for the
/// next signal on it.
pub fn wait(
    h: &mut Held,
    group: Pid,
    key: usize,
    tid: Pid,
    n: Handle,
    list: bool,
) -> Result<u64, Refused> {
    enter(h, group, key, tid)?;
    let bits =
        ipc::wait(&h.tables, &h.ipc, &mut h.notes, &mut h.clock, tid, n).map_err(Refused::Ipc)?;
    if bits == 0 && list {
        let i = object(h, group, n);
        let via = (n, named(h, group, n).unwrap_or(0));
        h.waits.list(i, tid, via);
    }
    Ok(bits)
}

/// Push onto `gone` each listed thread whose wait has no capability
/// behind it any more: the slot it waited through was emptied (delete,
/// move, revoke, a class taken away, the table closed) or names another
/// object now. Each is unlisted, to be woken, so its wait runs again at
/// once and finds the slot gone, rather than sleeping until a recheck, and
/// a signal on an object that reuses the index wakes none of them.
fn stir_notes(h: &mut Held, gone: &mut Vec<Pid>) {
    let mut t = 0;
    while t < h.waits.via.len() {
        if let Some((_, n, obj)) = h.waits.via[t] {
            let same = match named(h, h.ipc.space_of(t as Pid), n) {
                Some(o) => o == obj,
                None => false,
            };
            if !same {
                h.waits.unlist(t as Pid);
                gone.push(t as Pid);
            }
        }
        t += 1;
    }
}

/// The threads a step that emptied slots released: those inside an
/// endpoint call it cancelled, and those waiting on a notification through
/// a slot it emptied (unlisted).
pub fn released(h: &mut Held) -> Vec<Pid> {
    let mut woken = super::outcome::stirred(h);
    stir_notes(h, &mut woken);
    woken
}
