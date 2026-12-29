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

//! A datagram BIND to a named address net.udp refuses because the chosen
//! network is not Direct (its E_REFUSED, net.core udp/route_gate.rs) is
//! relayed as E_ROUTE_REFUSED, EACCES to every runtime, and ends the search
//! for a free port at once. It was relayed as NO_TRANSPORT, which a runtime
//! reads on a BIND as a port in use, after asking net.core for every
//! candidate. A BIND to any address the route refuses is bound here alone
//! instead, and keeps loopback (loopback/dgram_rule.rs).

use std::sync::{Arc, Mutex};

use nonos_libc::{serial, set_responder};

use crate::bind_tests::{bind_as, bind_to, local};
use crate::clients::Failed;
use crate::fresh_table::fresh;
use crate::protocol::{E_NAME_REFUSED, E_NO_TRANSPORT, E_OK, E_ROUTE_REFUSED};
use crate::server::handlers::bind::datagram_try;
use crate::server::handlers::ephemeral::Try;
use crate::sockets::{Kind, SOCKETS};

/// net.udp answering every BIND with `errno`; counts the BINDs it was asked.
fn net_udp(errno: u16) -> Arc<Mutex<usize>> {
    let asked = Arc::new(Mutex::new(0));
    let keep = Arc::clone(&asked);
    set_responder(move |_ep, req| {
        *keep.lock().unwrap() += 1;
        let mut r = req[..20].to_vec();
        r[8..10].copy_from_slice(&errno.to_le_bytes());
        r[16..20].fill(0);
        r
    });
    asked
}

const NAMED: [u8; 4] = [10, 0, 2, 15];

#[test]
fn a_refused_ephemeral_bind_to_a_named_address_is_the_route_refusal_asked_once() {
    let _t = fresh();
    let _s = serial();
    let asked = net_udp(15);
    let key = SOCKETS.open(90, Kind::Datagram).unwrap();
    assert_eq!(bind_to(90, key.handle, NAMED, 0), E_ROUTE_REFUSED);
    assert_eq!(*asked.lock().unwrap(), 1, "no other port is asked for");
    assert_eq!(local(key), None, "nothing bound");
}

#[test]
fn a_refused_named_port_on_a_named_address_is_the_route_refusal_too() {
    let _t = fresh();
    let _s = serial();
    let _asked = net_udp(15);
    let key = SOCKETS.open(91, Kind::Datagram).unwrap();
    assert_eq!(bind_to(91, key.handle, NAMED, 4600), E_ROUTE_REFUSED);
    assert_eq!(local(key), None);
}

#[test]
fn a_refused_bind_to_any_address_is_bound_here_alone_asked_once() {
    let _t = fresh();
    let _s = serial();
    for port in [0, 4601] {
        let asked = net_udp(15);
        let key = SOCKETS.open(93, Kind::Datagram).unwrap();
        assert_eq!(bind_as(93, key.handle, port), E_OK, "port {port}");
        assert_eq!(*asked.lock().unwrap(), 1, "net.udp asked once, port {port}");
        assert!(local(key).is_some_and(|p| port == 0 || p == port), "port {port}");
        assert_eq!(SOCKETS.with(key, |s| s.here_only), Some(true), "here alone, port {port}");
    }
}

#[test]
fn a_port_in_use_is_still_no_transport() {
    let _t = fresh();
    let _s = serial();
    let _asked = net_udp(6);
    let key = SOCKETS.open(92, Kind::Datagram).unwrap();
    assert_eq!(bind_as(92, key.handle, 4600), E_NO_TRANSPORT);
}

#[test]
fn only_net_udp_saying_refused_is_the_route() {
    assert_eq!(datagram_try(Ok(())), Try::Taken);
    assert_eq!(datagram_try(Err(Failed::Status(15))), Try::Refused(E_ROUTE_REFUSED));
    // An unanswered call is not a refusal, though call_t reads it as 15.
    assert_eq!(datagram_try(Err(Failed::Unanswered)), Try::PassedOver);
    for other in [4, 5, 6, 16] {
        assert_eq!(datagram_try(Err(Failed::Status(other))), Try::PassedOver, "{other}");
    }
    assert_ne!(E_ROUTE_REFUSED, E_NO_TRANSPORT, "never a port in use");
    assert_eq!(E_ROUTE_REFUSED, E_NAME_REFUSED, "EACCES, as abi/services.toml gives 15");
}
