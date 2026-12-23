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

//! How a turn takes its input. A segment that fails its checksum does not
//! stop the rest being read; a connection finished while its listener's
//! accept queue is full is dropped with its timers and nothing sent for it;
//! and a connection reaped on the ACK of its last FIN takes its timers.

use super::handshake::local_port;
use crate::peer::{connect, encode, fresh, handle_body, inject, inject_raw, numbers, request};
use crate::peer::{sent, set_auto, Auto, Seg, ACK, FIN, LOCAL, REMOTE, SYN};
use crate::protocol::{OP_CLOSE, OP_LISTEN};
use crate::server::tick::tick;
use crate::state::{TimerKind, RX_DEPTH, TABLE};

const PORT: u16 = 8080;

#[test]
fn a_segment_that_fails_its_checksum_does_not_stop_the_rest() {
    let _g = fresh();
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    let mut bad = encode(&Seg::from_peer(local_port(h), rcv, snd, ACK, b"no"));
    bad[16] ^= 0xFF;
    inject_raw(REMOTE, LOCAL, &bad);
    inject(Seg::from_peer(local_port(h), rcv, snd, ACK, b"ok"));
    tick();
    assert_eq!(TABLE.lock().by_handle_mut(h).map(|e| e.rx.len()), Some(1));
}

#[test]
fn a_connection_finished_into_a_full_accept_queue_is_dropped() {
    let _g = fresh();
    set_auto(Auto { answer_synack: false, ..Auto::plain() });
    let (_, l) = request(OP_LISTEN, &PORT.to_le_bytes());
    let l = u32::from_le_bytes([l[0], l[1], l[2], l[3]]);
    for child in 0..RX_DEPTH as u32 {
        if let Some(e) = TABLE.lock().by_handle_mut(l) {
            assert!(e.push_accept(0x7000_0000 + child));
        }
    }
    inject(Seg::from_peer(PORT, 9, 0, SYN, &[]));
    tick();
    let iss = sent().iter().find(|s| s.has(SYN)).expect("a SYN-ACK").seq;
    let child = TABLE.lock().entries_mut().iter().find(|e| e.parent == l).map(|e| e.handle);
    let child = child.expect("half open");
    inject(Seg::from_peer(PORT, 10, iss.wrapping_add(1), ACK, b"data"));
    tick();
    assert!(TABLE.lock().by_handle_mut(child).is_none(), "dropped");
    assert_eq!(TABLE.lock().timers.deadline_of(child, TimerKind::HalfOpen), None);
    assert!(sent().is_empty(), "nothing sent for it");
}

#[test]
fn a_connection_reaped_on_the_ack_of_its_last_fin_takes_its_timers() {
    let _g = fresh();
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    inject(Seg::from_peer(local_port(h), rcv, snd, ACK | FIN, &[]));
    tick();
    assert_eq!(request(OP_CLOSE, &handle_body(h)).0, 0);
    TABLE.lock().timers.arm(h, TimerKind::FinWait2, 1 << 40);
    inject(Seg::from_peer(local_port(h), rcv.wrapping_add(1), snd.wrapping_add(1), ACK, &[]));
    tick();
    assert!(TABLE.lock().by_handle_mut(h).is_none(), "reaped");
    assert_eq!(TABLE.lock().timers.deadline_of(h, TimerKind::FinWait2), None);
}
