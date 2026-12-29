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

//! Which processes a refused mapping names as holding the memory: the
//! largest by bytes mapped, most first, ties by pid. Pure, so kernel_proofs
//! holds it.

extern crate alloc;

use alloc::vec::Vec;

/// The `n` largest of `owners` (pid, bytes), most first; none with no bytes.
pub(crate) fn largest(owners: &[(u32, u64)], n: usize) -> Vec<(u32, u64)> {
    let mut held: Vec<(u32, u64)> =
        owners.iter().copied().filter(|&(pid, b)| pid != 0 && b != 0).collect();
    held.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    held.truncate(n);
    held
}

/// Whole MiB of `bytes`, rounded up, so a holder of a page reads as one.
pub(crate) fn mib(bytes: u64) -> u64 {
    bytes.div_ceil(1 << 20)
}
