// NONOS Operating System (AGPL-3.0-or-later)
//! How the socket2 of NONOS looks for a free port (vendor/socket2-shim
//! socket/ephemeral.rs), with each bind answered by a net.sockets status
//! read as the shim reads it at a bind: a port in use goes on to the next,
//! and a refusal by the route ends the search at the first port, as std
//! ends it.

use crate::socket2_ephemeral::bind_first;
use crate::socket2_status::bind_error;
use std::io::ErrorKind;

/// The ports a search asked for, every bind answered with `status`.
fn search(port: u16, status: u16) -> (Vec<u16>, ErrorKind) {
    let mut asked = Vec::new();
    let e = bind_first(port, |at| {
        asked.push(at);
        Err(bind_error(status))
    })
    .expect_err("every bind is refused");
    (asked, e.kind())
}

#[test]
fn a_bind_the_route_refuses_tries_no_other_port() {
    let (asked, kind) = search(0, 15);
    assert_eq!(kind, ErrorKind::PermissionDenied);
    assert_eq!(asked.len(), 1, "the route refuses every port alike: {asked:?}");
}

#[test]
fn a_port_in_use_goes_on_through_the_dynamic_range() {
    let (asked, kind) = search(0, 6);
    assert_eq!(kind, ErrorKind::AddrInUse);
    assert_eq!(asked.len(), 64);
    assert!(asked.iter().all(|p| *p >= 49152), "{asked:?}");
    let mut distinct = asked.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), asked.len(), "no port twice: {asked:?}");
}

#[test]
fn a_search_ends_at_the_first_free_port() {
    let mut asked = 0;
    let bound = bind_first(0, |_| {
        asked += 1;
        if asked < 3 {
            Err(bind_error(6))
        } else {
            Ok(())
        }
    });
    assert!(bound.is_ok());
    assert_eq!(asked, 3);
}

#[test]
fn a_named_port_is_tried_alone() {
    let (asked, kind) = search(8080, 6);
    assert_eq!((asked, kind), (vec![8080], ErrorKind::AddrInUse));
}
