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

//! A send carrying a capability at a handle its sender does not hold (empty
//! in its own table, though another process holds one at that index, or past
//! its table, or a wild value whose low bits name a slot it does hold) is
//! refused at the step that checks it, and
//! changes nothing: no table, no queue, no delivery, no receiver taken, the
//! clock where it was. Run on one core, and on eight threads at once around
//! the state of the core under the one lock the kernel holds; afterwards the
//! sender that does hold one carries it, and it lands where the receiver
//! asked, as its own.

use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::{IpcError, Msg, MSG_WORDS, RIGHT_GRANT, RIGHT_SEND};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{receive, send, Now};
use super::core_rule::waits::Refused;
use super::core_rule::{Cap, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const S: u32 = 1;
const KS: usize = 0x51;
const C: u32 = 2;
const KC: usize = 0xC1;
/// The senders that hold no capability to carry: pids 3 to 9.
const ATTACKERS: std::ops::RangeInclusive<u32> = 3..=9;
const EP: u32 = 1;
/// C's own notification, at an index every attacker's table leaves empty.
const NTF: u32 = 2;
const SLOTS_EACH: usize = 16;
const RECEIVERS: [(u32, u32); 3] = [(101, 10), (102, 11), (103, 12)];
/// Each attacker's own notification, at the top slot of its table.
const OWN: u32 = 15;
/// Handles a sender may name that are not its own capability: empty in its
/// table, held by C, past its table, and wild values whose low bits name
/// its own slot.
const FOREIGN: [u32; 7] = [NTF, 7, 14, 16, 0x1_000F, 0xFFFF, u32::MAX];

fn key(p: u32) -> usize {
    match p {
        S => KS,
        C => KC,
        a => 0xA00 + a as usize,
    }
}

fn msg(w: u64, len: u8) -> Msg {
    let mut words = [0; MSG_WORDS];
    words[0] = w;
    Msg { words, len }
}

/// The core with S's receivers waiting, each naming an empty landing slot,
/// and a copy of S's endpoint with Send and Grant for C and every attacker.
fn world() -> Held {
    let mut h = Held::new(0, 0);
    for p in [S, C].into_iter().chain(ATTACKERS) {
        open(&mut h, p, key(p), 1 << CLASS_IPC, SLOTS_EACH);
    }
    make(&mut h, S, KS, KIND_ENDPOINT, EP).expect("the endpoint");
    make(&mut h, C, KC, KIND_NOTIFICATION, NTF).expect("C's notification");
    for a in ATTACKERS {
        make(&mut h, a, key(a), KIND_NOTIFICATION, OWN).expect("an attacker's own");
    }
    let mut ep = h.tables[S as usize].slots[EP as usize].expect("the root");
    ep.rights = RIGHT_SEND | RIGHT_GRANT;
    ep.parent = Some(SlotRef { pid: S, handle: EP });
    for p in [C].into_iter().chain(ATTACKERS) {
        h.tables[p as usize].slots[EP as usize] = Some(ep);
    }
    super::core_rule::links::rebuild(&mut h.tables);
    for (tid, land) in RECEIVERS {
        join(&mut h, S, KS, tid);
        let went = receive(&mut h, S, KS, tid, EP, land).expect("a receive");
        assert_eq!(went.now, Now::Wait, "the receiver waits");
    }
    h
}

/// Everything a send could change.
fn snap(h: &Held) -> String {
    let slots: Vec<&Vec<Option<Cap>>> = h.tables.iter().map(|t| &t.slots).collect();
    format!(
        "{slots:?} {:?} {:?} {:?} {:?} {:?} {}",
        h.ipc.th, h.ipc.next, h.ipc.queues, h.ipc.inbox, h.ipc.reply_to, h.clock
    )
}

/// One send by `a` carrying `cap`, which `a` does not hold: refused for
/// that reason, and nothing changed.
fn foreign_send(h: &mut Held, a: u32, cap: u32, w: u64) -> Result<(), String> {
    let before = snap(h);
    let r = send(h, a, key(a), a, EP, msg(w, 8), false, cap);
    let why = match r {
        Err(Refused::Ipc(e @ (IpcError::Empty | IpcError::BadHandle))) => e,
        other => return Err(format!("pid {a} carrying {cap:#x}: {other:?}")),
    };
    if snap(h) != before {
        return Err(format!("pid {a} carrying {cap:#x} refused {why:?}, but the state moved"));
    }
    Ok(())
}

/// C carries its own notification: it lands in the slot the receiver
/// waiting longest named, a copy of C's with C's as its parent.
fn honest_send(h: &mut Held) {
    let own = h.tables[C as usize].slots[NTF as usize].expect("C's notification");
    send(h, C, KC, C, EP, msg(7, 8), false, NTF).expect("C carries its own");
    let (_, land) = RECEIVERS[0];
    let got = h.tables[S as usize].slots[land as usize].expect("it landed");
    assert_eq!((got.object, got.kind, got.rights), (own.object, own.kind, own.rights));
    assert_eq!(got.parent, Some(SlotRef { pid: C, handle: NTF }));
    for (_, other) in &RECEIVERS[1..] {
        assert!(h.tables[S as usize].slots[*other as usize].is_none(), "one send, one landing");
    }
}

#[test]
fn on_one_core_a_foreign_handle_is_refused_and_changes_nothing() {
    let mut h = world();
    for round in 0..200u64 {
        for a in ATTACKERS {
            for cap in FOREIGN {
                foreign_send(&mut h, a, cap, round).unwrap();
            }
        }
    }
    honest_send(&mut h);
}

#[test]
fn on_eight_cores_a_foreign_handle_is_refused_and_changes_nothing() {
    let h = Arc::new(Mutex::new(world()));
    // Seven attackers and C, which names handles of its own table it left
    // empty (7, 15) or past it, each on its own thread.
    let senders: Vec<u32> = ATTACKERS.chain([C]).collect();
    assert_eq!(senders.len(), 8);
    let hands: Vec<_> = senders
        .into_iter()
        .map(|a| {
            let h = Arc::clone(&h);
            thread::spawn(move || -> Result<u64, String> {
                let caps: Vec<u32> = FOREIGN.into_iter().filter(|&c| a != C || c != NTF).collect();
                let mut n = 0;
                for round in 0..2_000u64 {
                    let cap = caps[(round as usize + a as usize) % caps.len()];
                    let mut held = h.lock().unwrap_or_else(|e| e.into_inner());
                    foreign_send(&mut held, a, cap, round)?;
                    n += 1;
                }
                Ok(n)
            })
        })
        .collect();
    let mut tries = 0;
    for t in hands {
        tries += t.join().expect("a sender").unwrap_or_else(|e| panic!("{e}"));
    }
    assert_eq!(tries, 8 * 2_000);
    let mut held = h.lock().unwrap();
    honest_send(&mut held);
}

#[test]
fn a_message_of_any_length_with_a_foreign_handle_is_refused_alike() {
    let mut h = world();
    for len in [0u8, 1, 8, 63, 64, 65, 200, 255] {
        let before = snap(&h);
        let r = send(&mut h, 3, key(3), 3, EP, msg(1, len), false, NTF);
        assert_eq!(r.err(), Some(Refused::Ipc(IpcError::Empty)), "len {len}");
        assert_eq!(snap(&h), before, "len {len}");
    }
    honest_send(&mut h);
}

const ENDPOINT: &str = include_str!("../../../../src/syscall/microkernel/capability/endpoint.rs");

/// The body of `fn name` in endpoint.rs.
fn handler(name: &str) -> &'static str {
    let at = ENDPOINT.find(&format!("pub fn {name}(")).unwrap_or_else(|| panic!("no {name}"));
    let end = at + ENDPOINT[at..].find("\n}\n").expect("its end");
    &ENDPOINT[at..end]
}

// Every argument is read and checked, the message copied in whole, before
// the core is asked: a refusal there leaves the core as it was.
#[test]
fn each_call_reads_its_arguments_before_it_asks_the_core() {
    for (call, decodes, core) in [
        ("sys_ep_send", &["take(msg, len)?", "h(cap)?"][..], "calls::send("),
        (
            "sys_ep_call",
            &["take(msg, len)?", "h(cap)?", "writable(reply, rlen)?"][..],
            "calls::send(",
        ),
        ("sys_ep_receive", &["writable(buf, len)?", "info_in(info)?"][..], "received("),
        (
            "sys_ep_reply_receive",
            &["take(msg, len)?", "writable(buf, blen)?", "info_in(info)?"][..],
            "calls::reply(",
        ),
    ] {
        let body = handler(call);
        let asked = body.find(core).unwrap_or_else(|| panic!("{call} asks no {core}"));
        for d in decodes {
            let at = body.find(d).unwrap_or_else(|| panic!("{call} reads no {d}"));
            assert!(at < asked, "{call} reads {d} after it asks the core");
        }
    }
}
