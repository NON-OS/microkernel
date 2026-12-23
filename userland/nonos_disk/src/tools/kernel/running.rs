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

//! The kernel file against the measurement the loader took of the running
//! kernel, as `MkAttestStatus` gives it. Equal hashes mean the bytes hashed
//! here are the bytes the loader hashed, whose roots checked every bundle
//! the copy reads; any other answer gives the target no tools partition.

use super::footer::regions;

/// True when `file` carries a footer the loader takes, with its proof, and
/// the kernel span it names hashes to `measured`. A file with no footer is
/// refused, though the loader would hash it whole: no release kernel is
/// such a file, and a region needs one. The zero measurement a loader that
/// wrote none leaves is refused too, since no span hashes to it.
pub fn is_running_kernel(file: &[u8], measured: &[u8; 32]) -> bool {
    spans(file).is_some_and(|(kernel, _)| blake3::hash(kernel).as_bytes() == measured)
}

/// The kernel span and the proof span. The proof is the boot slot of the
/// kernel, checked by the loader; the identity is the kernel span alone.
fn spans(file: &[u8]) -> Option<(&[u8], &[u8])> {
    regions(file).map(|r| (r.kernel, r.proof))
}
