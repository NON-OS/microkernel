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
//! Making an endpoint or a notification for a process: a fresh id from
//! `core::objects`, its queue or word, and the root capability through
//! `core::create`.

use super::create::lands;
use super::ipc::{ix, Queue};
use super::life::Held;
pub use super::make_steps::{pick, rights_of, root};
use super::quota::limit_for;
use super::sweep::sweep;
use super::types::{CapError, Handle, Pid};

/// The capability class endpoints and notifications are made under: IPC
/// (`abi/caps.toml`, bit 3). A process whose class mask lacks it makes none.
pub const CLASS_IPC: u8 = 3;

/// Why nothing was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeError {
    /// The slot or the table refused the capability.
    Cap(CapError),
    /// Not a kind made this way.
    NotMade,
    /// Every object index names a live object.
    Full,
    /// The process has made as many live objects as it may (core::quota).
    Quota,
}

/// Make an object of `kind` for the process `key` at `pid`, its root
/// capability with every right of the kind in slot `dst`. Returns the id.
/// The calling thread is running, as `Step.create` asks. Over its limit or
/// out of indices, what no capability names any more is freed first (a
/// process restarted at the same pid is not held to its old objects), and
/// the pick is tried once more.
pub fn make(h: &mut Held, pid: Pid, key: usize, kind: u8, dst: Handle) -> Result<u64, MakeError> {
    if !h.owned(pid, key) {
        return Err(MakeError::Cap(CapError::NoCaller));
    }
    if rights_of(kind).is_none() {
        return Err(MakeError::NotMade);
    }
    if let Err(e) = lands(&h.tables, pid, dst, CLASS_IPC) {
        return Err(MakeError::Cap(e));
    }
    if h.clock == u64::MAX {
        return Err(MakeError::Cap(CapError::ClockExhausted));
    }
    let limit = limit_for(h.tables[pid as usize].mask);
    let id = match pick(&mut h.objects, &mut h.quota, pid, kind, limit) {
        Ok(id) => id,
        Err(_) => {
            sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
            match pick(&mut h.objects, &mut h.quota, pid, kind, limit) {
                Ok(id) => id,
                Err(e) => return Err(e),
            }
        }
    };
    place(h, pid, dst, id, kind)
}

/// Put the new object `id` of `kind` in place: room for its queue and
/// notification word, and its root capability in `pid` slot `dst`. On a
/// refused root the object and its charge are given back.
fn place(h: &mut Held, pid: Pid, dst: Handle, id: u64, kind: u8) -> Result<u64, MakeError> {
    let i = ix(id);
    if h.ipc.queues.len() <= i {
        h.ipc.queues.resize(i + 1, Queue { head: None, tail: None });
    }
    if h.notes.word.len() <= i {
        h.notes.word.resize(i + 1, 0);
    }
    match root(&mut h.tables, &mut h.clock, pid, dst, id, kind) {
        Ok(()) => Ok(id),
        Err(e) => {
            h.objects.give_back(id);
            h.quota.release(i);
            Err(e)
        }
    }
}
