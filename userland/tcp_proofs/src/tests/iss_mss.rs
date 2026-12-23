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

//! The initial sequence number (RFC 6528): the clock plus a keyed hash of
//! both addresses and both ports, so each part of the pair moves it and the
//! clock moves it by exactly its own step. Also the largest segment sent to
//! a peer that announces more than ours, and the SYN-ACK that names no
//! window scale when the SYN offered none.

use crate::peer::fresh;
use crate::tcp::syn_profile::syn_options;
use crate::tcp::{iss_for, send_mss, MSS};

const KEY: [u64; 2] = [0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210];

fn iss(pair: ([u8; 4], u16, [u8; 4], u16)) -> u32 {
    iss_for(KEY, pair.0, pair.1, pair.2, pair.3)
}

#[test]
fn each_part_of_the_pair_and_the_clock_move_the_iss() {
    let _g = fresh();
    nonos_libc::set_time(5_000);
    let base = ([10, 0, 2, 15], 49152, [93, 184, 216, 34], 443);
    let first = iss(base);
    for moved in [
        ([10, 0, 2, 16], base.1, base.2, base.3),
        (base.0, 49153, base.2, base.3),
        (base.0, base.1, [93, 184, 216, 35], base.3),
        (base.0, base.1, base.2, 444),
    ] {
        assert_ne!(iss(moved), first, "{moved:?}");
    }
    nonos_libc::set_time(5_250);
    assert_eq!(iss(base), first.wrapping_add(250), "the clock's step alone");
}

#[test]
fn a_peer_announcing_more_than_ours_is_sent_ours() {
    assert_eq!(send_mss(Some(9000)), MSS as u16);
}

#[test]
fn a_syn_ack_names_no_window_scale_when_the_syn_offered_none() {
    assert_eq!(syn_options(true, 1460, false).1, 4, "the MSS alone");
    assert_eq!(syn_options(true, 1460, true).1, 8);
}
