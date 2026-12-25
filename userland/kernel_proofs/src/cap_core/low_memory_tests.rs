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

//! Every object call with the kernel heap full (core under the one lock,
//! each call as the kernel runs it in capabilities::held and ::calls: the
//! room a step needs first, then the step). With not one byte left, and
//! with a few more each time, each call either runs or is refused for want
//! of memory and changes nothing, and once memory is back it runs. Freeing the
//! world after gives back every byte it took. An allocation the room did
//! not cover ends the kernel; here it aborts the child process the call
//! runs in, and the parent names the call.

use std::process::Command;

use super::core_rule::ipc::{Msg, RIGHT_GRANT, RIGHT_SEND};
use super::core_rule::life::{empties, open, run, Held};
use super::core_rule::look::identify;
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::rendezvous::{poll, receive, reply, send, Now, Polled};
use super::core_rule::room::{room, room_join, room_open, room_wait, room_woken};
use super::core_rule::{Call, KIND_ENDPOINT, KIND_NOTIFICATION};
use crate::proofs::proofs_4::ipc_wipe::watch::{live_bytes, with_heap_left};

const C: u32 = 1;
const KC: usize = 0xC1;
const S: u32 = 2;
const KS: usize = 0x51;
const IPC: u64 = 1 << CLASS_IPC;
/// C: the endpoint of S at 1, its notification at 2, a copy of it at 3.
/// S: its endpoint at 1; thread 200 waits to receive into 5.
const EP: u32 = 1;
const NOTE: u32 = 2;
const COPY: u32 = 3;
const LAND: u32 = 5;
const ENV: &str = "NONOS_LOW_MEMORY_CALL";

/// Every object call the kernel serves, and opening a table and joining
/// one, which a spawn does.
pub(super) const CALLS: [&str; 16] = [
    "new", "copy", "mint", "move", "delete", "revoke", "identify", "send", "send_cap", "call",
    "receive", "reply", "signal", "wait", "open", "join",
];

/// C with threads 100 (it makes the calls), 101 (inside a call S took),
/// 102 (listed on C's notification) and 104 (listed on it through the copy,
/// so a delete, move or revoke of the copy wakes it); S with 200 (waiting to receive),
/// 201 (owing 101 its reply) and 202 (which receives).
pub(super) fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, IPC, 64);
    open(&mut h, S, KS, IPC, 64);
    for t in [100, 101, 102, 104] {
        join(&mut h, C, KC, t);
    }
    for t in [200, 201, 202] {
        join(&mut h, S, KS, t);
    }
    make(&mut h, S, KS, KIND_ENDPOINT, EP).unwrap();
    let mut ep = h.tables[S as usize].slots[EP as usize].unwrap();
    ep.rights = RIGHT_SEND | RIGHT_GRANT;
    ep.parent = None;
    h.tables[C as usize].slots[EP as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
    make(&mut h, C, KC, KIND_NOTIFICATION, NOTE).unwrap();
    let all = h.tables[C as usize].slots[NOTE as usize].unwrap().rights;
    run(&mut h, C, KC, Call::Copy { src: NOTE, dst: COPY, rights: all }).unwrap();
    assert_eq!(receive(&mut h, S, KS, 201, EP, 0).unwrap().now, Now::Wait);
    assert!(matches!(send(&mut h, C, KC, 101, EP, Msg::EMPTY, true, 0).unwrap().now, Now::Wait));
    assert!(matches!(poll(&mut h, S, KS, 201), Polled::Done(Some(_))), "201 took the call");
    assert_eq!(receive(&mut h, S, KS, 200, EP, LAND).unwrap().now, Now::Wait);
    assert_eq!(wait(&mut h, C, KC, 102, NOTE, true).unwrap(), 0);
    assert_eq!(wait(&mut h, C, KC, 104, COPY, true).unwrap(), 0);
    assert!(super::invariants::broken(&h).is_empty());
    h
}

/// Every table of `h` a step can grow, cut to its length: with the heap
/// full, any growth needs an allocation, and only room can make it safe.
pub(super) fn tight(h: &mut Held) {
    h.tables.shrink_to_fit();
    h.owners.shrink_to_fit();
    h.members.shrink_to_fit();
    h.members.iter_mut().for_each(Vec::shrink_to_fit);
    let o = &mut h.objects;
    o.gen.shrink_to_fit();
    o.kind.shrink_to_fit();
    o.used.shrink_to_fit();
    o.free.shrink_to_fit();
    h.quota.count.shrink_to_fit();
    h.quota.maker.shrink_to_fit();
    h.notes.word.shrink_to_fit();
    let i = &mut h.ipc;
    i.th.shrink_to_fit();
    i.space.shrink_to_fit();
    i.next.shrink_to_fit();
    i.queues.shrink_to_fit();
    i.inbox.shrink_to_fit();
    i.reply_to.shrink_to_fit();
    let w = &mut h.waits;
    w.actor.shrink_to_fit();
    w.taken.shrink_to_fit();
    w.landed.shrink_to_fit();
    w.via.shrink_to_fit();
    w.note.shrink_to_fit();
    w.note.iter_mut().for_each(Vec::shrink_to_fit);
}

/// A refusal written out with no allocation, as the heap is full.
#[derive(PartialEq)]
pub(super) struct Words([u8; 96], usize);

impl std::fmt::Write for Words {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let n = s.len().min(self.0.len() - self.1);
        self.0[self.1..self.1 + n].copy_from_slice(&s.as_bytes()[..n]);
        self.1 += n;
        Ok(())
    }
}

impl std::fmt::Debug for Words {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(std::str::from_utf8(&self.0[..self.1]).unwrap_or("?"))
    }
}

/// What a call came to: it ran, or it was refused for want of memory
/// (ENOMEM), or the core refused it for another reason.
#[derive(Debug, PartialEq)]
pub(super) enum Came {
    Ran,
    NoMemory,
    Refused(Words),
}

fn came<T, E: std::fmt::Debug>(r: Result<T, E>) -> Came {
    r.map_or_else(
        |e| {
            let mut w = Words([0; 96], 0);
            let _ = std::fmt::Write::write_fmt(&mut w, format_args!("{e:?}"));
            Came::Refused(w)
        },
        |_| Came::Ran,
    )
}

/// A table step as held::run takes it: room for the threads it wakes first.
fn step(h: &mut Held, call: Call) -> Came {
    if empties(call) && !room_woken(h) {
        return Came::NoMemory;
    }
    let done = came(run(h, C, KC, call));
    if done == Came::Ran && empties(call) {
        drop(released(h));
    }
    done
}

/// Call `name` on `h` as the kernel does.
pub(super) fn call(h: &mut Held, name: &str) -> Came {
    let all = h.tables[C as usize].slots[NOTE as usize].map_or(0, |k| k.rights);
    match name {
        "new" if !room(h, C) => Came::NoMemory,
        "new" => came(make(h, C, KC, KIND_NOTIFICATION, 9)),
        "copy" => step(h, Call::Copy { src: NOTE, dst: 6, rights: all }),
        "mint" => step(h, Call::Mint { src: EP, dst: 7, rights: RIGHT_SEND, badge: 5 }),
        "move" => step(h, Call::Move { src: COPY, dst: 8 }),
        "delete" => step(h, Call::Delete { slot: COPY }),
        "revoke" => step(h, Call::Revoke { slot: NOTE }),
        "identify" => came(identify(h, C, KC, NOTE)),
        "send" => came(send(h, C, KC, 100, EP, Msg::EMPTY, false, 0)),
        "send_cap" => came(send(h, C, KC, 100, EP, Msg::EMPTY, false, COPY)),
        "call" => came(send(h, C, KC, 100, EP, Msg::EMPTY, true, 0)),
        "receive" => came(receive(h, S, KS, 202, EP, 0)),
        "reply" => came(reply(h, S, KS, 201, Msg::EMPTY)),
        "signal" => came(signal(h, C, KC, 100, NOTE, 1)),
        "wait" if !room_wait(h, C, 100, NOTE) => Came::NoMemory,
        "wait" => came(wait(h, C, KC, 100, NOTE, true)),
        "open" if !room_open(h, 3, 64) => Came::NoMemory,
        "open" => {
            open(h, 3, 0x31, IPC, 64);
            Came::Ran
        }
        "join" if !room_join(h, C, 103) => Came::NoMemory,
        "join" => {
            join(h, C, KC, 103);
            Came::Ran
        }
        _ => panic!("no call {name}"),
    }
}

/// The bytes left free each try: none, then a little more each time.
fn lefts() -> impl Iterator<Item = usize> {
    (0..=512).step_by(8).chain([1024, 2048, 4096])
}

/// One call with the heap full, in its own process: run by the test below.
#[test]
fn one_object_call_with_the_heap_full() {
    let Ok(name) = std::env::var(ENV) else { return };
    let start = live_bytes();
    for left in lefts() {
        println!("LEFT {left}");
        let mut h = world();
        tight(&mut h);
        let got = with_heap_left(left, || call(&mut h, &name));
        let bad = super::invariants::broken(&h);
        assert!(bad.is_empty(), "{name} with {left} bytes left: {bad:?}");
        assert!(
            matches!(got, Came::Ran | Came::NoMemory),
            "{name} with {left} bytes left: {got:?}"
        );
        if got == Came::NoMemory {
            assert_eq!(call(&mut h, &name), Came::Ran, "{name} once memory is back");
        }
        if left == 0 {
            println!("LOW MEMORY {name}: {got:?}");
        }
        drop(h);
        assert_eq!(live_bytes(), start, "{name}: the world kept bytes after it was freed");
    }
}

#[test]
fn every_object_call_with_the_heap_full_refuses_plainly_and_leaks_nothing() {
    let me = std::env::current_exe().unwrap();
    let path = module_path!().split_once("::").unwrap().1;
    let test = format!("{path}::one_object_call_with_the_heap_full");
    let mut refused = 0;
    for name in CALLS {
        let out = Command::new(&me)
            .args([test.as_str(), "--exact", "--nocapture", "--test-threads=1"])
            .env(ENV, name)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        let left = text.lines().filter_map(|l| l.strip_prefix("LEFT ")).next_back().unwrap_or("?");
        assert!(out.status.success(), "{name} with {left} bytes left ended the process:\n{text}");
        assert!(text.contains(&format!("LOW MEMORY {name}:")), "{name} did not run:\n{text}");
        refused += usize::from(text.contains(&format!("LOW MEMORY {name}: NoMemory")));
    }
    assert!(refused > 0, "no call needed memory: the heap was not full");
}
