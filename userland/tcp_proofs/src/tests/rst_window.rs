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

//! Where the receive window ends for a reset (RFC 5961 3.2): the last
//! sequence number in it draws a challenge ACK, the first past it nothing.

use super::handshake::local_port;
use crate::peer::{connect, drain, fresh, inject, numbers, sent, state_of, Seg, ACK, RST};

const ESTABLISHED: u8 = 3;

fn window(handle: u32) -> u32 {
    let mut t = crate::state::TABLE.lock();
    let e = t.by_handle_mut(handle).expect("the connection exists");
    u32::from(e.tcb.recv.wnd)
}

#[test]
fn a_reset_at_the_last_number_in_the_window_is_challenged() {
    let _g = fresh();
    let h = connect();
    let (_, rcv_nxt, _) = numbers(h);
    let wnd = window(h);
    assert!(wnd > 1, "an open connection offers a window");
    let _ = sent();
    inject(Seg::from_peer(local_port(h), rcv_nxt.wrapping_add(wnd - 1), 0, RST, &[]));
    drain();
    assert_eq!(state_of(h), Some(ESTABLISHED));
    let out = sent();
    assert_eq!(out.len(), 1, "one challenge ACK: {out:?}");
    assert_eq!(out[0].flags, ACK);
}

#[test]
fn a_reset_just_past_the_window_is_dropped() {
    let _g = fresh();
    let h = connect();
    let (_, rcv_nxt, _) = numbers(h);
    let wnd = window(h);
    let _ = sent();
    inject(Seg::from_peer(local_port(h), rcv_nxt.wrapping_add(wnd), 0, RST, &[]));
    drain();
    assert_eq!(state_of(h), Some(ESTABLISHED));
    assert!(sent().is_empty(), "nothing answers a reset past the window");
}
