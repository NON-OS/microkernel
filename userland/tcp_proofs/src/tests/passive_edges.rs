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

//! Passive opens completed by hand, and segments for no connection. The MSS
//! of the peer's SYN is the largest segment sent it; the window is taken
//! from a later segment of the same number as the completing ACK; a FIN on
//! that ACK closes the peer's side; and a segment for no connection is
//! answered per RFC 9293 3.10.7.1: nothing for a RST, a RST at the ACK for
//! a SYN-ACK, and one past its FIN for a bare FIN.

use crate::peer::{fresh, inject, request, send, sent, set_auto, state_of, Auto, Seg};
use crate::peer::{ACK, FIN, RST, SYN};
use crate::protocol::{OP_ACCEPT, OP_LISTEN};
use crate::state::TABLE;

const PORT: u16 = 8080;
const CLOSE_WAIT: u8 = 4;
const PEER_SEQ: u32 = 0x9000_0000;

/// A connection the peer opened to PORT, its SYN carrying `options`, the
/// completing ACK carrying `flags`: (handle, our ISS).
fn opened(options: &[u8], flags: u8) -> (u32, u32) {
    set_auto(Auto { answer_synack: false, ..Auto::plain() });
    let (_, l) = request(OP_LISTEN, &PORT.to_le_bytes());
    let mut syn = Seg::from_peer(PORT, PEER_SEQ, 0, SYN, &[]);
    syn.options = options.to_vec();
    inject(syn);
    crate::peer::drain();
    let iss = sent().iter().find(|s| s.has(SYN)).expect("a SYN-ACK").seq;
    inject(Seg::from_peer(PORT, PEER_SEQ + 1, iss.wrapping_add(1), ACK | flags, &[]));
    let (errno, c) = request(OP_ACCEPT, &l);
    assert_eq!(errno, 0);
    (u32::from_le_bytes([c[0], c[1], c[2], c[3]]), iss)
}

#[test]
fn the_mss_of_the_peers_syn_is_the_largest_segment_sent_it() {
    let _g = fresh();
    let (c, _) = opened(&[2, 4, 0x02, 0x18], 0);
    let _ = sent();
    assert_eq!(send(c, &[7; 1460]), 0);
    let sizes: Vec<usize> = sent().iter().map(|s| s.payload.len()).collect();
    assert_eq!(sizes.iter().max(), Some(&536), "{sizes:?}");
}

#[test]
fn the_window_follows_a_later_segment_of_the_completing_acks_number() {
    let _g = fresh();
    let (c, iss) = opened(&[], 0);
    let mut s = Seg::from_peer(PORT, PEER_SEQ + 1, iss.wrapping_add(1), ACK, &[]);
    s.window = 5000;
    inject(s);
    crate::peer::drain();
    assert_eq!(TABLE.lock().by_handle_mut(c).map(|e| e.tcb.send.wnd), Some(5000));
}

#[test]
fn a_fin_on_the_completing_ack_closes_the_peers_side() {
    let _g = fresh();
    let (c, _) = opened(&[], FIN);
    assert_eq!(state_of(c), Some(CLOSE_WAIT));
}

#[test]
fn a_segment_for_no_connection_is_answered_as_rfc_9293_says() {
    let _g = fresh();
    let _ = request(OP_LISTEN, &PORT.to_le_bytes());
    let answer = |s: Seg| {
        inject(s);
        crate::peer::drain();
        sent()
    };
    assert!(answer(Seg::from_peer(81, 5, 0, RST, &[])).is_empty(), "a RST");
    let r = answer(Seg::from_peer(PORT, 5, 777, SYN | ACK, &[]));
    assert_eq!((r.len(), r[0].flags, r[0].seq), (1, RST, 777), "a SYN-ACK: at its ACK");
    let r = answer(Seg::from_peer(81, 5, 0, FIN, b"ab"));
    assert_eq!((r.len(), r[0].ack), (1, 8), "two bytes and the FIN");
}
