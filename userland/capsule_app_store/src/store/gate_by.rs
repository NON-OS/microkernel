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

//! Who passed the catalogue and validation gates of a release, and the
//! words its rows and the headline use for them when that is not the
//! operator: the person who vouched for it here, or the chain.

use super::gate_words::VOUCHED;
use super::source::Source;

pub const CHAIN_PASSED: [(usize, &[u8]); 2] = [
    (0, b"Its registry row on chain is proven to hold it"),
    (3, b"Bonded machines reproduced it from its source"),
];

pub const CHAIN_FAILED: [(usize, &[u8]); 2] = [
    (0, b"No proven registry row on chain holds it yet"),
    (3, b"Bonded machines have not reproduced it yet"),
];

/// Who stands behind the two gates a catalogue key once held alone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Operator,
    ThisMachine,
    Chain,
}

impl By {
    /// Unless vouched for, a community listing passes gates 0 and 3 by the chain alone.
    pub fn of(listing_id: &[u8], vouched: bool) -> By {
        match (vouched, Source::of(listing_id)) {
            (true, _) => By::ThisMachine,
            (false, Source::Community) => By::Chain,
            (false, _) => By::Operator,
        }
    }
}

/// The sentence on a gate row. The bond row reads its code, so a bond not
/// read yet says so rather than reading as a failure. `vouched` is whether
/// the release shown names this machine as its validator.
/// The words of `gate` for a release `by` stands behind, if they differ
/// from the operator ones. Vouching passes gates; it says nothing of fails.
pub fn own(by: By, pass: bool, gate: usize) -> Option<&'static [u8]> {
    let table: &[(usize, &'static [u8])] = match (by, pass) {
        (By::ThisMachine, true) => &VOUCHED,
        (By::Chain, true) => &CHAIN_PASSED,
        (By::Chain, false) => &CHAIN_FAILED,
        (By::ThisMachine | By::Operator, _) => &[],
    };
    table.iter().find(|(g, _)| *g == gate).map(|(_, words)| *words)
}
