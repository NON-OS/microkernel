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

//! The serial a session gets as it opens, from a counter that never repeats in
//! the life of net.nym.
//!
//! A pid is reused once its process ends, and a session id is only unique
//! within its owner, so neither can name what is held for a session: a later
//! holder of the same pid or id would find it. A serial is handed out once.

use core::sync::atomic::{AtomicU64, Ordering};

/// The next serial to hand out. Zero is never one.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// A serial no session has had before. Counted up once per session opened, a
/// u64 does not come back round in the life of a machine.
pub(super) fn next() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}
