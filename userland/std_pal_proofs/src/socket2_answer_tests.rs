// NONOS Operating System (AGPL-3.0-or-later)
//! The handle the socket2 of NONOS takes from a SOCKET or an ACCEPT answer,
//! and the peer of an accept (vendor/socket2-shim socket/answer.rs), read
//! from answers the server writes with its own encoder
//! (`capsule_net_sockets` `protocol/accept_body.rs`): the address and port
//! it names, or none when the answer carries the handle alone; an answer
//! with no whole, nonzero handle is refused, never registered as handle 0.

#[path = "../../capsule_net_sockets/src/protocol/accept_body.rs"]
mod accept_body;
#[path = "../../vendor/socket2-shim/src/socket/answer.rs"]
mod answer;

use accept_body::{accept_body, read_accept};
use answer::{handle, peer};
use std::io::ErrorKind;
use std::net::SocketAddr;

/// The header of a net.sockets answer, before its body.
const BODY: usize = 20;

/// A whole answer: a header of zeroes, then `body`.
fn answer(body: &[u8]) -> Vec<u8> {
    let mut reply = vec![0u8; BODY];
    reply.extend_from_slice(body);
    reply
}

#[test]
fn an_accept_reports_the_peer_the_server_names() {
    let body = accept_body(7, [10, 0, 2, 15], 40_000);
    let got = peer(&answer(&body), BODY);
    assert_eq!(got, Some("10.0.2.15:40000".parse::<SocketAddr>().expect("an address")));
    let (_, named) = read_accept(&body).expect("a handle");
    let (ip, port) = named.expect("a peer");
    assert_eq!(got, Some(SocketAddr::from((ip, port))), "as the server reads it");
}

#[test]
fn an_answer_with_the_handle_alone_names_no_peer() {
    assert_eq!(peer(&answer(&7u32.to_le_bytes()), BODY), None);
    assert_eq!(peer(&answer(&accept_body(7, [1, 2, 3, 4], 5)[..9]), BODY), None);
    assert_eq!(peer(&[], usize::MAX), None, "an offset past any reply");
}

#[test]
fn an_accept_takes_the_handle_the_server_names() {
    let reply = answer(&accept_body(7, [10, 0, 2, 15], 40_000));
    assert_eq!(handle(&reply, BODY).expect("a handle"), 7);
    assert_eq!(handle(&answer(&9u32.to_le_bytes()), BODY).expect("a handle alone"), 9);
}

#[test]
fn an_answer_with_no_whole_nonzero_handle_is_refused() {
    for body in [&[][..], &[7, 0, 0][..], &0u32.to_le_bytes()[..]] {
        let e = handle(&answer(body), BODY).expect_err("no handle");
        assert_eq!(e.kind(), ErrorKind::InvalidData, "{body:?}");
    }
    assert!(handle(&[], usize::MAX).is_err(), "an offset past any reply");
}

/// A SOCKET answer is the handle alone, four bytes; a short one or 0 is
/// refused as an accept answer is, never opened as socket 0.
#[test]
fn a_socket_answer_takes_the_same_rule() {
    assert_eq!(handle(&answer(&3u32.to_le_bytes()), BODY).expect("a handle"), 3);
    for body in [&[][..], &[3, 0][..], &0u32.to_le_bytes()[..]] {
        let e = handle(&answer(body), BODY).expect_err("no handle");
        assert!(e.to_string().contains("named no handle"), "{body:?}: {e}");
    }
}
