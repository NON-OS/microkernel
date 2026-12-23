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
//! nothing has changed. Opening a process table, a thread joining one and
//! a thread listed on a notification get the same: every table they grow
//! by one pid or one waiter is reserved first, and the slots and links of
//! a new table, which Table::new allocates, are allocated once and freed
//! here first; without the room the step is not taken.

extern crate alloc;

use alloc::vec::Vec;

use super::ipc::ix;
use super::life::Held;
use super::links::Link;
use super::objects::OBJECTS;
use super::quota::limit_for;
use super::types::{Cap, Handle, Pid, SLOTS};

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

/// Room in every table kept by pid for pid `p`.
fn per_pid(h: &mut Held, p: Pid) -> bool {
    let n = p as usize + 1;
    one_more(&mut h.ipc.th, n)
        && one_more(&mut h.ipc.space, n)
        && one_more(&mut h.ipc.next, n)
        && one_more(&mut h.ipc.inbox, n)
        && one_more(&mut h.ipc.reply_to, n)
        && one_more(&mut h.waits.actor, n)
        && one_more(&mut h.waits.taken, n)
        && one_more(&mut h.waits.landed, n)
        && one_more(&mut h.waits.via, n)
        && one_more(&mut h.quota.count, n)
}

/// Whether a table of `capacity` slots could be allocated (and freed).
fn table_fits(capacity: usize) -> bool {
    let n = capacity.min(SLOTS);
    let (mut slots, mut links): (Vec<Option<Cap>>, Vec<Link>) = (Vec::new(), Vec::new());
    let mut leader: Vec<Pid> = Vec::new();
    slots.try_reserve_exact(n).is_ok()
        && links.try_reserve_exact(n).is_ok()
        && leader.try_reserve_exact(1).is_ok()
}

/// Whether `pid` can open a table of `capacity` slots (core::life::open)
/// without an allocation that could fail.
pub fn room_open(h: &mut Held, pid: Pid, capacity: usize) -> bool {
    let n = pid as usize + 1;
    one_more(&mut h.tables, n)
        && one_more(&mut h.owners, n)
        && one_more(&mut h.members, n)
        && per_pid(h, pid)
        && table_fits(capacity)
}

/// Whether thread `tid` can join the table at `group` (core::member::join).
pub fn room_join(h: &mut Held, group: Pid, tid: Pid) -> bool {
    let Some(m) = h.members.get_mut(group as usize) else { return true };
    let more = m.len() + 1;
    one_more(m, more) && per_pid(h, tid)
}

/// Whether thread `tid` of `group` can be listed on the notification at
/// its slot `n` (core::notice::wait).
pub fn room_wait(h: &mut Held, group: Pid, tid: Pid, n: Handle) -> bool {
    let Some(k) =
        h.tables.get(group as usize).and_then(|t| t.slots.get(n as usize)).copied().flatten()
    else {
        return true;
    };
    let i = ix(k.object);
    if !(one_more(&mut h.waits.note, i + 1) && per_pid(h, tid)) {
        return false;
    }
    if h.waits.note.len() <= i {
        h.waits.note.resize(i + 1, Vec::new());
    }
    let w = &mut h.waits.note[i];
    let more = w.len() + 1;
    one_more(w, more)
}

/// Whether a step that empties slots could list every thread it wakes
/// (core::notice::released): at most each thread inside a call and each
/// listed on a notification, allocated once and freed here first.
pub fn room_woken(h: &Held) -> bool {
    let mut woken: Vec<Pid> = Vec::new();
    woken.try_reserve_exact(h.waits.actor.len() + h.waits.via.len()).is_ok()
}
