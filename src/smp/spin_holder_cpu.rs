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

//! Which CPU the holder of a lock runs on, told from the stack its frame is
//! on, pure: kernel_proofs::spin_watch.

use super::spin_watch::CHAIN_SPAN;

/// The CPU whose kernel stack the holder frame at `holder_sp` is on, of the
/// pairs (cpu, top of the kernel stack that CPU runs now); a top of 0 is not
/// known and is passed over. None when no CPU runs that stack now: the holder
/// was switched out with the lock held, or took it on a stack that is not
/// the stack of a process, such as that of an interrupt.
pub(crate) fn running_on(
    holder_sp: usize,
    tops: impl IntoIterator<Item = (usize, usize)>,
) -> Option<usize> {
    tops.into_iter()
        .find(|&(_, top)| {
            top != 0 && holder_sp < top && holder_sp >= top.saturating_sub(CHAIN_SPAN)
        })
        .map(|(cpu, _)| cpu)
}
