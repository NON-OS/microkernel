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

//! CONNECT's address check and its end when the peer never answers: no
//! address of 0.0.0.0 or port 0 is dialled, every SYN resent carries the
//! sequence number of the first, and the connection that timed out leaves
//! the table.

use crate::peer::{fresh, request, sent, set_auto, Auto, REMOTE, SYN};
use crate::protocol::{E_BAD_ADDR, E_TIMEOUT, OP_CONNECT};
use crate::state::TABLE;

fn dial(ip: [u8; 4], port: u16) -> u16 {
    request(OP_CONNECT, &[ip.to_vec(), port.to_le_bytes().to_vec()].concat()).0
}

#[test]
fn no_unspecified_address_or_port_zero_is_dialled() {
    let _g = fresh();
    assert_eq!(dial([0; 4], 80), E_BAD_ADDR);
    assert_eq!(dial(REMOTE, 0), E_BAD_ADDR);
    assert!(sent().is_empty());
}

#[test]
fn an_unanswered_connect_resends_one_syn_and_leaves_the_table() {
    let _g = fresh();
    set_auto(Auto { answer_syn: false, ..Auto::plain() });
    assert_eq!(dial(REMOTE, 80), E_TIMEOUT);
    let syns: Vec<u32> = sent().iter().filter(|s| s.flags & SYN != 0).map(|s| s.seq).collect();
    assert!(syns.len() > 1, "resent");
    assert!(syns.iter().all(|s| *s == syns[0]), "{syns:x?}");
    assert!(TABLE.lock().entries_mut().is_empty(), "timed out, gone");
}
