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

//! An endpoint call and its reply through the capability core as it ships
//! (src/capabilities/core, mounted by the lib). The server waits in
//! receive, the call of the client meets it, the server takes the message and
//! replies, and the client takes the reply: one round is one call/reply
//! with no trap, no scheduler and no copy to user memory. A one-way send
//! to a waiting receiver is timed beside it. Every outcome is checked, so
//! a refused step can never be timed as a fast one.

use std::hint::black_box;

use nonos_launch_bench::cap_core::ipc::Msg;
use nonos_launch_bench::cap_core::life::{open, Held};
use nonos_launch_bench::cap_core::make::{make, CLASS_IPC};
use nonos_launch_bench::cap_core::member::join;
use nonos_launch_bench::cap_core::rendezvous::{poll, receive, reply, send, Now, Polled};
use nonos_launch_bench::cap_core::{Cap, KIND_ENDPOINT};

use crate::stats;

const ROUNDS: usize = 100_000;
/// The client process, its key and thread; the server three.
const C: u32 = 1;
const KC: usize = 0xC000;
const CT: u32 = 11;
const S: u32 = 2;
const KS: usize = 0x5000;
const ST: u32 = 21;

/// S made an endpoint at its slot 1; C holds a send copy badged 7 there.
fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    join(&mut h, C, KC, CT);
    join(&mut h, S, KS, ST);
    let id = make(&mut h, S, KS, KIND_ENDPOINT, 1).expect("the endpoint");
    let cap = Cap {
        object: id,
        kind: KIND_ENDPOINT,
        class: CLASS_IPC,
        rights: 1,
        badge: 7,
        parent: None,
        born: 0,
    };
    h.tables[C as usize].slots[1] = Some(cap);
    h
}

fn word(w: u64) -> Msg {
    let mut m = Msg::EMPTY;
    m.words[0] = w;
    m.len = 8;
    m
}

fn call_reply(h: &mut Held, w: u64) {
    assert_eq!(receive(h, S, KS, ST, 1, 0).map(|g| g.now), Ok(Now::Wait));
    assert_eq!(send(h, C, KC, CT, 1, word(w), true, 0).map(|g| g.wake), Ok(Some(ST)));
    assert!(matches!(poll(h, S, KS, ST), Polled::Done(Some(g)) if g.d.msg.words[0] == w));
    assert_eq!(reply(h, S, KS, ST, word(!w)), Ok(Some(CT)));
    assert!(matches!(poll(h, C, KC, CT), Polled::Done(Some(g)) if g.d.msg.words[0] == !w));
}

fn one_way(h: &mut Held, w: u64) {
    assert_eq!(receive(h, S, KS, ST, 1, 0).map(|g| g.now), Ok(Now::Wait));
    assert_eq!(send(h, C, KC, CT, 1, word(w), false, 0).map(|g| g.now), Ok(Now::Done(None)));
    assert!(matches!(poll(h, S, KS, ST), Polled::Done(Some(g)) if g.d.msg.words[0] == w));
}

/// Median per round, in ns, of `f` run ROUNDS times on one world.
fn per_round(name: &str, f: fn(&mut Held, u64)) -> u128 {
    let mut h = world();
    let s = stats::time(|| {
        for i in 0..ROUNDS {
            f(&mut h, black_box(i as u64));
        }
    });
    let ns = s.median_ns / ROUNDS as u128;
    println!(
        "{name:<44} n={ROUNDS:<7} median={ns:>6} ns  p90={:>6} ns  host",
        s.p90_ns / ROUNDS as u128
    );
    ns
}

pub fn run() {
    println!(
        "# ipc, the capability core's endpoint rendezvous, per round ({} runs of {ROUNDS})",
        stats::REPEATS
    );
    per_round("call, receive, reply, both polls", call_reply);
    per_round("send to a waiting receiver, its poll", one_way);
}
