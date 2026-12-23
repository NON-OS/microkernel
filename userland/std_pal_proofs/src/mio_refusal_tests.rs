// NONOS Operating System (AGPL-3.0-or-later)
//! What a bind through the mio of NONOS (vendor/mio sys/nonos/refusal.rs),
//! and so through tokio, reports when net.sockets refuses it: the raw OS
//! error and kind std reports for the same status at a bind.

use crate::mio_refusal::bind_refusal;
use crate::net_status::consts::OP_BIND;
use crate::net_status::status::status_error;
use std::io::ErrorKind;

#[test]
fn a_refused_bind_reads_as_std_reads_it() {
    for code in (1..=19).chain([99]) {
        let e = bind_refusal(Some(code));
        let std = status_error(OP_BIND, code);
        assert_eq!((e.kind(), e.raw_os_error()), (std.kind(), std.raw_os_error()), "{code}: {e}");
    }
}

#[test]
fn a_bind_the_route_refuses_or_a_port_in_use_says_which() {
    assert_eq!(bind_refusal(Some(15)).kind(), ErrorKind::PermissionDenied);
    assert_eq!(bind_refusal(Some(6)).kind(), ErrorKind::AddrInUse);
    assert_eq!(bind_refusal(Some(14)).kind(), ErrorKind::AddrNotAvailable);
}

#[test]
fn a_call_with_no_answer_stays_other() {
    assert_eq!(bind_refusal(None).kind(), ErrorKind::Other);
}
