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

//! The connection and port tables of net.core: a client reaches only what
//! it opened and holds at most half of either, and a rebuilt stack forgets
//! everything the old one held (core_table_end_tests: what an ended client
//! gives back).

use crate::core_tables::handles::Handles;
use crate::core_tables::ports::Ports;

/// net.core MAX_SOCKETS and MAX_UDP_SOCKETS, with a number for a handle.
type Conns = Handles<u32, 32>;
type Binds = Ports<u32, 16>;

const A: u32 = 60;
const B: u32 = 61;

#[test]
fn a_connection_answers_only_the_client_that_opened_it() {
    let mut t = Conns::new();
    let index = t.alloc(A, 900).expect("a free place");
    assert_ne!(index, 0, "0 is the null handle");
    assert_eq!(t.get(index, A), Some(900));
    assert_eq!(t.get(index, B), None, "B cannot reach A's connection");
    t.free(index, B);
    assert_eq!(t.get(index, A), Some(900), "nor free it");
    t.free(index, A);
    assert_eq!(t.get(index, A), None);
}

#[test]
fn a_port_answers_only_the_client_that_bound_it() {
    let mut t = Binds::new();
    assert!(t.insert(A, 5353, 7));
    assert_eq!(t.get(A, 5353), Some(7));
    assert_eq!(t.get(B, 5353), None, "B cannot reach A's port");
    t.remove(B, 5353);
    assert_eq!(t.get(A, 5353), Some(7), "nor unbind it");
}

/*
 * A rebuilt stack has a new socket set. Kept, the old handles named another
 * client socket in it, or a socket of the wrong kind, or none, and smoltcp
 * panics on the last two.
 */
#[test]
fn a_rebuilt_stack_forgets_every_connection() {
    let mut t = Conns::new();
    let mut held = Vec::new();
    while let Some(index) = t.alloc([A, B][held.len() & 1], 1) {
        held.push(index);
    }
    assert_eq!(held.len(), 32, "the table is full");
    t.forget_all();
    assert!(held.iter().all(|&i| t.get(i, A).is_none() && t.get(i, B).is_none()));
    assert!(t.alloc(A, 2).is_some(), "the places are free again");
}

/*
 * Every app reaches net.core through net.sockets, so two apps' connections
 * have one owner. After the table was forgotten, the old handle named the
 * connection that took its slot next: one app read and wrote another's
 * stream. A handle carries the era it was made in, and an old one names
 * nothing.
 */
#[test]
fn an_old_handle_names_no_connection_after_the_table_is_forgotten() {
    const SOCKETS: u32 = 70;
    let mut t = Conns::new();
    t.begin_era(9);
    let first_app = t.alloc(SOCKETS, 100).unwrap();
    t.forget_all();
    let second_app = t.alloc(SOCKETS, 200).unwrap();
    assert_eq!(first_app & 0xffff, second_app & 0xffff, "the same slot again");
    assert_eq!(t.get(first_app, SOCKETS), None, "the old handle reached the new stream");
    assert!(!t.is_passive(first_app, SOCKETS));
    t.free(first_app, SOCKETS);
    assert_eq!(t.get(second_app, SOCKETS), Some(200), "the old handle closed the new stream");
}

#[test]
fn a_restarted_net_core_refuses_the_handles_of_the_one_before() {
    let mut before = Conns::new();
    before.begin_era(0x1234);
    let held = before.alloc(A, 1).unwrap();
    let mut after = Conns::new();
    after.begin_era(0x4321);
    assert_eq!(after.alloc(A, 2).map(|h| h & 0xffff), Some(held & 0xffff));
    assert_eq!(after.get(held, A), None);
    after.begin_era(0);
    assert_eq!(after.era(), 1, "era 0 is never handed out");
}

/* Listener handles begin at 2^30 (listeners/table.rs); a connection handle
 * of any era stays below, or one would be taken for a listener. */
#[test]
fn a_connection_handle_of_any_era_stays_below_the_listeners() {
    for era in [0x3fff, 0x4000, 0xc000, 0xffff] {
        let mut t = Conns::new();
        t.begin_era(era);
        while let Some(h) = t.alloc([A, B][usize::from(t.held_by(A) >= 16)], 1) {
            assert!(h < 0x4000_0000, "era {era:#x} gave {h:#x}");
        }
    }
}

#[test]
fn a_rebuilt_stack_forgets_every_port() {
    let mut t = Binds::new();
    let mut port = 1000u16;
    while t.insert([A, B][usize::from(port & 1)], port, 1) {
        port += 1;
    }
    assert_eq!(port, 1016, "the table is full");
    t.forget_all();
    assert!((1000..1016).all(|p| t.get(A, p).is_none() && t.get(B, p).is_none()));
    assert!(t.insert(A, 1000, 2), "the places are free again");
}

// One client never holds every connection or port, checked when the tests build.
const _: () = assert!(Conns::PER_OWNER < 32);
const _: () = assert!(Binds::PER_OWNER < 16);

#[test]
fn a_client_stops_at_half_the_connections_and_another_still_connects() {
    let mut t = Conns::new();
    for _ in 0..Conns::PER_OWNER {
        assert!(t.alloc(A, 1).is_some());
    }
    assert_eq!(t.held_by(A), Conns::PER_OWNER);
    assert_eq!(t.alloc(A, 1), None, "past its half");
    assert!(t.alloc(B, 1).is_some(), "another client still connects");
}

#[test]
fn a_client_stops_at_half_the_ports_and_another_still_binds() {
    let mut t = Binds::new();
    for port in 0..Binds::PER_OWNER as u16 {
        assert!(t.insert(A, 2000 + port, 1));
    }
    assert_eq!(t.held_by(A), Binds::PER_OWNER);
    assert!(!t.insert(A, 3000, 1), "past its half");
    assert!(t.insert(B, 3000, 1), "another client still binds");
}
