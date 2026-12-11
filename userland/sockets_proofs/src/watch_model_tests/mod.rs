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

//! The watch table against a reference written separately, over long random
//! runs of everything a client and the transports can do to it.

use crate::sockets::SocketKey;
use crate::watch::table;

mod client;
mod sim;

use sim::Sim;

type Watches = table::Watches<SocketKey, { crate::bounds::TABLE_CAP }>;

/// A small deterministic generator, so a failing seed reproduces.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[derive(Default, Clone)]
struct Expect {
    interest: u8,
    armed: u8,
    owed: u8,
    hup_told: bool,
}

const SOCKETS: u32 = 6;

const WAITERS: [u32; 2] = [500, 501];

fn waiter_of(h: u32) -> u32 {
    WAITERS[(h % 2) as usize]
}

fn token_of(h: u32) -> u64 {
    0xABCD_0000 + u64::from(h)
}

#[test]
fn every_owed_rise_reaches_its_waiter_exactly_once() {
    for seed in 1..=200u64 {
        run(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15), 400);
    }
}

/// The reference is the property a waiter relies on, stated directly: every
/// rise in an asked-for direction after the last time the client was told,
/// or after it last met EAGAIN, reaches the client exactly once, and HUP or
/// ERR reaches it once. Delivery is checked on what the client actually
/// receives (doorbells and ARM replies), never on the insides of the table, and
/// a doorbell may be lost on the way, as the kernel drops one that lands
/// while its thread waits on a call: the client, not knowing, ARMs with a
/// seq that is not the one out, and must still be told everything.
fn run(seed: u64, steps: usize) {
    let mut s = Sim::new(seed);
    for _ in 0..steps {
        let h = s.rng.below(u64::from(SOCKETS)) as u32;
        let k = SocketKey { pid: 1, handle: h };
        match s.rng.below(7) {
            0 => s.watch(h, k),
            1 => s.unwatch(h, k),
            2 => s.rearm(h, k),
            3 | 4 => s.observe(h, k),
            5 => s.harvest(),
            _ => s.arm(),
        }
    }
    s.drain();
}
