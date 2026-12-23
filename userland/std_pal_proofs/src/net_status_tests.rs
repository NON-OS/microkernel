// NONOS Operating System (AGPL-3.0-or-later)
//! The net.sockets statuses of std (toolchain/nonos-std transport/
//! status.rs): a datagram bind the chosen network refuses (15) is
//! PermissionDenied with a word that says so, never AddrInUse, and ends a
//! search for a free port; a port in use (6 on a bind) goes on to the next.

use crate::net_status::consts::{OP_BIND, OP_CONNECT, OP_CONNECT_HOST, OP_LISTEN};
use crate::net_status::status::{another_port_may_bind, dns_error, status_error};
use std::io::ErrorKind;

#[test]
fn a_bind_the_route_refuses_is_permission_denied_and_says_why() {
    let e = status_error(OP_BIND, 15);
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
    assert!(e.to_string().contains("takes no datagrams in the clear"), "{e}");
    assert!(!another_port_may_bind(&e), "every port meets the same refusal");
}

#[test]
fn a_refused_name_keeps_its_own_word() {
    for op in [OP_CONNECT_HOST, OP_CONNECT] {
        let e = status_error(op, 15);
        assert_eq!(e.kind(), ErrorKind::PermissionDenied);
        assert!(e.to_string().contains("name is refused"), "{op}: {e}");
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
