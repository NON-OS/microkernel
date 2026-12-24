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

//! A socket whose transport no longer holds it is let go at its close: a
//! net.core that restarted or forgot its table answers that it holds no
//! such handle, and kept, the socket failed every close until its app
//! ended. A transport that did not answer may still hold it, and the
//! socket stays to be closed again (server/handlers/release_gone.rs).

use crate::release_gone::{let_go, NYM_NO_SESSION, TCP_NO_SOCKET, UDP_NO_PORT};

/// What `call_t` reads an unanswered call as (clients/envelope.rs).
const UNANSWERED: u16 = 15;

#[test]
fn a_transport_that_holds_nothing_by_that_name_lets_the_socket_go() {
    assert_eq!(let_go(Err(TCP_NO_SOCKET), TCP_NO_SOCKET), Ok(()));
    assert_eq!(let_go(Err(UDP_NO_PORT), UDP_NO_PORT), Ok(()));
    assert_eq!(let_go(Err(NYM_NO_SESSION), NYM_NO_SESSION), Ok(()));
}

#[test]
fn a_transport_that_did_not_answer_or_refused_otherwise_keeps_it() {
    assert_eq!(let_go(Err(UNANSWERED), TCP_NO_SOCKET), Err(UNANSWERED));
    assert_eq!(let_go(Err(4), TCP_NO_SOCKET), Err(4));
    assert_eq!(let_go(Err(TCP_NO_SOCKET), NYM_NO_SESSION), Err(TCP_NO_SOCKET));
    assert_eq!(let_go(Ok(()), TCP_NO_SOCKET), Ok(()));
}

#[test]
fn the_names_are_those_each_transport_answers() {
    let tcp = include_str!("../../capsule_net_core/src/protocol/tcp.rs");
    assert!(tcp.contains("pub const E_NO_SOCKET: u16 = 5;"));
    let udp = include_str!("../../capsule_net_core/src/protocol/udp.rs");
    assert!(udp.contains("pub const E_NO_SOCKET: u16 = 5;"));
    let split_tcp = include_str!("../../capsule_net_tcp/src/protocol/errno.rs");
    assert!(split_tcp.contains("pub const E_NO_SOCKET: u16 = 5;"));
    let split_udp = include_str!("../../capsule_net_udp/src/protocol/errno.rs");
    assert!(split_udp.contains("pub const E_NO_PORT: u16 = 5;"));
    let nym = include_str!("../../capsule_net_nym/src/protocol/errno.rs");
    assert!(nym.contains("pub const E_NO_SESSION: u16 = 8;"));
}
