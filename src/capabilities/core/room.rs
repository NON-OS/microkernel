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

//! Room for one more object, made before core::make runs, so a make never
//! has to allocate where an allocation that fails would end the kernel.
//! Under the same lock as the make, every table a new object grows (its
//! generation, kind and use, its queue, its notification word, its maker,
//! the count of the process making it, the free list a sweep refills) is
//! given room for one more index with try_reserve; a sweep, which a make
//! runs when the pool or the quota of the process is spent, needs a
//! scratch table of one flag an index, and it is allocated once and freed
//! here first. When any of that fails the make is refused (ENOMEM) and
//! nothing has changed.

extern crate alloc;

use alloc::vec::Vec;

use super::life::Held;
use super::objects::OBJECTS;
use super::quota::limit_for;
use super::types::Pid;

/// Room for `v` to grow by one entry without a reallocation.
fn one_more<T>(v: &mut Vec<T>, to: usize) -> bool {
    to <= v.capacity() || v.try_reserve(to - v.len()).is_ok()
}

/// Whether `pid` may make one object now without core::make allocating:
/// false when the room could not be had.
pub fn room(h: &mut Held, pid: Pid) -> bool {
    let next = (h.objects.used.len() + 1).min(OBJECTS);
    let grown = one_more(&mut h.objects.gen, next)
        && one_more(&mut h.objects.kind, next)
        && one_more(&mut h.objects.used, next)
        && one_more(&mut h.objects.free, next)
        && one_more(&mut h.ipc.queues, next)
        && one_more(&mut h.notes.word, next)
        && one_more(&mut h.quota.maker, next)
        && one_more(&mut h.quota.count, pid as usize + 1);
    grown && (!sweeps(h, pid) || scratch(h.objects.used.len()))
}

/// Whether a make by `pid` sweeps first: its quota is spent, or no index
/// is free and the pool can take no new one.
fn sweeps(h: &Held, pid: Pid) -> bool {
    let limit = h.tables.get(pid as usize).map_or(0, |t| limit_for(t.mask));
    !h.quota.room(pid, limit) || (h.objects.free.is_empty() && h.objects.used.len() >= OBJECTS)
}

/// Whether a scratch table of `n` flags could be allocated (and freed).
fn scratch(n: usize) -> bool {
    let mut s: Vec<bool> = Vec::new();
    s.try_reserve_exact(n).is_ok()
}
