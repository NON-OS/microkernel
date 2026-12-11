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

//! The kernel as a test has it: families by generation, what each recorded
//! and under which kind, who holds Network, and the argv it set.

extern crate std;

use alloc::vec::Vec;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use crate::{Facts, LOCAL};

/// The kernel as a test has it: the live family of each pid by generation, what
/// each family recorded, who holds Network, and the argv it set.
#[derive(Default)]
pub(super) struct Kernel {
    pub(super) generation: RefCell<BTreeMap<u32, u64>>,
    /// The measurements of each family, with the kinds that verified them.
    pub(super) measured: RefCell<BTreeMap<(u64, [u8; 32]), u8>>,
    pub(super) network: BTreeSet<u32>,
    pub(super) argv: Option<Vec<u8>>,
    /// When set, every generation asked for is a new one: a family that
    /// ends and is replaced between two asks.
    pub(super) churn: Cell<bool>,
}

impl Facts for Kernel {
    fn holds_network(&self, pid: u32) -> bool {
        self.network.contains(&pid)
    }
    fn holds(&self, pid: u32, m: &[u8; 32], kinds: u8) -> bool {
        // The family whose measurements are asked about, as it was when its
        // generation was last given: the record of a family does not churn.
        let g = self.generation.borrow().get(&pid).copied().unwrap_or(0);
        let g = if self.churn.get() { g.saturating_sub(1) } else { g };
        g != 0 && self.measured.borrow().get(&(g, *m)).is_some_and(|k| k & kinds != 0)
    }
    fn generation(&self, pid: u32) -> u64 {
        let mut gens = self.generation.borrow_mut();
        let g = gens.get(&pid).copied().unwrap_or(0);
        if self.churn.get() && g != 0 {
            gens.insert(pid, g + 1);
        }
        g
    }
    fn argv(&self, _pid: u32) -> Option<Vec<u8>> {
        self.argv.clone()
    }
}

impl Kernel {
    /// `pid` family is now generation `g`, which recorded `measured` under
    /// local trailers, as an install on this machine leaves them.
    pub(super) fn family(&self, pid: u32, g: u64, measured: &[[u8; 32]]) {
        let local: Vec<([u8; 32], u8)> = measured.iter().map(|m| (*m, LOCAL)).collect();
        self.family_by(pid, g, &local);
    }

    /// `pid` family is now generation `g`, which recorded each measurement
    /// under the kind beside it, as the kernel keeps them (seal/kind.rs).
    pub(super) fn family_by(&self, pid: u32, g: u64, measured: &[([u8; 32], u8)]) {
        self.generation.borrow_mut().insert(pid, g);
        measured.iter().for_each(|(m, kind)| {
            *self.measured.borrow_mut().entry((g, *m)).or_insert(0) |= kind;
        });
    }
}
