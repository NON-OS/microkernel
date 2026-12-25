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

//! A download over a bad link, this machine receiving: three segments in
//! ten lost each way, a second each way, and the link down for a while in
//! the middle. The peer here sends as a plain sender does, one segment
//! again after a timeout that doubles while nothing comes back. Every byte
//! arrives once and in order, the connection stays open through the
//! outage and carries on after it, and what this side holds for the
//! reader and out of order stays inside its bounds the whole way.

use std::collections::VecDeque;

use super::handshake::local_port;
use crate::peer::{connect, fresh, inject, numbers, recv, sent, state_of, Seg, ACK, PSH};
use crate::server::tick::tick;
use crate::state::{RX_DEPTH, TABLE};
use crate::tcp::REASM_MAX_SEGS;

const TOTAL: usize = 64 * 1024;
const SEG: usize = 1460;
const ONE_WAY_MS: u64 = 1_000;
const STEP_MS: u64 = 10;
const ESTABLISHED: u8 = 3;
/* The peer's first wait before sending again, and its most. */
const RTO_MS: u64 = 3_000;
const RTO_MAX: u64 = 60_000;
/* Segments the peer keeps in flight. */
const FLIGHT: u32 = 8;

struct Link {
    rng: u64,
    loss_pct: u64,
    down: std::ops::Range<u64>,
}

impl Link {
    fn lost(&mut self, now: u64) -> bool {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.down.contains(&now) || self.rng % 100 < self.loss_pct
    }
}

fn byte(at: usize) -> u8 {
    (at % 251) as u8
}

/// What the reader got, how long it took, and the most this side held at
/// once for the reader and out of order.
struct Run {
    got: Vec<u8>,
    ms: u64,
    rx_most: usize,
    reasm_most: usize,
}

fn download(loss_pct: u64, down: std::ops::Range<u64>, seed: u64) -> Run {
    let _g = fresh();
    let h = connect();
    let port = local_port(h);
    let (snd, base, _) = numbers(h);
    let _ = sent();
    let start = nonos_libc::mk_time_millis() as u64;
    let down = start + down.start..start + down.end;
    let mut link = Link { rng: seed, loss_pct, down };
    let (mut to_us, mut to_peer) = (VecDeque::new(), VecDeque::new());
    let (mut una, mut next) = (0u32, 0u32);
    let (mut rto, mut timer) = (RTO_MS, start);
    let mut run = Run { got: Vec::new(), ms: 0, rx_most: 0, reasm_most: 0 };
    let mut now = start;
    let end = TOTAL.div_ceil(SEG) as u32;
    while (run.got.len()) < TOTAL {
        assert!(now - start < 3_600_000, "{loss_pct}% loss: not delivered in an hour");
        assert_eq!(state_of(h), Some(ESTABLISHED), "{loss_pct}% loss: the connection ended");
        /* The peer: new segments while the flight has room, and the
         * oldest again when its timer runs out. */
        let mut out = Vec::new();
        while next < end && next - una < FLIGHT {
            out.push(next);
            next += 1;
        }
        if una < next && now >= timer + rto {
            out.push(una);
            rto = (rto * 2).min(RTO_MAX);
            timer = now;
        }
        if out.contains(&una) && timer == start {
            timer = now;
        }
        for i in out {
            if !link.lost(now) {
                to_us.push_back((now + ONE_WAY_MS, i));
            }
        }
        while to_us.front().is_some_and(|(at, _)| *at <= now) {
            let (_, i) = to_us.pop_front().unwrap();
            let at = i as usize * SEG;
            let data: Vec<u8> = (at..(at + SEG).min(TOTAL)).map(byte).collect();
            let seq = base.wrapping_add(at as u32);
            inject(Seg::from_peer(port, seq, snd, ACK | PSH, &data));
        }
        tick();
        for s in sent() {
            if !link.lost(now) {
                to_peer.push_back((now + ONE_WAY_MS, s.ack));
            }
        }
        while to_peer.front().is_some_and(|(at, _)| *at <= now) {
            let (_, ack) = to_peer.pop_front().unwrap();
            let acked = (ack.wrapping_sub(base) as usize).div_ceil(SEG) as u32;
            if acked > una {
                (una, rto, timer) = (acked.min(end), RTO_MS, now);
            }
        }
        {
            let mut t = TABLE.lock();
            let e = t.by_handle_mut(h).expect("the connection");
            run.rx_most = run.rx_most.max(e.rx.len());
            run.reasm_most = run.reasm_most.max(e.reasm.segs.len());
        }
        loop {
            let (errno, data) = recv(h);
            if errno != 0 || data.is_empty() {
                break;
            }
            run.got.extend_from_slice(&data);
        }
        now += STEP_MS;
        nonos_libc::set_time(now as i64);
    }
    run.ms = now - start;
    run
}

fn whole(run: &Run) {
    assert_eq!(run.got.len(), TOTAL, "every byte");
    assert!(run.got.iter().enumerate().all(|(i, &b)| b == byte(i)), "once, in order");
    assert!(run.rx_most <= RX_DEPTH, "held for the reader: {}", run.rx_most);
    assert!(run.reasm_most <= REASM_MAX_SEGS, "held out of order: {}", run.reasm_most);
}

#[test]
fn a_download_crosses_thirty_percent_loss_at_a_second_each_way() {
    let run = download(30, 0..0, 0x9E37_79B9_7F4A_7C15);
    println!("30% loss, 1 s each way: {} s", run.ms / 1000);
    whole(&run);
    assert!(run.ms < 1_800_000, "in {} ms", run.ms);
}

#[test]
fn a_download_carries_on_after_the_link_comes_back() {
    for (down_s, seed) in [(30u64, 0x2545_F491_4F6C_DD1D), (120, 0x9E37_79B9_7F4A_7C15)] {
        let run = download(30, 20_000..20_000 + down_s * 1000, seed);
        println!("30% loss, 1 s each way, down {down_s} s: {} s", run.ms / 1000);
        whole(&run);
        assert!(run.ms > 20_000 + down_s * 1000, "the outage was crossed");
    }
}
