// NONOS Operating System (AGPL-3.0-or-later)
//! The net.sockets statuses of std (toolchain/nonos-std transport/
//! status.rs): a datagram bind the chosen network refuses (15) is EACCES,
//! never EADDRINUSE, and ends a search for a free port; a port in use (6 on
//! a bind) goes on to the next; and every status is the `io::Error` carrying
//! the errno abi/services.toml names for it as its raw OS error.

use crate::net_consts_tests::section;
use crate::net_status::consts::{
    OP_ACCEPT, OP_BIND, OP_CLOSE, OP_CONNECT, OP_CONNECT_HOST, OP_LISTEN, OP_PEEK, OP_POLL,
    OP_RECV, OP_SEND, OP_SHUTDOWN, OP_SOCKET,
};
use crate::net_status::status::{another_port_may_bind, dns_error, status_error};
use crate::os_error_tests::number;
use std::io::{self, ErrorKind};

/// That `e` is the raw OS error `errno` names, read as Linux reads it.
fn is_errno(e: &io::Error, errno: &str) -> bool {
    e.raw_os_error() == Some(number(errno))
        && e.kind() == io::Error::from_raw_os_error(number(errno)).kind()
}

#[test]
fn a_bind_the_route_refuses_is_eacces_and_ends_the_search() {
    let e = status_error(OP_BIND, 15);
    assert!(is_errno(&e, "EACCES"), "{e:?}");
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
    assert!(!another_port_may_bind(&e), "every port meets the same refusal");
}

#[test]
fn a_refused_name_is_eacces() {
    for op in [OP_CONNECT_HOST, OP_CONNECT] {
        assert!(is_errno(&status_error(op, 15), "EACCES"), "{op}");
    }
}

#[test]
fn only_a_port_in_use_lets_a_bind_try_another() {
    for op in [OP_BIND, OP_LISTEN] {
        let e = status_error(op, 6);
        assert_eq!(e.kind(), ErrorKind::AddrInUse, "{op}");
    }
    assert!(another_port_may_bind(&status_error(OP_BIND, 6)));
    for status in [4, 5, 13, 14, 15, 99] {
        assert!(!another_port_may_bind(&status_error(OP_BIND, status)), "{status}");
    }
}

#[test]
fn a_lookup_the_route_refuses_is_permission_denied_as_a_bind_is() {
    assert_eq!(dns_error(12).kind(), ErrorKind::PermissionDenied);
    assert_eq!(dns_error(7).kind(), ErrorKind::NotFound);
}

/// The ops std sends, each named as `[sockets.ops]` names it.
const OPS: [u16; 12] = [
    OP_SOCKET,
    OP_BIND,
    OP_LISTEN,
    OP_ACCEPT,
    OP_CONNECT,
    OP_SEND,
    OP_RECV,
    OP_CLOSE,
    OP_CONNECT_HOST,
    OP_POLL,
    OP_PEEK,
    OP_SHUTDOWN,
];

/// The errno `body` quotes after `key = "`.
fn quoted<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    body.split(&format!("{key} = \"")).nth(1)?.split('"').next()
}

#[test]
fn every_status_reads_as_the_abi_names_it_at_every_op() {
    let mut seen = 0;
    for line in section("sockets.status").lines() {
        let Some((name, rest)) = line.split_once("= { code =") else { continue };
        let Some(errno) = quoted(rest, "errno") else { continue };
        let digits: String = rest.trim().chars().take_while(char::is_ascii_digit).collect();
        let code: u16 = digits.parse().expect(name);
        for op in OPS {
            let e = status_error(op, code);
            assert!(is_errno(&e, errno), "{} ({code}) at op {op}: {e:?}", name.trim());
        }
        seen += 1;
    }
    assert!(seen >= 17, "the ABI names 17 refusals of one errno, read {seen}");
    let unassigned = status_error(OP_BIND, 11);
    assert_eq!((unassigned.kind(), unassigned.raw_os_error()), (ErrorKind::Other, None), "11");
}

/// `NO_TRANSPORT` (6) reads as the ABI names it for each op, and as `other`
/// for the ops it names no errno for.
#[test]
fn no_transport_reads_as_the_abi_names_it_per_op() {
    let status = section("sockets.status");
    let line = status.lines().find(|l| l.starts_with("NO_TRANSPORT")).expect("NO_TRANSPORT");
    let named = [
        (" CONNECT", OP_CONNECT),
        (" BIND", OP_BIND),
        (" LISTEN", OP_LISTEN),
        (" ACCEPT", OP_ACCEPT),
        (" SEND", OP_SEND),
        (" RECV", OP_RECV),
        (" POLL", OP_POLL),
        (" SHUTDOWN", OP_SHUTDOWN),
    ];
    for (key, op) in named {
        let errno = quoted(line, key).expect(key);
        assert!(is_errno(&status_error(op, 6), errno), "{key}");
    }
    let other = quoted(line, " other").expect("other");
    for op in [OP_SOCKET, OP_CLOSE, OP_CONNECT_HOST, OP_PEEK] {
        assert!(is_errno(&status_error(op, 6), other), "op {op}");
    }
}
