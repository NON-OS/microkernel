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

//! What each app built on this machine has been granted, by its ELF digest,
//! for this boot. Bounded: a table a caller could grow without end would be
//! a way to exhaust the kernel memory one request at a time.

use alloc::vec::Vec;

use spin::Mutex;

use crate::security::capsule_attest::MeasuredImage;

/// The most apps that hold grants at once.
const MAX_APPS: usize = 64;

static TABLE: Mutex<Vec<([u8; 32], u64)>> = Mutex::new(Vec::new());

/// What the app `image` is has been granted; 0 when nothing.
#[must_use]
pub fn granted(image: &MeasuredImage<'_>) -> u64 {
    granted_digest(image.digest())
}

/// What the app measured as `digest` has been granted, for an answer or a
/// grant that starts nothing; a start asks `granted` over its image.
pub fn granted_digest(digest: &[u8; 32]) -> u64 {
    TABLE.lock().iter().find(|(d, _)| d == digest).map_or(0, |(_, g)| *g)
}

/// Keep `bits` as the grants of the app; false when the table is full.
pub(super) fn keep(digest: [u8; 32], bits: u64) -> bool {
    let mut t = TABLE.lock();
    if let Some(entry) = t.iter_mut().find(|(d, _)| *d == digest) {
        entry.1 = bits;
        return true;
    }
    if t.len() >= MAX_APPS {
        return false;
    }
    t.push((digest, bits));
    true
}
