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

//! Loopback datagrams stay within a run (capsule_net_sockets
//! loopback/dgram_rule.rs): a run binds 127.0.0.0/8 here alone, on ports of
//! its own, takes datagrams of no other run, and sends from such a socket to
//! no other machine. Each test below is an attack on one of those rules.

use std::sync::{Arc, Mutex};

use nonos_libc::{serial, set_responder, take_sent};

use crate::bind_tests::{bind_to, local};
use crate::fresh_table::fresh;
use crate::loopback::dgram::{bound_to, deliver, take, waiting};
use crate::loopback::dgram_rule::{bind_at, here_when_refused, send_way, takes, BindAt, SendWay};
use crate::loopback::is_loopback;
use crate::protocol::{E_NO_TRANSPORT, E_OK};
use crate::server::handlers::bind::here_port;
use crate::sockets::{Kind, SocketKey, SOCKETS};

const SEND: &str = include_str!("../../capsule_net_sockets/src/server/handlers/send.rs");
const RECV: &str = include_str!("../../capsule_net_sockets/src/server/handlers/recv.rs");
const RELEASE: &str = include_str!("../../capsule_net_sockets/src/server/handlers/release.rs");
const BELOW: &str = include_str!("../../capsule_net_sockets/src/watch/serve_below.rs");
const CONNECT: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle.rs");
const SOCKET: &str = include_str!("../../capsule_net_sockets/src/server/handlers/socket.rs");
const SETOPT: &str = include_str!("../../capsule_net_sockets/src/server/handlers/setsockopt.rs");

const LO: [u8; 4] = [127, 0, 0, 1];

/// Every call to another service, kept; a bind here alone makes none.
fn calls() -> Arc<Mutex<Vec<Vec<u8>>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&seen);
    set_responder(move |_, req| {
        keep.lock().unwrap().push(req.to_vec());
        Vec::new()
    });
    seen
}

/// A datagram socket of `run` bound to 127.0.0.1:`port` through BIND.
fn bound_here(run: u32, port: u16) -> SocketKey {
    let key = SOCKETS.open(run, Kind::Datagram).unwrap();
    assert_eq!(bind_to(run, key.handle, LO, port), E_OK, "run {run} port {port}");
    key
}

#[test]
fn a_bind_to_loopback_is_served_here_and_asks_no_service() {
    let _t = fresh();
    let _s = serial();
    let seen = calls();
    let _ = take_sent();
    let key = bound_here(130, 5000);
    assert_eq!(local(key), Some(5000));
    assert_eq!(SOCKETS.with(key, |s| s.here_only), Some(true));
    let any = SOCKETS.open(130, Kind::Datagram).unwrap();
    assert_eq!(bind_to(130, any.handle, [127, 1, 2, 3], 0), E_OK, "port 0 on 127.1.2.3");
    assert!(local(any).is_some_and(|p| p >= 49152));
    assert!(seen.lock().unwrap().is_empty(), "net.udp was not asked");
    assert!(take_sent().is_empty());
}

#[test]
fn each_run_has_its_own_loopback_ports() {
    let _t = fresh();
    let _s = serial();
    let _seen = calls();
    let a = bound_here(131, 5001);
    let b = bound_here(132, 5001);
    let again = SOCKETS.open(131, Kind::Datagram).unwrap();
    assert_eq!(bind_to(131, again.handle, LO, 5001), E_NO_TRANSPORT, "in use within the run");
    assert_eq!(here_port(131, 5001), None);
    assert_eq!(here_port(133, 5001), Some(5001), "free for a run that holds none");
    assert_eq!(bound_to(131, 5001), Some(a));
    assert_eq!(bound_to(132, 5001), Some(b));
}

#[test]
fn a_datagram_reaches_its_own_run_alone() {
    let _t = fresh();
    let _s = serial();
    let _seen = calls();
    let a = bound_here(134, 5002);
    let b = bound_here(135, 5002);
    assert!(deliver(135, 6000, 5002, b"b"));
    assert!(!waiting(a), "run 134 took the datagram of run 135");
    assert!(waiting(b));
    let mut out = [0u8; 16];
    assert_eq!(take(b, &mut out), Some(7));
    assert_eq!(&out[..7], &[127, 0, 0, 1, 0x70, 0x17, b'b']);
}

#[test]
fn a_port_of_another_run_answers_as_a_port_nobody_holds() {
    let _t = fresh();
    let _s = serial();
    let seen = calls();
    let theirs = bound_here(136, 5003);
    // The guess of run 137 at the port of run 136, and at a free port:
    // dropped both, with no call, as UDP drops a datagram nobody takes.
    assert!(!deliver(137, 6001, 5003, b"guess"));
    assert!(!deliver(137, 6001, 5004, b"guess"));
    assert!(!waiting(theirs));
    assert!(seen.lock().unwrap().is_empty());
    // SEND answers E_OK whatever deliver came to, so the reply says nothing.
    let arm = SEND.find("SendWay::Here => {").expect("the loopback arm");
    let rest = &SEND[arm..];
    let ok = rest.find("E_OK").expect("its answer");
    assert!(rest[..ok].contains("deliver(sock.key.pid, l.port, r.port, payload);"));
    assert!(!rest[..ok].contains("if "), "the answer does not hang on the delivery");
}

#[test]
fn only_the_same_run_takes() {
    assert!(takes(7, 7));
    for (a, b) in [(7, 8), (8, 7), (0, 7), (7, 0), (u32::MAX, 7)] {
        assert!(!takes(a, b), "{a} took from {b}");
    }
    // Delivery asks it of the socket owner, the run of its key.
    let dgram = include_str!("../../capsule_net_sockets/src/loopback/dgram.rs");
    assert!(dgram.contains("takes(owner, s.key.pid)"));
    assert!(dgram.contains("let Some(key) = bound_to(sender, to) else { return false };"));
}

#[test]
fn every_loopback_alias_is_loopback_and_no_other_address_is() {
    for ip in [[127, 0, 0, 1], [127, 255, 255, 255], [127, 1, 0, 0], [127, 0, 0, 0]] {
        assert!(is_loopback(ip), "{ip:?}");
        assert_eq!(bind_at(ip), BindAt::Here, "{ip:?}");
        assert_eq!(send_way(true, ip), SendWay::Here, "{ip:?}");
        assert_eq!(send_way(false, ip), SendWay::Here, "{ip:?}");
    }
    for ip in
        [[0, 0, 0, 0], [128, 0, 0, 1], [126, 255, 255, 255], [10, 0, 2, 15], [255, 255, 255, 255]]
    {
        assert!(!is_loopback(ip), "{ip:?}");
        assert_eq!(bind_at(ip), BindAt::NetUdp, "{ip:?}");
    }
    // 0.0.0.0 is no destination: CONNECT refuses it before any route.
    let refuse = CONNECT.find("if port == 0 || ip == [0, 0, 0, 0] {").expect("the refusal");
    assert!(refuse < CONNECT.find("connect_way(").expect("the route"));
    // ::ffff:127.0.0.1 is no address here: SOCKET takes family 4 alone.
    assert!(
        SOCKET.contains("Ok(4) => {}")
            && SOCKET.contains("Ok(_) => return status(pid, req, E_BAD_FAMILY, tx),")
    );
}

#[test]
fn only_a_bind_to_any_address_keeps_loopback_when_the_route_is_refused() {
    assert!(here_when_refused([0, 0, 0, 0]));
    for ip in [[10, 0, 2, 15], [192, 168, 1, 1], [0, 0, 0, 1], [1, 0, 0, 0]] {
        assert!(!here_when_refused(ip), "{ip:?}");
    }
}

#[test]
fn a_socket_bound_here_sends_to_no_other_machine_whatever_it_connected_to() {
    // Connect then send: the peer may be changed between sends, and every
    // send is judged on the peer it goes to.
    for to in [[10, 0, 2, 2], [8, 8, 8, 8], [0, 0, 0, 0], [255, 255, 255, 255], [128, 0, 0, 1]] {
        assert_eq!(send_way(true, to), SendWay::Refused, "{to:?}");
        assert_eq!(send_way(false, to), SendWay::NetUdp, "{to:?}: net.udp holds the route");
    }
    let refused = SEND.find("SendWay::Refused => E_BAD_ADDR,").expect("refused");
    let udp = SEND.find("SendWay::NetUdp => udp::send(").expect("net.udp");
    assert!(SEND[..udp].contains("match send_way(sock.here_only, r.ip) {"));
    assert!(refused > udp);
}

#[test]
fn a_socket_bound_here_is_read_and_closed_here_alone() {
    let recv = RECV.find("if sock.here_only {").expect("the recv arm");
    assert!(recv < RECV.find("udp::recv(").expect("net.udp read"));
    assert!(
        RELEASE.contains("sock.local.filter(|_| !sock.here_only)"),
        "no port of net.udp is let go"
    );
    assert!(BELOW.contains("Kind::Datagram if sock.here_only && sock.local.is_some() => {"));
    assert!(BELOW.contains("Kind::Datagram if sock.here_only => Ok(()),"));
}

#[test]
fn a_reused_pid_finds_none_of_the_sockets_of_the_run_before_it() {
    let _t = fresh();
    let _s = serial();
    let _seen = calls();
    let old = bound_here(138, 5005);
    assert!(deliver(138, 6002, 5005, b"old"));
    // The run ends; the reap takes its sockets and their queues.
    for sock in SOCKETS.take_dead(|pid| pid != 138) {
        crate::loopback::dgram::forget(sock.key);
    }
    assert_eq!(bound_to(138, 5005), None);
    assert!(!waiting(old), "the queue of the ended run is gone");
    // A new run handed the same pid binds the port afresh and reads nothing old.
    let new = bound_here(138, 5005);
    assert!(!waiting(new));
    let mut out = [0u8; 16];
    assert_eq!(take(new, &mut out), None);
    // The reap runs before a table full is answered, and every REAP_GAP_MS.
    let reap = include_str!("../../capsule_net_sockets/src/server/handlers/reap.rs");
    assert!(reap.contains("const REAP_GAP_MS: i64 = 2_000;"));
    let rel = RELEASE.find("crate::loopback::dgram::forget(key);").expect("forget at release");
    assert!(rel > 0);
}

#[test]
fn no_option_sets_where_a_datagram_comes_from() {
    // IP_PKTINFO and every option but the mixnet cover tick are refused.
    assert!(SETOPT.contains(
        "if level != LEVEL_MIXNET || opt != OPT_COVER_TICK {\n        return E_BAD_LEN;"
    ));
    // The sender of a loopback datagram is always 127.0.0.1 and its own port.
    let dgram = include_str!("../../capsule_net_sockets/src/loopback/dgram.rs");
    assert!(dgram.contains("d.extend_from_slice(&[127, 0, 0, 1]);"));
}

#[test]
fn a_port_a_run_holds_here_is_not_bound_again_at_net_udp() {
    let _t = fresh();
    let _s = serial();
    let seen = calls();
    let _here = bound_here(139, 5006);
    let any = SOCKETS.open(139, Kind::Datagram).unwrap();
    assert_eq!(bind_to(139, any.handle, [0, 0, 0, 0], 5006), E_NO_TRANSPORT);
    assert!(seen.lock().unwrap().is_empty(), "net.udp was not asked");
    assert_eq!(local(any), None);
}
