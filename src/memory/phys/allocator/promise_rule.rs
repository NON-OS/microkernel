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

//! The rule of a promise (ADR 0004, alloc page, item 2): frames set aside
//! for a load before it takes them one at a time, so a load and a claim
//! that reads the free count in a hold of its own (keeping.rs) never both
//! pass on the same frames. Loads run one at a time under the lock of the
//! loader today; the claim of a staged run is the other taker. Only checked
//! sums and differences: nothing subtracts `promised` from `free`, so no
//! wrap admits anything. Ordinary allocations ignore promises and may take
//! `free` below them: what holds is that no promise and no claim is
//! admitted unless `keep` frames stay free beyond every promise
//! outstanding then. Pure, so kernel_proofs holds it.

/// Whether `pages` more frames may be promised, or claimed, while
/// `promised` are promised and `free` are free, leaving `keep` beyond:
/// `promised + pages + keep <= free`, an overflow refusing.
pub(crate) fn admits(free: usize, promised: usize, pages: usize, keep: usize) -> bool {
    let need = promised.checked_add(pages).and_then(|sum| sum.checked_add(keep));
    need.is_some_and(|need| need <= free)
}

/// The promised count once a load took one frame of its promise; None
/// when it was already 0, a count broken somewhere.
pub(crate) fn after_take(promised: usize) -> Option<usize> {
    promised.checked_sub(1)
}

/// The promised count once a load gave back the `left` frames of its
/// promise it did not take; None when the count was below them. A load
/// gives back only what it was promised, so None is a broken count.
pub(crate) fn after_give_back(promised: usize, left: usize) -> Option<usize> {
    promised.checked_sub(left)
}
