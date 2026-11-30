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

//! The demand-fault budget's books: how many pages each thread group has had
//! demand-filled, and the rule a fill must pass. No kernel types: kernel_proofs
//! mounts this file, and demand_cap.rs holds it under a lock.
//!
//! Stacks, heap and code are mapped eagerly, so a healthy capsule
//! demand-faults essentially nothing; sustained demand faulting is a stray
//! access or a runaway write loop. Capping the pages one capsule can have
//! filled turns that into the capsule's end instead of a machine-wide out of
//! memory, and bounds a deliberate attempt to exhaust frames.
//!
//! The budget is a thread group's, which its threads share. It was a pid's,
//! and every thread is its own pid, so a capsule had 16 MiB filled per thread
//! it started, and the pages a thread filled stayed mapped after it ended
//! (NKA-2026-052). Once the group's pages are spent, every further fill by
//! any of its threads is refused, so a new thread cannot start over.

/// Groups tracked at once. The process table has no fixed size, so this is
/// sized well above the groups a machine runs; past it, the overflow budget
/// below meters every untracked group together.
pub(crate) const MAX_TRACKED: usize = 512;
/// 16 MiB of demand-filled pages per thread group.
pub(crate) const MAX_DEMAND_PAGES: u64 = 4096;

#[derive(Clone, Copy)]
struct Counter {
    group: u32,
    pages: u64,
}

/// What a charge came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Charge {
    /// The page may be filled.
    Admitted,
    /// The group's budget is spent; `first` on the charge that found it so,
    /// for the one line the kernel prints.
    Spent { first: bool },
    /// The table is full of live groups and the shared overflow budget is
    /// spent; `first` as above.
    OverflowSpent { first: bool },
    /// No group: a user fault with no current process. Refused, since it
    /// has no budget to charge.
    NoGroup,
}

pub(crate) struct Book {
    counters: [Counter; MAX_TRACKED],
    /// Pages admitted for groups that found no free slot, since boot. Never
    /// reset: the pages it counted can still be mapped in groups that live
    /// on, so giving the count back when a slot frees let a capsule that can
    /// start processes fill without bound.
    overflow: u64,
}

impl Book {
    pub(crate) const fn new() -> Self {
        Self { counters: [Counter { group: 0, pages: 0 }; MAX_TRACKED], overflow: 0 }
    }

    /// Charge one demand-filled page to `group`. `live` says whether a group
    /// still has a thread in the process table; a slot whose group has none
    /// is free. Group 0, a fault with no process to charge, is refused.
    pub(crate) fn charge(&mut self, group: u32, live: impl Fn(u32) -> bool) -> Charge {
        if group == 0 {
            return Charge::NoGroup;
        }
        if let Some(c) = self.counters.iter_mut().find(|c| c.group == group) {
            if c.pages >= MAX_DEMAND_PAGES {
                let first = c.pages == MAX_DEMAND_PAGES;
                if first {
                    c.pages += 1;
                }
                return Charge::Spent { first };
            }
            c.pages += 1;
            return Charge::Admitted;
        }
        if let Some(c) = self.counters.iter_mut().find(|c| c.group == 0 || !live(c.group)) {
            *c = Counter { group, pages: 1 };
            return Charge::Admitted;
        }
        /*
         * Every slot holds a live group. Admitting freely here left the cap an
         * unmetered path around it: MAX_TRACKED groups that fault once each pin every
         * slot, and the next fills with no budget at all. A shared overflow
         * budget bounds every untracked group together by one group's pages.
         */
        if self.overflow >= MAX_DEMAND_PAGES {
            let first = self.overflow == MAX_DEMAND_PAGES;
            if first {
                self.overflow += 1;
            }
            return Charge::OverflowSpent { first };
        }
        self.overflow += 1;
        Charge::Admitted
    }
}
