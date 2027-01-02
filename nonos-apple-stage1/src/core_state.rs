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

//! What a secondary core reads of itself as it checks in (entry_wait.rs), and
//! which of the Apple ranges it finds other than the booting core does: on the
//! M4 and later one read-only range stays enforced on the secondary cores
//! alone (m1n1 e7183b6, kboot.c). Pure, so the proofs hold it.

/// The Apple ranges, each a lower bound, an upper bound and a control.
pub const RANGES: usize = 6;
pub type Ranges = [[u64; 3]; RANGES];
/// Said, CurrentEL, SCTLR_EL2, HCR_EL2, VMPIDR_EL2, the ranges, then SPRR
/// before and after it was turned off, and GXF.
pub const WORDS: usize = SPRR + 3;
const SPRR: usize = 5 + 3 * RANGES;
/// The first word of a core that took an exception, left by entry_fault.rs
/// with ESR, ELR and FAR after it.
pub const FAULTED: u64 = 2;

/// MPIDR_EL1 Aff3, Aff2, Aff1 and Aff0.
const AFFINITY: u64 = 0xff_00ff_ffff;
/// The place of VMPIDR_EL2.
const ID: usize = 4;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct CoreState(pub [u64; WORDS]);

impl CoreState {
    pub const UNSAID: Self = Self([0; WORDS]);

    /// Whether the core wrote all of it: the first word comes last.
    pub fn is_said(&self) -> bool {
        self.0[0] == 1
    }

    /// ESR, ELR and FAR of the exception that stopped the core.
    pub fn fault(&self) -> Option<[u64; 3]> {
        (self.0[0] == FAULTED).then(|| [self.0[1], self.0[2], self.0[3]])
    }

    pub fn level(&self) -> u64 {
        self.0[1] >> 2 & 3
    }

    /// SCTLR_EL2 and HCR_EL2.
    pub fn el2(&self) -> [u64; 2] {
        [self.0[2], self.0[3]]
    }

    /// VMPIDR_EL2, which EL1 reads as its id, when it does not name the core
    /// that checked in as `mpidr`.
    pub fn foreign_id(&self, mpidr: u64) -> Option<u64> {
        (self.0[ID] & AFFINITY != mpidr & AFFINITY).then_some(self.0[ID])
    }

    /// Whether this core reads all but its id as `other` does.
    pub fn is_like(&self, other: &Self) -> bool {
        self.0[..ID] == other.0[..ID] && self.0[ID + 1..] == other.0[ID + 1..]
    }

    /// SPRR before and after it was turned off, and GXF.
    pub fn sprr(&self) -> [u64; 3] {
        core::array::from_fn(|word| self.0[SPRR + word])
    }

    fn range(&self, i: usize) -> [u64; 3] {
        core::array::from_fn(|word| self.0[5 + 3 * i + word])
    }

    /// Each range this core reads otherwise than `boot`, by its place.
    pub fn other<'a>(&'a self, boot: &'a Ranges) -> impl Iterator<Item = (usize, [u64; 3])> + 'a {
        let read = (0..RANGES).map(|i| (i, self.range(i)));
        read.filter(|(i, range)| *range != boot[*i])
    }
}
