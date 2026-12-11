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


//! Accepting: clients in order, early bytes, a full backlog, resets, close.

use smoltcp::socket::tcp::{Socket, State};
use smoltcp::time::Duration;

use super::host::*;

#[test]
fn clients_one_after_another_are_accepted_in_order_and_the_port_keeps_listening() {
    let mut host = Host::<4>::listening();
    let a = host.client(40000);
    host.run(Duration::from_millis(500));
    let b = host.client(40001);
    host.run(Duration::from_secs(1));
    assert_eq!(host.state(a), State::Established);
    assert_eq!(host.state(b), State::Established, "the second was not reset");
    assert_eq!(host.listener_state(), State::Listen);
    assert!(host.readable());
    let first = host.accept().unwrap();
    let second = host.accept().unwrap();
    assert!(!host.readable(), "nothing left to accept");
    assert_eq!(host.remote_port(first), Some(40000));
    assert_eq!(host.remote_port(second), Some(40001));
    assert_eq!(host.accept(), None);
}

#[test]
fn bytes_sent_before_the_accept_are_read_from_the_accepted_connection() {
    let mut host = Host::<4>::listening();
    let a = host.client(40000);
    host.run(Duration::from_millis(500));
    host.sockets.get_mut::<Socket>(a).send_slice(b"NSH1").unwrap();
    host.run(Duration::from_millis(500));
    let child = host.accept().unwrap();
    let mut buf = [0u8; 16];
    let n = host.sockets.get_mut::<Socket>(child).recv_slice(&mut buf).unwrap();
    assert_eq!(&buf[..n], b"NSH1");
    host.sockets.get_mut::<Socket>(child).send_slice(b"ok").unwrap();
    host.run(Duration::from_millis(500));
    let n = host.sockets.get_mut::<Socket>(a).recv_slice(&mut buf).unwrap();
    assert_eq!(&buf[..n], b"ok", "the reply reaches the client that sent");
}

#[test]
fn a_full_backlog_holds_one_on_the_listener_resets_the_next_and_frees_on_accept() {
    // Clients that speak keep their place; the silent ones of
    // a_backlog_of_silent_connections_gives_way_to_a_client_that_speaks do not.
    let mut host = Host::<1>::listening();
    let a = host.talker(40000);
    host.run(Duration::from_millis(500));
    let b = host.talker(40001);
    host.run(Duration::from_millis(500));
    let c = host.client(40002);
    host.run(Duration::from_secs(1));
    assert_eq!(host.state(a), State::Established);
    assert_eq!(host.state(b), State::Established, "held on the listening socket");
    assert_ne!(host.listener_state(), State::Listen);
    assert_eq!(host.state(c), State::Closed, "no socket listens, so the SYN was reset");
    let first = host.accept().unwrap();
    assert_eq!(host.remote_port(first), Some(40000));
    host.run(Duration::from_millis(200));
    assert_eq!(host.listener_state(), State::Listen, "room made, the port listens again");
    let second = host.accept().unwrap();
    assert_eq!(host.remote_port(second), Some(40001));
}

#[test]
fn a_connection_the_peer_resets_before_accept_leaves_the_queue_and_the_stack() {
    let mut host = Host::<4>::listening();
    let a = host.client(40000);
    host.run(Duration::from_millis(500));
    let before = host.sockets.iter().count();
    host.sockets.get_mut::<Socket>(a).abort();
    host.run(Duration::from_millis(500));
    assert_eq!(host.accept(), None);
    assert_eq!(host.sockets.iter().count(), before - 1, "its socket was removed");
    assert_eq!(host.listener_state(), State::Listen);
}

#[test]
fn closing_the_listener_gives_back_every_socket_it_held() {
    let mut host = Host::<4>::listening();
    host.client(40000);
    host.run(Duration::from_millis(500));
    let held = host.table.close(host.handle, OWNER).unwrap();
    assert_eq!(held.len(), 2, "the fresh listener and the queued connection");
    assert!(held.iter().all(|h| host.sockets.iter().any(|(x, _)| x == *h)));
}
