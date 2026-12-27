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

//! Which path a mirror last said it does not have (http_reply.rs, absent),
//! so an install that could not fetch a pinned file says that the mirror
//! lacks it rather than that the download failed. One path is kept, by a
//! hash of it: an install asks one thing at a time, and a later answer of
//! any kind for the same path clears it.

use core::sync::atomic::{AtomicU64, Ordering};

static GONE: AtomicU64 = AtomicU64::new(0);

/// What a reply for `path` said: not there, or anything else.
pub fn answered(path: &str, reply: Option<&[u8]>) {
    let absent = reply.is_some_and(super::super::http_reply::absent);
    let key = key(path);
    match absent {
        true => GONE.store(key, Ordering::Relaxed),
        false => {
            let _ = GONE.compare_exchange(key, 0, Ordering::Relaxed, Ordering::Relaxed);
        }
    }
}

/// Whether the last answer for `path` was that it is not there.
pub fn was(path: &str) -> bool {
    GONE.load(Ordering::Relaxed) == key(path)
}

/// FNV-1a of `path`, never 0, which means none.
fn key(path: &str) -> u64 {
    let h = path
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    h.max(1)
}
