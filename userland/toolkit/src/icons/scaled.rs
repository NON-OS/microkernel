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

//! Each icon of the shared set as it is drawn: its mask area-averaged to a
//! size and weighed by the tint's alpha, kept once worked out. A window draws
//! the same icons at the same size on every frame, and working out one meant
//! reading every texel of its 192 by 192 mask: about twenty icons a frame in
//! Files, most of the time a key took to reach the screen. The alpha kept is
//! the one the area average gives, so a kept icon blends to the same pixels.
//! The set is bounded by `BUDGET` and dropped whole when full; an icon the
//! heap has no room for is worked out each time, as before. Capsules are
//! single threaded, so the lock never contends.

use alloc::vec::Vec;

use spin::Mutex;

use super::id::IconId;

/// Bytes of alpha kept at most: some hundreds of icons at the sizes drawn.
pub const BUDGET: usize = 256 * 1024;

struct Kept {
    id: IconId,
    size: u32,
    tint_alpha: u8,
    alpha: Vec<u8>,
}

struct Set {
    kept: Vec<Kept>,
    bytes: usize,
}

static SET: Mutex<Set> = Mutex::new(Set { kept: Vec::new(), bytes: 0 });

/// The alpha of each pixel of `id` drawn `size` square under a tint of
/// `tint_alpha`, row by row, handed to `use_it`; worked out by `work` the
/// first time and kept. None when it could not be kept: the caller draws
/// without it.
pub fn with<R>(
    (id, size, tint_alpha): (IconId, u32, u8),
    work: impl FnOnce(&mut Vec<u8>),
    use_it: impl FnOnce(&[u8]) -> R,
) -> Option<R> {
    let mut set = SET.lock();
    if let Some(k) =
        set.kept.iter().find(|k| k.id == id && k.size == size && k.tint_alpha == tint_alpha)
    {
        return Some(use_it(&k.alpha));
    }
    let len = (size as usize).checked_mul(size as usize)?;
    if len > BUDGET {
        return None;
    }
    if set.bytes + len > BUDGET {
        set.kept.clear();
        set.bytes = 0;
    }
    let mut alpha = Vec::new();
    alpha.try_reserve_exact(len).ok()?;
    set.kept.try_reserve(1).ok()?;
    work(&mut alpha);
    if alpha.len() != len {
        return None;
    }
    let r = use_it(&alpha);
    set.bytes += len;
    set.kept.push(Kept { id, size, tint_alpha, alpha });
    Some(r)
}

/// Bytes of alpha kept now.
pub fn kept_bytes() -> usize {
    SET.lock().bytes
}
