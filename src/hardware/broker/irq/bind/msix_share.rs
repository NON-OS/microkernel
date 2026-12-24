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

//! How the MSI-X entries a bind asks for share the broker vectors one claim
//! is given, pure: at most `MSIX_CLAIM_MAX` vectors, entry `i` pointed at
//! the vector `i` modulo that count from the first of the run, as MSI-X
//! lets entries share a message, and the grant of each vector answering for
//! every entry that shares it.

/// The most broker vectors one claim is given.
pub(crate) const MSIX_CLAIM_MAX: usize = 16;

/// The vectors a bind asking for `asked` entries is given.
pub(crate) const fn granted(asked: usize) -> usize {
    if asked < MSIX_CLAIM_MAX {
        asked
    } else {
        MSIX_CLAIM_MAX
    }
}

/// The vector, counted from the first of the run, that `entry` is pointed
/// at when the run was given `granted` vectors.
pub(crate) const fn vector_for(entry: usize, granted: usize) -> usize {
    entry % granted
}

/// The table entries the grant of `device_vector` answers for, inside a
/// table of `table_size` entries and the `most` entries a bind programs:
/// its own and each that shares its vector.
pub(crate) fn entries_of(
    device_vector: u16,
    table_size: u16,
    most: usize,
) -> impl Iterator<Item = u16> {
    let end = usize::from(table_size).min(most);
    (usize::from(device_vector)..end).step_by(MSIX_CLAIM_MAX).map(|e| e as u16)
}
