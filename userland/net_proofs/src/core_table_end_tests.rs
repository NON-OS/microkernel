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

//! net.core gives back what a client held once it ends: its connections
//! and its ports, while a living client keeps everything it opened.

use crate::core_tables::handles::Handles;
use crate::core_tables::ports::Ports;

/// The MAX_SOCKETS and MAX_UDP_SOCKETS of net.core, with a number for a handle.
type Conns = Handles<u32, 32>;
type Binds = Ports<u32, 16>;

const A: u32 = 60;
const B: u32 = 61;
const C: u32 = 62;

/*
 * Only the client can close its connection or unbind its port, so one that
 * ended held them for good: two such clients, and no program could connect
 * through net.core again.
 */
#[test]
fn an_ended_client_s_connections_are_taken_out_and_a_living_one_s_kept() {
    let mut t = Conns::new();
    let per = Conns::PER_OWNER as u32;
    let a: Vec<u32> = (0..per).filter_map(|h| t.alloc(A, 100 + h)).collect();
    let b: Vec<u32> = (0..per).filter_map(|h| t.alloc(B, 200 + h)).collect();
    assert_eq!(a.len() + b.len(), 32);
    assert_eq!(t.alloc(C, 1), None, "the table is full");
    let mut gone = t.take_ended(|pid| pid != A);
    gone.sort_unstable();
    assert_eq!(gone, (100..100 + per).collect::<Vec<_>>(), "the sockets of A, for release");
    assert!(a.iter().all(|&i| t.get(i, A).is_none()), "the places of A are free");
    assert!(b.iter().all(|&i| t.get(i, B).is_some()), "the places of B stay");
    assert!(t.alloc(C, 1).is_some(), "a new client is served");
    assert!(t.take_ended(|_| true).is_empty(), "nobody ended, nothing taken");
}

#[test]
fn an_ended_client_s_ports_are_taken_out_and_a_living_one_s_kept() {
    let mut t = Binds::new();
    assert!(t.insert(A, 123, 7));
    assert!(t.insert(B, 5353, 8));
    assert_eq!(t.take_ended(|pid| pid != A), vec![7], "the socket of A, for unbinding");
    assert_eq!(t.get(A, 123), None);
    assert_eq!(t.get(B, 5353), Some(8), "the port of B stays bound");
    assert!(t.take_ended(|_| true).is_empty());
}

/// What `udp_ports::take_all` asks of the table once the route is not
/// Direct: every port of every living client, and none left bound.
#[test]
fn every_port_is_taken_out_when_no_owner_counts() {
    let mut t = Binds::new();
    assert!(t.insert(A, 123, 7));
    assert!(t.insert(B, 5353, 8));
    let mut gone = t.take_ended(|_| false);
    gone.sort_unstable();
    assert_eq!(gone, vec![7, 8]);
    assert!(!t.holds(123) && !t.holds(5353), "no port stays bound");
}
