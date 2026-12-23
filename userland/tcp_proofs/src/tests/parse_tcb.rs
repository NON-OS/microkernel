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

//! The header parser's refusals and the TCB rules under them: a segment
//! short of a header, a data offset under five words or past the segment,
//! or a bad checksum is refused; TIME-WAIT is two MSL; a window is scaled
//! only when both SYNs agreed; and a listener matches any peer while a
//! connection matches its own.

use crate::peer::{checksum, encode, Seg, ACK, LOCAL, REMOTE};
use crate::tcp::{msl_2_ms, parse, Endpoint4, State, Tcb, MSL_MS};

/// A segment from the peer with its data offset set to `words`, resealed.
fn with_offset(words: u8, len: usize) -> Vec<u8> {
    let mut b = encode(&Seg::from_peer(80, 1, 0, ACK, &[]));
    b.resize(len, 0);
    b[12] = words << 4;
    b[16..18].fill(0);
    let sum = checksum(&REMOTE, &LOCAL, &b);
    b[16..18].copy_from_slice(&sum.to_be_bytes());
    b
}

#[test]
fn a_short_segment_a_bad_offset_or_a_bad_sum_is_refused() {
    assert!(parse(&REMOTE, &LOCAL, &with_offset(5, 20)).is_ok());
    assert!(parse(&REMOTE, &LOCAL, &with_offset(5, 20)[..19]).is_err(), "short");
    assert!(parse(&REMOTE, &LOCAL, &with_offset(4, 20)).is_err(), "four words");
    assert!(parse(&REMOTE, &LOCAL, &with_offset(6, 20)).is_err(), "past the segment");
    let mut bad = with_offset(5, 20);
    bad[4] ^= 1;
    assert!(parse(&REMOTE, &LOCAL, &bad).is_err(), "a bad checksum");
}

#[test]
fn time_wait_is_two_msl() {
    assert_eq!(msl_2_ms(), 2 * MSL_MS);
}

#[test]
fn a_window_is_scaled_only_when_both_syns_agreed() {
    let mut t = Tcb::listen(Endpoint4 { ip: LOCAL, port: 80 });
    t.send.agree_scale(true, Some(7));
    assert_eq!(t.send.window_of(100), 100 << 7);
    t.send.agree_scale(false, Some(7));
    assert_eq!((t.send.window_of(100), t.send.scale), (100, 0), "we offered none");
    t.send.agree_scale(true, None);
    assert_eq!(t.send.window_of(100), 100, "the peer offered none");
    t.send.scale = 3;
    assert_eq!(t.send.window_of(100), 100, "a shift without agreement is not used");
}

#[test]
fn a_listener_matches_any_peer_and_a_connection_its_own() {
    let here = Endpoint4 { ip: LOCAL, port: 80 };
    let peer = Endpoint4 { ip: REMOTE, port: 40000 };
    let mut t = Tcb::listen(here);
    assert!(t.matches(&here, &peer), "a listener");
    assert!(!t.matches(&Endpoint4 { ip: [10, 0, 2, 16], port: 80 }, &peer), "another address");
    t.state = State::Established;
    t.remote = peer;
    assert!(t.matches(&here, &peer));
    assert!(!t.matches(&here, &Endpoint4 { ip: [93, 184, 216, 35], port: 40000 }));
}
