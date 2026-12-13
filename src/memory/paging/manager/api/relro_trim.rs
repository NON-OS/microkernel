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

//! The RELRO span of an address space once part of it is unmapped, as a
//! pure rule (relro_in_asid.rs trims by it; kernel_proofs runs it).

/// What is left of `span` once [start, end) is unmapped. A cut over either
/// end trims it, a cut over all of it takes it away. A cut strictly inside
/// leaves it whole, as one span cannot hold two pieces: the pages of the
/// hole then stay refused write, which refuses more and never less.
pub(super) fn trimmed(span: (u64, u64), start: u64, end: u64) -> Option<(u64, u64)> {
    let (lo, hi) = span;
    if end <= lo || start >= hi {
        return Some(span);
    }
    match (start <= lo, end >= hi) {
        (true, true) => None,
        (true, false) => Some((end, hi)),
        (false, true) => Some((lo, start)),
        (false, false) => Some(span),
    }
}
