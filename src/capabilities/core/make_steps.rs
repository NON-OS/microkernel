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
//! The two pure steps of making an object, over plain state: an index
//! picked and charged, and the root capability put in its slot.

use super::create::create;
use super::ipc::{ix, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND, RIGHT_SIGNAL, RIGHT_WAIT};
use super::make::{MakeError, CLASS_IPC};
use super::objects::Objects;
use super::quota::Quota;
use super::types::{Handle, Pid, Table, KIND_ENDPOINT, KIND_NOTIFICATION};

/// The rights the root capability of an object carries, by kind; None for a
/// kind not made this way.
pub const fn rights_of(kind: u8) -> Option<u16> {
    match kind {
        KIND_ENDPOINT => Some(RIGHT_SEND | RIGHT_RECV | RIGHT_GRANT),
        KIND_NOTIFICATION => Some(RIGHT_SIGNAL | RIGHT_WAIT),
        _ => None,
    }
}

/// An object index for `pid` next object of `kind`, charged to `pid`:
/// refused when `pid` already holds `limit` live objects, or every index of
/// `kind` names a live object. Nothing is swept here.
pub fn pick(
    objects: &mut Objects,
    quota: &mut Quota,
    pid: Pid,
    kind: u8,
    limit: u32,
) -> Result<u64, MakeError> {
    if !quota.room(pid, limit) {
        return Err(MakeError::Quota);
    }
    match objects.take(kind) {
        Some(id) => {
            quota.charge(pid, ix(id));
            Ok(id)
        }
        None => Err(MakeError::Full),
    }
}

/// The root capability of the new object `id` of `kind`, every right of
/// its kind, in `pid` empty slot `dst`, through `create`.
pub fn root(
    tables: &mut [Table],
    clock: &mut u64,
    pid: Pid,
    dst: Handle,
    id: u64,
    kind: u8,
) -> Result<(), MakeError> {
    match rights_of(kind) {
        Some(rights) => match create(tables, clock, pid, dst, id, kind, CLASS_IPC, rights) {
            Ok(()) => Ok(()),
            Err(e) => Err(MakeError::Cap(e)),
        },
        None => Err(MakeError::NotMade),
    }
}
