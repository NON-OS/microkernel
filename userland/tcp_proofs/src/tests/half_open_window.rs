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

//! The window of a half-open connection: it ends when its window does, a
//! finished handshake outlives it, and a repeated SYN keeps its one place.

use super::half_open::{at, finish, half_open, listen, syn_from, synack_to, ESTABLISHED, START_MS};
use crate::peer::{fresh, request, set_auto, state_of, Auto};
use crate::protocol::OP_ACCEPT;
use crate::server::tick::tick;
use crate::tcp::{HALF_OPEN_MAX, HALF_OPEN_MS};

#[test]
fn a_half_open_connection_ends_when_its_window_does() {
    let _g = fresh();
    set_auto(Auto { answer_synack: false, ..Auto::plain() });
    listen();
    at(START_MS);
    syn_from(4000);
    at(START_MS + HALF_OPEN_MS - 1);
    tick();
    assert_eq!(half_open(), vec![4000], "still inside its window");
    at(START_MS + HALF_OPEN_MS);
    tick();
    assert!(half_open().is_empty(), "the unfinished handshake ended");
}

#[test]
fn a_finished_handshake_outlives_the_window() {
    let _g = fresh();
    set_auto(Auto { answer_synack: false, ..Auto::plain() });
    let l = listen();
    at(START_MS);
    syn_from(5000);
    finish(5000, synack_to(5000));
    let (errno, body) = request(OP_ACCEPT, &l.to_le_bytes());
    assert_eq!(errno, 0);
    let c = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    at(START_MS + 4 * HALF_OPEN_MS);
    tick();
    assert_eq!(state_of(c), Some(ESTABLISHED), "the window applies to half-open entries only");
}

#[test]
fn a_repeated_syn_keeps_its_one_place() {
    let _g = fresh();
    set_auto(Auto { answer_synack: false, ..Auto::plain() });
    listen();
    for _ in 0..3 * HALF_OPEN_MAX {
        syn_from(6000);
    }
    assert_eq!(half_open(), vec![6000], "a retransmitted SYN answers again from the same entry");
}
