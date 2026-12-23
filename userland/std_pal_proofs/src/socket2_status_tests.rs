// NONOS Operating System (AGPL-3.0-or-later)
//! The net.sockets statuses of the socket2 of NONOS (vendor/socket2-shim
//! status.rs), which spawn_proof and tokio reach sockets through: a bind
//! the chosen network refuses (15) is PermissionDenied, as std reports it,
//! with a word that fits a bind as well as a name.

use crate::net_status::consts::OP_BIND;
use crate::net_status::status::status_error;
use crate::socket2_status::error;
use std::io::ErrorKind;

#[test]
fn a_refused_bind_reads_as_std_reads_it() {
    let e = error(15);
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
    assert_eq!(e.kind(), status_error(OP_BIND, 15).kind());
    assert!(e.to_string().contains("chosen network refuses"), "{e}");
}

#[test]
fn a_bind_of_a_port_in_use_is_never_permission_denied() {
    assert_ne!(error(6).kind(), ErrorKind::PermissionDenied);
    assert_eq!(error(99).kind(), ErrorKind::Other, "an unknown status");
}
