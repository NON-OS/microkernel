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

//! A port no exit in hand lets out waits while the directory is still coming.

use crate::directory::consensus::Entry;

use super::exit_circuit::LINES;
use super::exit_net::net;

#[test]
fn a_port_no_exit_in_hand_lets_out_waits_while_the_directory_is_not_whole() {
    let mut n = net(&LINES);
    n.circuit(0);
    let entry = Entry {
        rsa_identity: [9; 20],
        address: [192, 0, 2, 9],
        or_port: 9001,
        microdesc_digest: [9; 32],
        flags: Default::default(),
        weight: 1,
    };
    n.state.entries = std::vec![entry; 2];
    /* As dir_load leaves it: neither entry's microdescriptor is held, so
     * both are in the prefix the batches ask for. */
    n.state.missing = 2;
    n.state.dir.micro = 0;
    assert!(n.open(25, false) == Err("no circuit"), "a batch not yet asked may hold an exit");
    n.state.dir.micro = 1;
    assert!(n.open(25, false) == Err("no exit"), "every batch asked: said at once");
    n.state.refreshing = true;
    assert!(n.open(25, false) == Err("no circuit"), "a refresh may bring one");
    assert!(n.state.streams.is_empty());
}
