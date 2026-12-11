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

//! The share of the socket table one client may hold, and the sockets of
//! clients that ended without closing them (table_walk_tests: the same
//! bounds under random clients).

use crate::bounds::{PER_PID_MAX, TABLE_CAP};
use crate::fresh_table::fresh;
use crate::sockets::{Kind, SocketKey, SOCKETS};

fn fill(pid: u32, n: usize) -> Vec<SocketKey> {
    (0..n).map(|_| SOCKETS.open(pid, Kind::Mixnet).expect("a socket within the bounds")).collect()
}

// One client never holds the whole table, checked when the tests build.
const _: () = assert!(PER_PID_MAX < TABLE_CAP);

/*
 * One client could open every slot, and every other socket on the machine
 * was then refused until it closed them.
 */
#[test]
fn a_client_stops_at_its_share_and_others_still_open() {
    let _g = fresh();
    fill(10, PER_PID_MAX);
    assert!(SOCKETS.open(10, Kind::Stream).is_none(), "past its share");
    assert!(SOCKETS.open(11, Kind::Stream).is_some(), "another client still opens");
}

#[test]
fn a_closed_socket_gives_its_share_back() {
    let _g = fresh();
    let keys = fill(12, PER_PID_MAX);
    assert!(SOCKETS.open(12, Kind::Stream).is_none());
    assert!(SOCKETS.close(keys[0]));
    assert!(SOCKETS.open(12, Kind::Stream).is_some());
}

/*
 * A client that ended without closing kept its sockets for good: a client
 * crashing in a loop filled the table and every later socket was refused.
 */
#[test]
fn the_sockets_of_ended_clients_are_taken_out_and_their_slots_reused() {
    let _g = fresh();
    fill(20, PER_PID_MAX);
    fill(21, TABLE_CAP - PER_PID_MAX);
    assert!(SOCKETS.open(22, Kind::Stream).is_none(), "the table is full");
    let gone = SOCKETS.take_dead(|pid| pid != 20 && pid != 21);
    assert_eq!(gone.len(), TABLE_CAP);
    assert!(gone.iter().all(|s| s.key.pid == 20 || s.key.pid == 21));
    assert!(SOCKETS.open(22, Kind::Stream).is_some(), "the slots are free again");
}

#[test]
fn a_living_client_keeps_every_socket() {
    let _g = fresh();
    let mine = fill(30, 5);
    fill(31, 7);
    let gone = SOCKETS.take_dead(|pid| pid == 30);
    assert_eq!(gone.len(), 7);
    for k in mine {
        assert!(SOCKETS.with(k, |s| s.key.pid) == Some(30), "a living client's socket stays");
    }
}
