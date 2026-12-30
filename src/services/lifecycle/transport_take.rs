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

//! A transport lock taken with its row (transport_lock.rs HOLDERS): every
//! take names its taker in the row a contender reads, so a contender asks
//! about the caller that holds the lock and not the one before it. Pure, so
//! it is checked on the host.

/// `take` the lock; taken, the row of `key` names `me`.
pub(crate) fn take_noted<G>(
    rows: &mut alloc::vec::Vec<(usize, u32)>,
    key: usize,
    me: u32,
    take: impl FnOnce() -> Option<G>,
) -> Option<G> {
    let guard = take()?;
    match rows.iter_mut().find(|h| h.0 == key) {
        Some(h) => h.1 = me,
        None => rows.push((key, me)),
    }
    Some(guard)
}
