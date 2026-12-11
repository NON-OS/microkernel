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

//! Which keep of a role drive a reader is on: a count that moves each
//! time a drive is kept for the role and each time one is dropped from it.
//! A walk that reads the same count before and after it, and finds the
//! the first sector of the disk still the kept header at the end, read one drive
//! throughout: neither swapped under it nor dropped and kept again.

use core::sync::atomic::{AtomicU64, Ordering};

use super::super::read::read_on;
use super::{drop_role, DRIVES, HEADERS};

static GENERATION: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// The count moves of the role: a drive was kept for it or dropped from it.
pub(super) fn bump(role: u8) {
    if let Some(g) = slot(role) {
        g.fetch_add(1, Ordering::AcqRel);
    }
}

/// The role count, or None for no role.
pub(crate) fn generation(role: u8) -> Option<u64> {
    slot(role).map(|g| g.load(Ordering::Acquire))
}

/// Whether the drive of the role is the one kept at `at`: the count has not
/// moved and the first sector of the disk is the kept header now, read without
/// the once-a-second pacing reads take. A disk that fails the read or no
/// longer matches is dropped, as a read would drop it.
pub(crate) fn still_kept(role: u8, at: u64) -> bool {
    if generation(role) != Some(at) {
        return false;
    }
    let Some((disk, _)) = DRIVES.lock().get(role) else { return false };
    let Some(header) = HEADERS.lock()[usize::from(role) - 1].clone() else { return false };
    let mut first = [0u8; 512];
    if read_on(disk, 0, &mut first).is_err() || first[..] != header[..512] {
        drop_role(role);
        return false;
    }
    generation(role) == Some(at)
}

fn slot(role: u8) -> Option<&'static AtomicU64> {
    match role {
        1 | 2 => Some(&GENERATION[usize::from(role) - 1]),
        _ => None,
    }
}
