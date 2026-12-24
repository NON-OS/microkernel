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

//! The capability calls the kernel makes around its core, timed on the host
//! as the kernel wrappers make them: src/capabilities/calls.rs and held.rs.
//! run.py builds it twice with rustc, each time beside a copy of
//! src/capabilities/core taken out of git into `core/`. Over the core as it
//! is now, each round is the wrapper as it is now: the room the core is given
//! before a make, a wait and a step that empties slots (core/room.rs), and
//! identify through core/look.rs. With `--cfg cap_cost_before`, over the core
//! as it was before those changes, each round is the wrapper as it was: the
//! core call alone, and identify as held.rs read the slot itself. The lock,
//! the trap and the wake are not timed; they are the same in both. Every
//! outcome is checked, so a refused step is never timed as a fast one.

extern crate alloc;

#[path = "core/mod.rs"]
mod cap_core;

use std::hint::black_box;
use std::time::Instant;

use cap_core::ipc::Msg;
use cap_core::life::{open, run, Held};
use cap_core::make::{make, CLASS_IPC};
use cap_core::member::join;
use cap_core::notice::{released, signal, wait};
use cap_core::rendezvous::{poll, receive, reply, send, Now, Polled};
use cap_core::{Call, Cap, Handle, KIND_ENDPOINT, KIND_NOTIFICATION};

#[cfg(not(cap_cost_before))]
use cap_core::look::identify;
#[cfg(not(cap_cost_before))]
use cap_core::room::{room, room_wait, room_woken};

const ROUNDS: usize = 100_000;
const REPEATS: usize = 31;
/// The client process, its key and thread; the server three.
const C: u32 = 1;
const KC: usize = 0xC000;
const CT: u32 = 11;
const S: u32 = 2;
const KS: usize = 0x5000;
const ST: u32 = 21;
/// The slots of S: its endpoint, its notification, the one a make fills.
const EP: Handle = 1;
const NOTE: Handle = 2;
const MADE: Handle = 3;

/// S made an endpoint at slot 1 and a notification at slot 2; C holds a
/// send copy of the endpoint badged 7 at its slot 1.
fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    join(&mut h, C, KC, CT);
    join(&mut h, S, KS, ST);
    let id = make(&mut h, S, KS, KIND_ENDPOINT, EP).expect("the endpoint");
    make(&mut h, S, KS, KIND_NOTIFICATION, NOTE).expect("the notification");
    let cap = Cap {
        object: id,
        kind: KIND_ENDPOINT,
        class: CLASS_IPC,
        rights: 1,
        badge: 7,
        parent: None,
        born: 0,
    };
    h.tables[C as usize].slots[EP as usize] = Some(cap);
    h
}

fn word(w: u64) -> Msg {
    let mut m = Msg::EMPTY;
    m.words[0] = w;
    m.len = 8;
    m
}

/// calls.rs send, receive and reply take no room: the same core calls in
/// both builds.
fn call_reply(h: &mut Held, w: u64) {
    assert_eq!(receive(h, S, KS, ST, EP, 0).map(|g| g.now), Ok(Now::Wait));
    assert_eq!(send(h, C, KC, CT, EP, word(w), true, 0).map(|g| g.wake), Ok(Some(ST)));
    assert!(matches!(poll(h, S, KS, ST), Polled::Done(Some(g)) if g.d.msg.words[0] == w));
    assert_eq!(reply(h, S, KS, ST, word(!w)), Ok(Some(CT)));
    assert!(matches!(poll(h, C, KC, CT), Polled::Done(Some(g)) if g.d.msg.words[0] == !w));
}

/// held.rs identify by S: the kind, rights and badge at a handle.
#[cfg(not(cap_cost_before))]
fn look(h: &Held, at: Handle) -> Option<(u8, u16, u64)> {
    identify(h, S, KS, at).ok()
}

/// held.rs identify before core/look.rs, its body as it read the slot.
#[cfg(cap_cost_before)]
fn look(held: &Held, h: Handle) -> Option<(u8, u16, u64)> {
    if !held.owned(S, KS) || h == 0 {
        return None;
    }
    let k = (*held.tables[S as usize].slots.get(h as usize)?)?;
    Some((k.kind, k.rights, k.badge))
}

/// S looks at its endpoint and its notification in turn.
fn identify_held(h: &mut Held, w: u64) {
    let (at, kind) = if w & 1 == 0 { (EP, KIND_ENDPOINT) } else { (NOTE, KIND_NOTIFICATION) };
    assert!(matches!(look(h, black_box(at)), Some((k, _, 0)) if k == kind));
}

/// calls.rs make, then held.rs run of a delete of what it made.
fn make_delete(h: &mut Held, _w: u64) {
    #[cfg(not(cap_cost_before))]
    assert!(room(h, S));
    assert!(make(h, S, KS, KIND_ENDPOINT, MADE).is_ok());
    let call = Call::Delete { slot: MADE };
    #[cfg(not(cap_cost_before))]
    assert!(room_woken(h));
    assert_eq!(run(h, S, KS, call), Ok(()));
    assert!(released(h).is_empty());
}

/// One pass of the calls.rs wait loop under its lock.
fn wait_once(h: &mut Held) -> u64 {
    #[cfg(not(cap_cost_before))]
    assert!(room_wait(h, S, ST, NOTE));
    wait(h, S, KS, ST, NOTE, true).expect("the wait")
}

/// A signal, then a wait that takes it and is unlisted.
fn signal_then_wait(h: &mut Held, w: u64) {
    let bits = 1 | (w << 1);
    assert_eq!(signal(h, S, KS, ST, NOTE, bits).map(|v| v.len()), Ok(0));
    assert_eq!(wait_once(h), bits);
    h.waits.unlist(ST);
}

/// A wait that finds nothing and is listed, the signal that wakes it, and
/// the wait again that takes the bits and is unlisted.
fn wait_then_signal(h: &mut Held, w: u64) {
    let bits = 1 | (w << 1);
    assert_eq!(wait_once(h), 0);
    assert_eq!(signal(h, S, KS, ST, NOTE, bits), Ok(vec![ST]));
    assert_eq!(wait_once(h), bits);
    h.waits.unlist(ST);
}

/// The median and p90 per round, in ns, over REPEATS runs of ROUNDS.
fn per_round(name: &str, f: fn(&mut Held, u64)) {
    let mut h = world();
    let mut t: Vec<u128> = (0..REPEATS)
        .map(|_| {
            let s = Instant::now();
            for i in 0..ROUNDS {
                f(&mut h, black_box(i as u64));
            }
            s.elapsed().as_nanos()
        })
        .collect();
    t.sort_unstable();
    let (p50, p90) = (t[REPEATS / 2] / ROUNDS as u128, t[REPEATS * 9 / 10] / ROUNDS as u128);
    println!("{} {name}: p50={p50} p90={p90} n={ROUNDS} host", BUILD);
}

#[cfg(cap_cost_before)]
const BUILD: &str = "before";
#[cfg(not(cap_cost_before))]
const BUILD: &str = "after";

fn main() {
    per_round("ipc call and reply", call_reply);
    per_round("identify a held handle", identify_held);
    per_round("make an endpoint and delete it", make_delete);
    per_round("signal then a wait that takes it", signal_then_wait);
    per_round("wait listed, signal, wait again", wait_then_signal);
}
