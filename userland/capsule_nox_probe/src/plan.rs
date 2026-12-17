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

//! What the probe reads: one view of each contract of the view table of
//! settle_proto, on the local chain, then the four views settle proves
//! from storage rather than eth_call. A view without arguments where the
//! contract has one; otherwise zero words, a record nobody wrote, which a
//! storage proof must show absent.

/// A contract of the table, the view read on it, and its argument words.
pub(crate) struct Probe {
    pub name: &'static str,
    pub view: u16,
    pub args: usize,
    /// The argument word that is one rather than zero (a kind), if any.
    pub one_at: Option<usize>,
}

const fn p(name: &'static str, view: u16, args: usize, one_at: Option<usize>) -> Probe {
    Probe { name, view, args, one_at }
}

/// Every contract settle_proto names, once, then the proven views.
pub(crate) const PROBES: [Probe; 14] = [
    p("token", 5, 0, None),
    p("settlement", 16, 0, None),
    p("escrow", 23, 0, None),
    p("bond", 33, 0, None),
    p("listing registry", 41, 0, None),
    p("proof anchor", 50, 3, Some(1)),
    p("tpm challenge", 88, 1, None),
    p("release registry", 91, 1, None),
    p("shield pool", 61, 0, None),
    p("amount policy", 74, 0, None),
    p("escrow order, proven", 20, 1, None),
    p("escrow credit, proven", 22, 1, None),
    p("listing row, proven", 40, 2, None),
    p("reproduced, proven", 90, 2, None),
];

impl Probe {
    /// The argument words of the read.
    pub(crate) fn words(&self) -> alloc::vec::Vec<[u8; 32]> {
        (0..self.args)
            .map(|i| {
                let mut w = [0u8; 32];
                if self.one_at == Some(i) {
                    w[31] = 1;
                }
                w
            })
            .collect()
    }
}
