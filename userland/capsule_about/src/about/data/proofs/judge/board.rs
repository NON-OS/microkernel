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

//! The whole board from one sample.

use alloc::vec;
use alloc::vec::Vec;

use super::facts::{Facts, Keys, Record, Tree};
use super::programs::Row;
use super::signed::Signed;
use super::step::{Item, Step};
use super::verdict::{verdict, Verdict};
use super::{chain, document, machine, programs};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub verdict: Verdict,
    /// Whose keys signed the kernel: the pages say where to compare it.
    pub keys: Keys,
    /// Loader to programs, in `CHAIN` order.
    pub chain: Vec<Step>,
    /// The document first, then the facts about this machine.
    pub facts: Vec<Step>,
    pub programs: Vec<Row>,
}

/// `pcr9` gives the value the loader leaves in register 9 for a kernel it
/// admitted; it hashes, so it is handed in and the rules stay plain.
pub fn board(f: &Facts, signed: &Signed, pcr9: impl Fn(&Record, &Tree) -> [u8; 32]) -> Board {
    let kernel = chain::kernel(f, signed, pcr9);
    let proven = kernel.proven();
    let tree = f.trees.and_then(|t| t.capsule).filter(|t| t.root != [0; 32]);
    let chain = vec![
        chain::loader(f).backed(proven),
        chain::signature(f),
        chain::rollback(f).backed(proven),
        chain::proof(f),
        kernel,
        programs::step(f.programs.as_ref(), tree.as_ref(), proven, f.keys()),
    ];
    let rows = f.programs.as_ref().map_or_else(Vec::new, |p| programs::rows(p, proven, f.keys()));
    let facts = vec![
        document::step(f, signed).backed(proven),
        machine::route(f, &rows),
        machine::memory(f, signed, proven),
        machine::kept(f),
        machine::authority(f, proven),
    ];
    Board {
        verdict: verdict(&chain, &facts[0], &facts[1..], f.keys()),
        keys: f.keys(),
        chain,
        facts,
        programs: rows,
    }
}

impl Board {
    pub fn steps(&self) -> impl Iterator<Item = &Step> {
        self.chain.iter().chain(self.facts.iter())
    }

    pub fn step(&self, item: Item) -> Option<&Step> {
        self.steps().find(|s| s.item == item)
    }
}
