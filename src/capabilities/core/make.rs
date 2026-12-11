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

use super::create::{create, lands};
use super::ipc::{ix, Queue, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND, RIGHT_SIGNAL, RIGHT_WAIT};
use super::life::Held;
use super::objects::sweep;
use super::quota::limit_for;
use super::types::{CapError, Handle, Pid, KIND_ENDPOINT, KIND_NOTIFICATION};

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
/// The calling thread is running, as `Step.create` asks.
pub fn make(h: &mut Held, pid: Pid, key: usize, kind: u8, dst: Handle) -> Result<u64, MakeError> {
    if !h.owned(pid, key) {
        return Err(MakeError::Cap(CapError::NoCaller));
    }
    let rights = match kind {
        KIND_ENDPOINT => RIGHT_SEND | RIGHT_RECV | RIGHT_GRANT,
        KIND_NOTIFICATION => RIGHT_SIGNAL | RIGHT_WAIT,
        _ => return Err(MakeError::NotMade),
    };
    lands(&h.tables, pid, dst, CLASS_IPC).map_err(MakeError::Cap)?;
    if h.clock == u64::MAX {
        return Err(MakeError::Cap(CapError::ClockExhausted));
    }
    // Over its limit, what no capability names any more is freed first: a
    // process restarted at the same pid is not held to its old objects.
    let limit = limit_for(h.tables[pid as usize].mask);
    if !h.quota.room(pid, limit) {
        sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
        if !h.quota.room(pid, limit) {
            return Err(MakeError::Quota);
        }
    }
    let id = match h.objects.take(kind) {
        Some(id) => id,
        None => {
            sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
            h.objects.take(kind).ok_or(MakeError::Full)?
        }
    };
    let i = ix(id);
    h.quota.charge(pid, i);
    if h.ipc.queues.len() <= i {
        h.ipc.queues.resize(i + 1, Queue { head: None, tail: None });
    }
    if h.notes.word.len() <= i {
        h.notes.word.resize(i + 1, 0);
    }
    match create(&mut h.tables, &mut h.clock, pid, dst, id, kind, CLASS_IPC, rights) {
        Ok(()) => Ok(id),
        Err(e) => {
            h.objects.give_back(id);
            h.quota.release(i);
            Err(MakeError::Cap(e))
        }
    }
}
