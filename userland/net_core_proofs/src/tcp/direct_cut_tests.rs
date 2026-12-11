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
//! A connection a client opened itself on Direct does not go on in the
//! clear once the person chooses another route: every send and read asks
//! gate::conn_may_stay, the reap resets what it refuses, and nothing is
//! carried another way. The anonymity transports' own connections, which
//! carry the chosen route, stay.

#[cfg(feature = "direct-route")]
use smoltcp::socket::tcp::{Socket, State};
#[cfg(feature = "direct-route")]
use smoltcp::time::Duration;

use super::handles_table::Handles;
use super::listeners::gate::conn_may_stay;
#[cfg(feature = "direct-route")]
use super::pair::Pair;
#[cfg(feature = "direct-route")]
use super::reset::reset;
use crate::route_choice::{choice, Choice};

const APP: u32 = 50;
const NYM: u32 = 7;
const ANON: u32 = 8;
const TRANSPORTS: [Option<u32>; 2] = [Some(NYM), Some(ANON)];

/// The connections the reap resets under `chosen`, as reap.rs selects them.
fn refused(t: &Handles<u8, 8>, chosen: Choice) -> Vec<u8> {
    t.each().filter(|&(o, _, p)| !conn_may_stay(o, p, &TRANSPORTS, chosen)).map(|e| e.1).collect()
}

#[test]
fn off_direct_every_direct_connection_is_refused_and_the_transports_stay() {
    let mut t: Handles<u8, 8> = Handles::new();
    t.alloc(APP, 1).unwrap();
    t.alloc_passive(APP, 2).unwrap();
    t.alloc(NYM, 3).unwrap();
    t.alloc(ANON, 4).unwrap();
    #[cfg(feature = "direct-route")]
    assert!(refused(&t, Choice::Direct).is_empty(), "on Direct everything stays");
    for b in (0..=u8::MAX).filter(|b| !choice(Some(*b)).choice.is_direct()) {
        assert_eq!(refused(&t, choice(Some(b)).choice), vec![1, 2], "byte {b}");
    }
    assert_eq!(refused(&t, choice(None).choice), vec![1, 2], "an unread store");
}

/// A release build has no Direct: whatever the store holds, no direct
/// connection of an app may stay, and none may open.
#[cfg(not(feature = "direct-route"))]
#[test]
fn a_release_build_keeps_no_direct_connection_whatever_is_stored() {
    let stored = core::iter::once(None).chain((0..=u8::MAX).map(Some));
    for s in stored {
        let c = choice(s).choice;
        assert!(!conn_may_stay(APP, false, &TRANSPORTS, c), "{s:?}");
        assert!(!conn_may_stay(APP, true, &TRANSPORTS, c), "{s:?} passive");
    }
}

#[cfg(feature = "direct-route")]
#[test]
fn open_direct_then_switch_to_nym_and_the_next_send_is_refused_and_the_connection_closed() {
    let mut p = Pair::established();
    let (client, server) = (p.client, p.server);
    assert!(conn_may_stay(APP, false, &TRANSPORTS, Choice::Direct));
    assert!(p.sockets.get_mut::<Socket>(client).send_slice(b"on direct").is_ok());
    // The person chooses Nym: SEND asks the gate before it sends a byte.
    let cut = !conn_may_stay(APP, false, &TRANSPORTS, Choice::Nym);
    assert!(cut);
    let sock = p.sockets.get_mut::<Socket>(client);
    reset(sock);
    assert!(sock.send_slice(b"after the switch").is_err(), "nothing more is sent");
    p.run(Duration::from_secs(1));
    assert_eq!(p.state(server), State::Closed, "the far end sees the connection close");
}
