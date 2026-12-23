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

//! The order in which code just written to memory reaches instruction fetch.
//!
//! Instruction fetch reads from the point of unification and data writes stop
//! in the data cache until cleaned to it (DDI 0487, Caches and memory
//! hierarchy). CTR_EL0 says which of the two steps a CPU does without: IDC the
//! clean, DIC the invalidate. The barriers stay in every case.

use crate::arch::cache_span::lines;

/// CTR_EL0.L1Ip of an instruction cache that finds a line by its physical
/// address, whichever virtual address names it.
const PIPT: u64 = 0b11;

/// The maintenance of a CPU, whose effect every CPU of the machine sees.
pub trait Maintain {
    /// DC CVAU
    fn clean(&mut self, line: u64);
    /// IC IVAU
    fn invalidate(&mut self, line: u64);
    /// IC IALLUIS
    fn invalidate_all(&mut self);
    /// DSB ISH
    fn complete(&mut self);
    /// ISB
    fn refetch(&mut self);
}

/// Make what was written at `[start, start + len)` what every CPU fetches,
/// under any address the same memory is mapped at.
pub fn sync(ctr: u64, start: u64, len: u64, cpu: &mut impl Maintain) {
    if ctr >> 28 & 1 == 0 {
        each(start, len, 4 << (ctr >> 16 & 0xf), |line| cpu.clean(line));
    }
    cpu.complete();
    if ctr >> 29 & 1 == 0 {
        // The address here is not the one it is fetched at, so by line only
        // where the cache does not index by address.
        if ctr >> 14 & 0b11 == PIPT {
            each(start, len, 4 << (ctr & 0xf), |line| cpu.invalidate(line));
        } else {
            cpu.invalidate_all();
        }
        cpu.complete();
    }
    cpu.refetch();
}

fn each(start: u64, len: u64, step: u64, act: impl FnMut(u64)) {
    if let Some((first, count)) = lines(start, len, step) {
        (0..count).map(|i| first + i * step).for_each(act);
    }
}
