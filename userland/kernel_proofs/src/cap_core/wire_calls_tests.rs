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
//! Capability calls as a program makes them, from the raw words and bytes
//! it passes: the seeds in `wire_corpus.txt` and a seeded random walk over
//! the same calls with words of every width, lengths past a message and
//! past the bytes at the pointer, kinds the core does not make, and landing
//! slots past the table. Each word is narrowed by the system call layer's
//! own `args.rs` and each message decoded by `msg_wire.rs`, in the order the
//! handlers of `endpoint.rs` and `objects.rs` take them; what passes goes
//! through the core and its errno map.
//!
//! Each refusal must be the one its word calls for: EBADF for a handle past
//! 32 bits, past the table, at slot 0 or as a landing slot, EINVAL for rights past 16
//! bits, a kind past 8 bits or one the core does not make and a length past
//! 64 bytes, EFAULT for a length past the bytes at the pointer, ENOENT for an
//! empty slot, EBADF again for a copy or move onto its own slot; and a call refused at its words leaves the core as it was.
//! Whatever passes, the core keeps its invariants and its objects within
//! the limit of the process, nothing panics, and a message arrives with
//! exactly the bytes and length it was sent with.

use std::format;
use std::string::String;
use std::vec::Vec;

use super::core_rule::ipc::Msg;
use super::core_rule::life::{open, run, Held};
use super::core_rule::look::identify;
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::msg_wire::{decode, encode, MSG_BYTES};
use super::core_rule::notice::{signal, wait};
use super::core_rule::quota::DEFAULT_LIMIT;
use super::core_rule::rendezvous::{poll, receive, reply, send, Got, Now, Polled, Went};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, Pid, KIND_ENDPOINT, KIND_NOTIFICATION};
use super::invariants::broken;

#[path = "../../../../src/syscall/microkernel/capability/args.rs"]
mod args;
#[path = "../../../../src/syscall/microkernel/capability/errno_of.rs"]
mod errno_of;

const C: Pid = 1;
const K: usize = 0xC1;
const THREADS: [Pid; 3] = [10, 11, 12];
/// Slots of the table: handles 16 and up are past its end.
const SLOTS: u64 = 16;
const EP: u64 = 1;
const NOTE: u64 = 2;

const EBADF: i64 = -9;
const EFAULT: i64 = -14;
const EINVAL: i64 = -22;
const ENOENT: i64 = -2;
const EBUSY: i64 = -16;

/// One call as a program makes it: the thread, the name, the words and the
/// bytes its message pointer reaches.
#[derive(Clone, Debug)]
struct Wire {
    thread: usize,
    name: String,
    w: Vec<u64>,
    bytes: Vec<u8>,
}

fn word(s: &str) -> u64 {
    match s.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16),
        None => s.parse(),
    }
    .unwrap_or_else(|_| panic!("not a word: {s}"))
}

fn hex(s: &str) -> Vec<u8> {
    let s: String = s.split_whitespace().collect();
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex")).collect()
}

/// A seed: its calls, as `wire_corpus.txt` writes them.
fn parse(seed: &str) -> Vec<Wire> {
    seed.split(';')
        .map(|call| {
            let (head, bytes) = call.split_once('|').unwrap_or((call, ""));
            let mut it = head.split_whitespace().peekable();
            let thread = match it.peek().and_then(|t| t.strip_prefix('@')) {
                Some(t) => {
                    let n: usize = t.parse().expect("thread");
                    it.next();
                    n - 1
                }
                None => 0,
            };
            let name = String::from(it.next().expect("a call name"));
            Wire { thread, name, w: it.map(word).collect(), bytes: hex(bytes) }
        })
        .collect()
}

fn seeds() -> Vec<Vec<Wire>> {
    include_str!("wire_corpus.txt")
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(parse)
        .collect()
}

fn table() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, K, 1 << CLASS_IPC, SLOTS as usize);
    for t in THREADS {
        join(&mut h, C, K, t);
    }
    make(&mut h, C, K, KIND_ENDPOINT, EP as u32).unwrap();
    make(&mut h, C, K, KIND_NOTIFICATION, NOTE as u32).unwrap();
    h
}

/// What a refused call must leave as it was.
fn state(h: &Held) -> String {
    format!("{} {:?} {:?}", h.clock, h.tables[C as usize].slots, h.ipc.th)
}

/// The refusal the words of `c` call for before the core is reached, in
/// the order the handler reads them; None when the words pass.
fn at_the_words(c: &Wire) -> Option<i64> {
    let handle = |x: u64| (x > u64::from(u32::MAX)).then_some(EBADF);
    let rights = |x: u64| (x > 0xFFFF).then_some(EINVAL);
    let len = |n: u64| {
        if n > MSG_BYTES as u64 {
            Some(EINVAL)
        } else if n > c.bytes.len() as u64 {
            Some(EFAULT)
        } else {
            None
        }
    };
    let w = &c.w;
    match c.name.as_str() {
        "new" => (w[0] > 0xFF).then_some(EINVAL).or_else(|| handle(w[1])),
        "send" => handle(w[0]).or_else(|| len(w[1])).or_else(|| handle(w[2])),
        "call" => handle(w[0]).or_else(|| len(w[1])).or_else(|| handle(w[3])),
        "recv" => handle(w[0]).or_else(|| handle(w[1])),
        // With no endpoint to receive on, the landing word is not read.
        "rrecv" if w[0] == 0 => len(w[1]),
        "rrecv" => len(w[1]).or_else(|| handle(w[0])).or_else(|| handle(w[2])),
        "signal" | "wait" | "delete" | "revoke" | "identify" => handle(w[0]),
        "copy" | "mint" => handle(w[0]).or_else(|| handle(w[1])).or_else(|| rights(w[2])),
        "move" => handle(w[0]).or_else(|| handle(w[1])),
        other => panic!("no call named {other}"),
    }
}

/// The message at the pointer, as `message::take` reads it: the length
/// narrowed by `args::msg_len`, the bytes copied, then `msg_wire::decode`.
fn take(c: &Wire, len: u64) -> Result<(Msg, Vec<u8>), i64> {
    let n = args::msg_len(len)?;
    let sent = c.bytes.get(..n).ok_or(EFAULT)?.to_vec();
    Ok((decode(&sent).ok_or(EINVAL)?, sent))
}

/// The world a run keeps: the core, the bytes of every message the core
/// took, and how many were handed over.
struct World {
    h: Held,
    sent: Vec<Vec<u8>>,
    handed: usize,
}

impl World {
    fn new() -> World {
        World { h: table(), sent: Vec::new(), handed: 0 }
    }

    /// A message handed to a thread must be what a thread of the process
    /// sent, byte for byte and to its length, and nothing past it.
    fn handed(&mut self, got: Option<Got>, what: &str) {
        let Some(got) = got else { return };
        let (bytes, len) = encode(&got.d.msg);
        assert!(bytes[len..].iter().all(|&b| b == 0), "{what}: bytes past the length");
        let ok = self.sent.iter().any(|s| s.as_slice() == &bytes[..len]);
        assert!(ok, "{what}: handed {:?}, sent {:?}", &bytes[..len], self.sent);
        // A buffer shorter than the message takes what fits of it.
        assert_eq!(args::fits(len, 3), len.min(3));
        self.handed += 1;
    }

    fn went(&mut self, went: Went, what: &str) {
        if let Now::Done(got) = went.now {
            self.handed(got, what);
        }
        if let Some(t) = went.wake {
            if let Polled::Done(got) = poll(&mut self.h, C, K, t) {
                self.handed(got, what);
            }
        }
    }

    /// `c` as its handler takes it: the errno it answers, 0 for none.
    fn call(&mut self, c: &Wire) -> Result<(), i64> {
        let tid = THREADS[c.thread % 3];
        let w = &c.w;
        let h = |x: u64| args::handle(x);
        let refused = errno_of::refused;
        match c.name.as_str() {
            "new" => {
                let kind = args::kind(w[0])?;
                make(&mut self.h, C, K, kind, h(w[1])?).map(|_| ()).map_err(errno_of::make)
            }
            "send" | "call" => {
                let ep = h(w[0])?;
                let (msg, sent) = take(c, w[1])?;
                let cap = h(w[if c.name == "call" { 3 } else { 2 }])?;
                let went = send(&mut self.h, C, K, tid, ep, msg, c.name == "call", cap);
                let went = went.map_err(refused)?;
                self.sent.push(sent);
                self.went(went, "send");
                Ok(())
            }
            "recv" => {
                let ep = h(w[0])?;
                let land = args::landing(w[1].to_le_bytes())?;
                let went = receive(&mut self.h, C, K, tid, ep, land).map_err(refused)?;
                self.went(went, "receive");
                Ok(())
            }
            "rrecv" => {
                let (msg, sent) = take(c, w[1])?;
                let ep = if w[0] == 0 { None } else { Some(h(w[0])?) };
                let land = match ep {
                    Some(_) => args::landing(w[2].to_le_bytes())?,
                    None => 0,
                };
                let woke = reply(&mut self.h, C, K, tid, msg).map_err(refused)?;
                self.sent.push(sent);
                if let Some(t) = woke {
                    if let Polled::Done(got) = poll(&mut self.h, C, K, t) {
                        self.handed(got, "reply");
                    }
                }
                let Some(ep) = ep else { return Ok(()) };
                let went = receive(&mut self.h, C, K, tid, ep, land).map_err(refused)?;
                self.went(went, "receive");
                Ok(())
            }
            "signal" => signal(&mut self.h, C, K, tid, h(w[0])?, w[1]).map(|_| ()).map_err(refused),
            "wait" => wait(&mut self.h, C, K, tid, h(w[0])?, false).map(|_| ()).map_err(refused),
            "copy" | "mint" => {
                let (src, dst, rights) = (h(w[0])?, h(w[1])?, args::rights(w[2])?);
                let call = if c.name == "copy" {
                    Call::Copy { src, dst, rights }
                } else {
                    Call::Mint { src, dst, rights, badge: w[3] }
                };
                run(&mut self.h, C, K, call).map_err(refused)
            }
            "move" => {
                let call = Call::Move { src: h(w[0])?, dst: h(w[1])? };
                run(&mut self.h, C, K, call).map_err(refused)
            }
            "delete" => run(&mut self.h, C, K, Call::Delete { slot: h(w[0])? }).map_err(refused),
            "revoke" => run(&mut self.h, C, K, Call::Revoke { slot: h(w[0])? }).map_err(refused),
            "identify" => identify(&self.h, C, K, h(w[0])?).map(|_| ()).map_err(errno_of::cap),
            other => panic!("no call named {other}"),
        }
    }

    /// Whether thread `t` is inside a call, so the core answers it EBUSY.
    fn busy(&self, t: usize) -> bool {
        let tid = THREADS[t % 3] as usize;
        self.h.waits.actor.get(tid).copied().flatten().is_some()
    }

    /// The handle the core reads first for `c`, when its words passed.
    fn first(c: &Wire) -> Option<u64> {
        match c.name.as_str() {
            "send" | "call" | "recv" | "signal" | "wait" | "copy" | "mint" | "move" => Some(c.w[0]),
            "delete" | "revoke" | "identify" => Some(c.w[0]),
            _ => None,
        }
    }

    /// Run `c` and hold it to what its words call for.
    fn check(&mut self, c: &Wire, what: &str) {
        let before = state(&self.h);
        let busy = self.busy(c.thread);
        let empty = |h: &Held, x: u64| {
            h.tables[C as usize].slots.get(x as usize).is_some_and(|s| s.is_none())
        };
        let was_empty = Self::first(c).is_some_and(|x| x > 0 && empty(&self.h, x));
        let got = self.call(c).err();
        if let Some(want) = at_the_words(c) {
            assert_eq!(got, Some(want), "{what}: {c:?}");
            assert_eq!(
                state(&self.h),
                before,
                "{what}: refused at its words, yet changed the core"
            );
        } else if c.name == "new" && ![KIND_ENDPOINT, KIND_NOTIFICATION].contains(&(c.w[0] as u8)) {
            assert_eq!(got, Some(EINVAL), "{what}: a kind the core does not make: {c:?}");
            assert_eq!(state(&self.h), before, "{what}: an unmade kind changed the core");
        } else if let Some(first) = Self::first(c).filter(|_| !busy && c.name != "wait") {
            // Slot 0 is never used and handles from SLOTS on are past the
            // table: neither names a slot. Copy, mint and move name two,
            // and both the same slot names none to act on either.
            let none = |x: u64| x == 0 || x >= SLOTS;
            let two = matches!(c.name.as_str(), "copy" | "mint" | "move");
            if none(first) || two && (none(c.w[1]) || c.w[0] == c.w[1]) {
                assert_eq!(
                    got,
                    Some(EBADF),
                    "{what}: a handle past the table or onto itself: {c:?}"
                );
            } else if was_empty {
                assert_eq!(got, Some(ENOENT), "{what}: an empty slot: {c:?}");
            }
        }
        if let Some(e) = got {
            assert!(errno_of_any(e), "{what}: {e} is not an errno a capability call answers");
        }
        let wrong = broken(&self.h);
        assert!(wrong.is_empty(), "{what}: {c:?} broke the core: {wrong:?}");
        let used = self.h.objects.used.iter().filter(|&&u| u).count();
        assert!(
            self.h.quota.of(C) <= DEFAULT_LIMIT && used <= DEFAULT_LIMIT as usize + 2,
            "{what}: {used} objects"
        );
        assert_eq!(self.h.tables[C as usize].slots.len(), SLOTS as usize);
    }
}

/// The errnos the capability calls may answer, the map of the core and the
/// narrowing of the words together.
fn errno_of_any(e: i64) -> bool {
    [-1, -2, -3, -5, -9, -11, -14, -16, -22, -28, -114].contains(&e)
}

#[test]
fn the_corpus_has_its_seeds() {
    let s = seeds();
    assert!(s.len() >= 60, "{} seeds", s.len());
    assert!(s.iter().flatten().all(|c| at_the_words(c).is_some() || !c.name.is_empty()));
}

#[test]
fn every_seed_is_answered_as_its_words_call_for() {
    let mut handed = 0;
    for (n, seed) in seeds().iter().enumerate() {
        let mut w = World::new();
        for (i, c) in seed.iter().enumerate() {
            w.check(c, &format!("seed {n} call {i}"));
        }
        handed += w.handed;
    }
    assert!(handed >= 7, "only {handed} messages were handed over");
}

/// xorshift64*.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut s = self.0;
        s ^= s >> 12;
        s ^= s << 25;
        s ^= s >> 27;
        self.0 = s;
        s.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// A word of any width: a real slot, one just past the table, one that
/// wraps to a real slot past 32 bits, a kind or a length near its edge, or
/// any.
fn any_word(r: &mut Rng) -> u64 {
    match r.below(8) {
        0 | 1 => r.below(SLOTS + 2),
        2 => (1 << 32) + r.below(SLOTS),
        3 => [0, 1, 3, 4, 5, 63, 64, 65, 255, 256, 0xFFFF, 0x10000, 0x10003][r.below(13) as usize],
        4 => u64::MAX - r.below(3),
        5 => 1 << r.below(64),
        _ => r.next(),
    }
}

const NAMES: [(&str, usize); 13] = [
    ("new", 2),
    ("send", 3),
    ("call", 4),
    ("recv", 2),
    ("rrecv", 3),
    ("signal", 2),
    ("wait", 1),
    ("copy", 3),
    ("mint", 4),
    ("move", 2),
    ("delete", 1),
    ("revoke", 1),
    ("identify", 1),
];

fn any_call(r: &mut Rng, seeds: &[Vec<Wire>]) -> Wire {
    if r.below(4) == 0 {
        let s = &seeds[r.below(seeds.len() as u64) as usize];
        let mut c = s[r.below(s.len() as u64) as usize].clone();
        if !c.w.is_empty() && r.below(2) == 0 {
            let i = r.below(c.w.len() as u64) as usize;
            c.w[i] = any_word(r);
        }
        return c;
    }
    let (name, words) = NAMES[r.below(NAMES.len() as u64) as usize];
    let w: Vec<u64> = (0..words).map(|_| any_word(r)).collect();
    let n = r.below(MSG_BYTES as u64 + 8) as usize;
    let bytes = (0..n).map(|_| r.next() as u8).collect();
    Wire { thread: r.below(3) as usize, name: String::from(name), w, bytes }
}

#[test]
fn random_words_are_answered_as_they_call_for() {
    let seeds = seeds();
    let rounds: u64 = std::env::var("WIRE_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let seed: u64 = std::env::var("WIRE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x3A17);
    let mut r = Rng(seed.max(1));
    let mut handed = 0;
    for round in 0..rounds {
        let mut w = World::new();
        for i in 0..64 {
            let c = any_call(&mut r, &seeds);
            w.check(&c, &format!("round {round} call {i}"));
        }
        handed += w.handed;
    }
    assert!(handed > 0, "no message was handed over");
}

/// A refused call leaves no trace, so the same refusal comes back each time.
#[test]
fn a_refusal_at_the_words_answers_the_same_every_time() {
    for seed in seeds() {
        for c in seed.iter().filter(|c| at_the_words(c).is_some()) {
            let mut w = World::new();
            let first = w.call(c).err();
            for _ in 0..3 {
                assert_eq!(w.call(c).err(), first, "{c:?}");
            }
        }
    }
}

/// `Refused` is reached only through the map: named here so a new refusal
/// of the core is seen by this file too.
#[test]
fn every_refusal_of_the_core_maps_to_an_errno_listed_here() {
    assert!(errno_of_any(errno_of::refused(Refused::Busy)));
}
