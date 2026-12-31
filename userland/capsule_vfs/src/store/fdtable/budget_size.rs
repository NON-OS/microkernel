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

//! How much the clients' files may hold together on this machine.
//!
//! A quarter of its memory, never less than DATA_BYTES_MAX and never more
//! than DATA_BYTES_CEIL, so three quarters always stay with everything else.
//! The heap is bound with that budget and HEAP_BESIDE as its cap, which maps
//! only the floor of the heap (libc heap/growth.rs): pages are backed as
//! files and the server need them, never ahead, so a budget no file uses
//! holds no memory.

use core::sync::atomic::{AtomicUsize, Ordering};

pub(crate) use super::budget::DATA_BYTES_MAX;
use super::types::MAX_FILES;

/// The most the clients' files hold, on any machine.
pub const DATA_BYTES_CEIL: usize = 4 << 30;
/// The heap beside the budget: the staged packages (MAX_TOTAL_BYTES, 96 MiB),
/// the names, handles and journal, and the request buffers.
pub const HEAP_BESIDE: usize = 160 << 20;

/// The most names the store holds, on any machine: a walk of all of them
/// stays within what dirstat counts (DIRSTAT_MAX_NODES).
pub const NAMES_CEIL: usize = 32768;
/// The budget behind each name past the floor: a name for every 32 KiB.
pub const NAME_BYTES: usize = 32 << 10;

static LIMIT: AtomicUsize = AtomicUsize::new(DATA_BYTES_MAX);
static NAMES: AtomicUsize = AtomicUsize::new(MAX_FILES);

/// The most one growth of the heap maps on a machine of `total` bytes: a
/// 256th of its memory, a power of two from 4 to 64 MiB. Past it the heap
/// grows by that much, so what vfs holds stays within it of what it uses
/// (8 MiB at 2 GiB, 16 MiB at 4 GiB): 96 MiB mapped for some 90 used, where
/// steps doubling to 64 MiB mapped 128.
pub fn step_for_ram(total: u64) -> usize {
    let share = usize::try_from(total / 256).unwrap_or(usize::MAX).clamp(4 << 20, 64 << 20);
    1 << (usize::BITS - 1 - share.leading_zeros())
}

/// The budget for a machine with `total` bytes of memory.
pub fn for_ram(total: u64) -> usize {
    usize::try_from(total / 4).unwrap_or(usize::MAX).clamp(DATA_BYTES_MAX, DATA_BYTES_CEIL)
}

/// The names the store holds with a budget of `budget` bytes: one for each
/// NAME_BYTES, never fewer than MAX_FILES, the floor every machine has, and
/// never more than NAMES_CEIL. A build makes names by the thousand; the
/// smallest machine keeps the 8192 it had.
pub fn names_for(budget: usize) -> usize {
    (budget / NAME_BYTES).clamp(MAX_FILES, NAMES_CEIL)
}

/// The client budgets vfs may start on, largest first: the share of this
/// machine, `wanted`, then the floor and less, down to the least it serves
/// on, should even the floor of a heap that large not be made.
pub fn start_budgets(wanted: usize) -> [usize; 5] {
    [wanted.max(DATA_BYTES_MAX), DATA_BYTES_MAX, 96 << 20, 64 << 20, 32 << 20]
}

/// The first start budget whose heap (it and HEAP_BESIDE) `map` makes.
pub fn first_heap(wanted: usize, mut map: impl FnMut(usize) -> bool) -> Option<usize> {
    start_budgets(wanted).into_iter().find(|&b| map(b + HEAP_BESIDE))
}

/// The budget in force: DATA_BYTES_MAX until `set`.
pub fn limit() -> usize {
    LIMIT.load(Ordering::Relaxed)
}

/// The names in force: MAX_FILES until `set`.
pub fn names() -> usize {
    NAMES.load(Ordering::Relaxed)
}

/// Make `budget` the one in force, once a heap that holds it is mapped,
/// and the names it carries (names_for).
pub fn set(budget: usize) {
    LIMIT.store(budget, Ordering::Relaxed);
    NAMES.store(names_for(budget), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_growth_step_is_a_256th_of_memory_as_a_power_of_two() {
        let at = |g: u64| step_for_ram(g << 30) >> 20;
        assert_eq!([1, 2, 3, 4, 6, 8, 16, 64].map(at), [4, 8, 8, 16, 16, 32, 64, 64]);
    }

    #[test]
    fn the_names_follow_the_budget_within_their_bounds() {
        let at = |g: u64| names_for(for_ram(g << 30));
        assert_eq!([0, 1, 2, 3, 4, 8].map(at), [8192, 8192, 16384, 24576, 32768, 32768]);
    }

    #[test]
    fn the_budget_is_a_quarter_of_memory_within_its_bounds() {
        let at = |g: u64| for_ram(g << 30) >> 20;
        assert_eq!([0, 1, 2, 4, 8, 16, 32].map(at), [160, 256, 512, 1024, 2048, 4096, 4096]);
    }
}
