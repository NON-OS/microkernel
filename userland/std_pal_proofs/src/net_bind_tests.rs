// NONOS Operating System (AGPL-3.0-or-later)
//! The port search of a std bind (toolchain/nonos-std transport/
//! ephemeral.rs): a port in use is passed over for the next, and a bind the
//! chosen network refuses ends the search at once as PermissionDenied. It
//! once asked for every candidate and ended on the last answer.

use crate::net_bind_fake::{answer_binds, asked};
use crate::net_status::ephemeral::bind_port;
use std::io::ErrorKind;

const FIRST: u16 = 49152;

#[test]
fn a_bind_the_route_refuses_ends_the_search_at_once() {
    answer_binds(|_| Some(15));
    let e = bind_port(7, [0; 4], 0).expect_err("refused");
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
    assert_eq!(asked(), vec![FIRST], "no other port is asked for");
    answer_binds(|_| Some(15));
    let e = bind_port(7, [0; 4], 4600).expect_err("refused");
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn a_port_in_use_is_passed_over_for_the_next() {
    answer_binds(|p| (p < FIRST + 2).then_some(6));
    assert_eq!(bind_port(7, [0; 4], 0).expect("bound"), FIRST + 2);
    assert_eq!(asked(), vec![FIRST, FIRST + 1, FIRST + 2]);
}

#[test]
fn a_full_range_is_given_up_on_as_in_use() {
    answer_binds(|_| Some(6));
    let e = bind_port(7, [0; 4], 0).expect_err("all in use");
    assert_eq!(e.kind(), ErrorKind::AddrInUse);
    assert_eq!(asked().len(), 64, "a bounded search");
}
