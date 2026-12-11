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

//! The kernel shelf of undelivered results (shelf.rs), under its own
//! lock, a leaf never taken with those of the core: the object of the slot is read
//! from the core first, then the shelf is taken.

mod shelf;

use spin::Mutex;

pub use shelf::Kept;
use shelf::Shelf;

use super::calls::Caller;
use super::core::rendezvous::Got;
use super::core::Handle;
use super::held::with;

static SHELF: Mutex<Shelf<Got>> = Mutex::new(Shelf::new());

/// The object `c` process holds at slot `n`, and its rights, if any.
fn object(c: &Caller, n: Handle) -> Option<(u64, u16)> {
    with(|h| {
        let t = h.tables.get(c.group as usize).filter(|_| h.owned(c.group, c.key))?;
        t.slots.get(n as usize).copied().flatten().map(|k| (k.object, k.rights))
    })
    .flatten()
}

/// Keep `kept`, taken through `n`, for `c` next call on `n`. When the
/// slot is empty by now there is nothing to hand it back through.
pub fn keep(c: Caller, n: Handle, kept: Kept<Got>) {
    if let Some((object, _)) = object(&c, n) {
        SHELF.lock().keep(c.key, c.tid, n, object, kept);
    }
}

/// What `c` kept through `n`, taken, if the slot still holds every right
/// in `need` (the right to receive, or to wait) on the same object.
pub fn take(c: Caller, n: Handle, need: u16) -> Option<Kept<Got>> {
    let now = object(&c, n);
    SHELF.lock().take(c.key, c.tid, n, now, need)
}

/// Thread `tid` ended.
pub fn forget(tid: u32) {
    SHELF.lock().forget(tid);
}
