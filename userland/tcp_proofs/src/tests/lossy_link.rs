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

//! net.tcp over a lossy, slow link, on the host: 64 KiB sent to a peer 500 ms
//! away each way that announced an MSS of 1460, with 0, 10 and 30 per cent of
//! segments and of ACKs lost.
//! The peer acknowledges what it has in order, so a hole draws duplicate
//! ACKs; the capsule's own retransmit scan, backoff and fast retransmit do
//! the rest, on the capsule's clock. Every transfer must finish, the
//! connection must stay up, 10 per cent loss must cost no more than half a
//! minute (a hole left for its own timeout cost 42 s), and the time each
//! takes is printed:
//! `cargo test lossy_link -- --nocapture`.

use std::collections::{BTreeMap, VecDeque};

use super::handshake::local_port;
use crate::peer::{
    connect, fresh, inject, numbers, send, sent, set_auto, state_of, Auto, Seg, ACK,
};
use crate::server::tick::tick;

const TOTAL: usize = 64 * 1024;
const ONE_WAY_MS: u64 = 500;
const STEP_MS: u64 = 10;
const ESTABLISHED: u8 = 3;

struct Link {
    rng: u64,
    loss_pct: u64,
}

impl Link {
    fn lost(&mut self) -> bool {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng % 100 < self.loss_pct
    }
}

/// (milliseconds the 64 KiB took, segments sent with data).
fn transfer(loss_pct: u64, seed: u64) -> (u64, usize) {
    let _g = fresh();
    set_auto(Auto { mss: Some(1460), ..Auto::plain() });
    let h = connect();
    let port = local_port(h);
    let (snd, rcv, _) = numbers(h);
    let _ = sent();
    let mut link = Link { rng: seed, loss_pct };
    let (mut to_peer, mut to_us) = (VecDeque::new(), VecDeque::new());
    let mut held: BTreeMap<u32, usize> = BTreeMap::new();
    let (mut expected, end) = (snd, snd.wrapping_add(TOTAL as u32));
    let (mut queued, mut data_segs) = (0usize, 0usize);
    let start = nonos_libc::mk_time_millis() as u64;
    let mut now = start;
    while expected != end {
        assert!(now - start < 3_600_000, "{loss_pct}% loss: 64 KiB not delivered in an hour");
        assert_eq!(state_of(h), Some(ESTABLISHED), "{loss_pct}% loss: the connection ended");
        while queued < TOTAL && send(h, &[7u8; 1460][..1460.min(TOTAL - queued)]) == 0 {
            queued += 1460.min(TOTAL - queued);
        }
        for s in sent().into_iter().filter(|s| !s.payload.is_empty()) {
            data_segs += 1;
            if !link.lost() {
                to_peer.push_back((now + ONE_WAY_MS, s.seq, s.payload.len()));
            }
        }
        while to_peer.front().is_some_and(|(at, _, _)| *at <= now) {
            let (_, seq, len) = to_peer.pop_front().unwrap();
            held.insert(seq, len);
            while let Some(len) = held.remove(&expected) {
                expected = expected.wrapping_add(len as u32);
            }
            held.retain(|s, _| s.wrapping_sub(expected) < 1 << 31);
            if !link.lost() {
                to_us.push_back((now + ONE_WAY_MS, expected));
            }
        }
        while to_us.front().is_some_and(|(at, _)| *at <= now) {
            let (_, ack) = to_us.pop_front().unwrap();
            inject(Seg::from_peer(port, rcv, ack, ACK, &[]));
        }
        tick();
        now += STEP_MS;
        nonos_libc::set_time(now as i64);
    }
    (now - start, data_segs)
}

#[test]
fn sixty_four_kib_crosses_a_lossy_slow_link() {
    let need = TOTAL.div_ceil(1460);
    for (loss, limit_s) in [(0, 30), (10, 30), (30, 900)] {
        let (ms, segs) = transfer(loss, 0x9E37_79B9_7F4A_7C15);
        println!("loss {loss:>2}%, 500 ms each way: {} s, {segs} segments for {need}", ms / 1000);
        assert!(ms < limit_s * 1000, "{loss}% loss took {ms} ms");
    }
}
