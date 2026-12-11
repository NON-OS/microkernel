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


//! A backlog held by half-open or silent connections gives way.

use smoltcp::iface::SocketHandle;
use smoltcp::socket::tcp::State;
use smoltcp::time::Duration;

use super::host::*;

#[test]
fn a_backlog_of_half_open_syns_gives_way_to_a_client_that_finishes() {
    let mut host = Host::<1>::listening();
    host.link.drop_to_port = Some(40001);
    let silent = host.client(40001);
    host.run(Duration::from_millis(500));
    assert_eq!(host.state(silent), State::SynSent, "it never heard the SYN-ACK");
    assert_eq!(host.listener_state(), State::Listen, "its half-open socket was queued");
    assert_eq!(host.accept(), None, "a half-open connection is not handed out");
    let a = host.client(40000);
    host.run(Duration::from_secs(1));
    assert_eq!(host.state(a), State::Established);
    let child = host.accept().expect("the half-open one gave way");
    assert_eq!(host.remote_port(child), Some(40000));
    // The SYN of the silent peer is sent again and taken again; it still keeps
    // no client that finishes out.
    host.run(Duration::from_secs(2));
    let b = host.client(40002);
    host.run(Duration::from_secs(1));
    assert_eq!(host.state(b), State::Established);
    let child = host.accept().expect("again the half-open one gave way");
    assert_eq!(host.remote_port(child), Some(40002));
}

#[test]
fn a_backlog_of_silent_connections_gives_way_to_a_client_that_speaks() {
    // NKA-2026-010: connections opened and left silent filled the backlog,
    // and every client after them was reset for as long as they lasted.
    let mut host = Host::<2>::listening();
    let silent: Vec<SocketHandle> = (0..3).map(|i| {
        let c = host.client(41000 + i);
        host.run(Duration::from_millis(300));
        c
    }).collect();
    let a = host.talker(40000);
    host.run(Duration::from_secs(1));
    assert_eq!(host.state(a), State::Established, "not reset");
    let mut accepted = Vec::new();
    while let Some(h) = host.accept() {
        accepted.push(host.remote_port(h));
        host.run(Duration::from_millis(200));
    }
    assert!(accepted.contains(&Some(40000)), "the talker is handed out: {accepted:?}");
    assert!(!accepted.contains(&Some(41000)), "the oldest silent one gave way: {accepted:?}");
    let _ = silent;
}
