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
//! Which of the disk plan imports a direct read names, pure:
//! kernel_proofs::direct_pick. The reader names the file by its length,
//! which it pins with the digest of the file; the plan must hold exactly one
//! import of that length, since two would leave the sectors of the drive to a
//! guess, and the digests of the reader would refuse the wrong one only after
//! the drive had read it.

/// The one import of `bytes` bytes among the plan (first sector,
/// length) pairs; None with none, or more than one.
pub(crate) fn one_of_length(imports: &[(u64, u64)], bytes: u64) -> Option<(u64, u64)> {
    let mut fits = imports.iter().filter(|&&(_, b)| b == bytes);
    match (fits.next(), fits.next()) {
        (Some(&one), None) => Some(one),
        _ => None,
    }
}
