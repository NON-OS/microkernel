// NONOS Operating System (AGPL-3.0-or-later)
//! The peer the socket2 of NONOS reports for an accepted connection
//! (vendor/socket2-shim socket/peer.rs), read from answers the server
//! writes with its own encoder (`capsule_net_sockets`
//! `protocol/accept_body.rs`): the address and port it names, or none when
//! the answer carries the handle alone.

#[path = "../../capsule_net_sockets/src/protocol/accept_body.rs"]
mod accept_body;
#[path = "../../vendor/socket2-shim/src/socket/peer.rs"]
mod peer;

use accept_body::{accept_body, read_accept};
use peer::accepted_peer;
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
    let got = accepted_peer(&answer(&body), BODY);
    assert_eq!(got, Some("10.0.2.15:40000".parse::<SocketAddr>().expect("an address")));
    let (_, named) = read_accept(&body).expect("a handle");
    let (ip, port) = named.expect("a peer");
    assert_eq!(got, Some(SocketAddr::from((ip, port))), "as the server reads it");
}

#[test]
fn an_answer_with_the_handle_alone_names_no_peer() {
    assert_eq!(accepted_peer(&answer(&7u32.to_le_bytes()), BODY), None);
    assert_eq!(accepted_peer(&answer(&accept_body(7, [1, 2, 3, 4], 5)[..9]), BODY), None);
    assert_eq!(accepted_peer(&[], usize::MAX), None, "an offset past any reply");
}
