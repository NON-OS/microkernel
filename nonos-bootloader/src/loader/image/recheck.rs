// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Whether the kernel that is about to run is the file that was checked: the
//! file is hashed again with each loaded range read from where it will run.
//! Equal to the hash the signature covers, it is the signed code in place, and
//! the headers it was placed by. Pure, so the host proofs run this file.

/// One segment: where its bytes lie in the file, and in memory the bytes and
/// the rest up to its size, which the loader set to zero.
#[derive(Clone, Copy)]
pub struct Part<'a> {
    pub offset: usize,
    pub loaded: &'a [u8],
    pub rest: &'a [u8],
}

/// Whether `parts`, loaded from `file`, hold what `hash` was taken of. No part
/// at all, or two that share bytes of the file, is not a kernel this can
/// answer for.
pub fn is_what_was_checked(file: &[u8], parts: &[Part<'_>], hash: &[u8; 32]) -> bool {
    if parts.is_empty() || parts.iter().any(|p| p.rest.iter().any(|&b| b != 0)) {
        return false;
    }
    let mut hasher = blake3::Hasher::new();
    let mut at = 0;
    let mut left = parts.iter().filter(|p| !p.loaded.is_empty()).count();
    while left > 0 {
        let next = parts.iter().filter(|p| !p.loaded.is_empty() && p.offset >= at);
        let Some(part) = next.min_by_key(|p| p.offset) else { return false };
        let Some(before) = file.get(at..part.offset) else { return false };
        hasher.update(before);
        hasher.update(part.loaded);
        at = part.offset + part.loaded.len();
        left -= 1;
    }
    let Some(tail) = file.get(at..) else { return false };
    hasher.update(tail);
    hasher.finalize().as_bytes() == hash
}
