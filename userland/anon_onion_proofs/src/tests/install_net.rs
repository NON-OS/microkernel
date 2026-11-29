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

//! A manager in the middle of a refresh, and the consensus it is handed.

use crate::directory::consensus::protocols::Required;
use crate::directory::consensus::{Consensus, Entry};
use crate::directory::microdesc::Microdesc;
use crate::manager::Bootstrap;

use super::exit_circuit::LINES;
use super::exit_net::{net, Net, T0};

pub fn doc(n: &Net, valid_after: u64) -> Consensus {
    Consensus {
        valid_after,
        fresh_until: valid_after + 3600,
        valid_until: valid_after + 10_800,
        method: 38,
        required: Required::Met,
        weights: n.state.weights,
        entries: std::vec![Entry::default(); 4],
        signatures: std::vec::Vec::new(),
        srv_current: None,
        srv_previous: None,
        signed: (0, 0),
        verified_signatures: 9,
    }
}

/// A manager refreshing, with 3 entries, 1 microdescriptor and 1 missing.
pub fn refreshing() -> Net {
    let mut n = net(&LINES);
    (n.state.refreshing, n.state.bootstrap) = (true, Bootstrap::Anchored);
    n.state.entries = std::vec![Entry::default(); 3];
    n.state.micro = std::vec![([7; 32], Microdesc::default())];
    (n.state.missing, n.state.valid_after) = (1, T0);
    n
}
