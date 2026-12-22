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

//! The datagram checks of spawn_proof (capsule_spawn_proof/src/
//! datagram_refusal.rs): the refusal of the route, ENOTCONN at once, is a
//! SKIP that says why; any other failure of send_to fails the check.

use crate::datagram_refusal::{refused, sent, Checked, AT_ONCE};
use std::io::{Error, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

fn echo() -> SocketAddr {
    SocketAddr::from(([10, 0, 2, 2], 4591))
}

#[test]
fn enotconn_at_once_is_the_refusal_of_the_route_and_says_why() {
    let e = Error::new(ErrorKind::NotConnected, "the connection was not established");
    let why = refused(echo(), &e, Duration::from_millis(3)).expect("the route refused it");
    assert!(
        why.contains("neither Tor nor Nym carries UDP") && why.contains("10.0.2.2:4591"),
        "{why}"
    );
    let skip = sent(echo(), || Err(Error::new(ErrorKind::NotConnected, "refused")));
    assert!(matches!(&skip, Err(Ok(Checked::Skip(said))) if said.contains("ENOTCONN")), "{skip:?}");
    assert_ne!(Checked::Skip(why.clone()), Checked::Pass(why), "a SKIP never reads as a PASS");
}

#[test]
fn a_slow_enotconn_or_another_error_fails_the_check() {
    let e = Error::new(ErrorKind::NotConnected, "timed out");
    assert_eq!(refused(echo(), &e, AT_ONCE), None, "waited on a network");
    for kind in [ErrorKind::BrokenPipe, ErrorKind::PermissionDenied, ErrorKind::TimedOut] {
        assert_eq!(refused(echo(), &Error::new(kind, "x"), Duration::ZERO), None, "{kind:?}");
        let failed = sent(echo(), || Err(Error::new(kind, "x")));
        assert!(matches!(&failed, Err(Err(why)) if why.starts_with("send_to:")), "{failed:?}");
    }
    assert_eq!(sent(echo(), || Ok(11)), Ok(()));
}
