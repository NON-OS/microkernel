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

//! Every refusal a program can get from an object call, reached through the
//! core and not listed by hand: the calls are made on random tables with
//! good and bad callers, handles, kinds, rights and threads, each refusal is
//! read through the errno map of the kernel (errno_of), and each errno a
//! call answers must have the words of that call in nonos_libc
//! (call_refusal) and a row in the errno table of the page of that call
//! (docs/kernel/object-capabilities-table.md, -ipc.md). Every errno is one
//! the kernel defines (errnos.rs). Each refusal of the core is reached but
//! those UNREACHED names, with why.

use std::collections::{BTreeMap, BTreeSet};

use super::core_rule::ipc::{Msg, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::look::identify;
use super::core_rule::make::{make, MakeError, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{signal, wait};
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, CapError, Handle, Pid};

#[path = "../../../libc/src/caps/call_refusal.rs"]
mod call_refusal;
#[path = "../../../../src/syscall/microkernel/capability/errno_of.rs"]
mod errno_of;
#[path = "../../../libc/src/caps/refusal_words.rs"]
mod refusal_words;

use call_refusal::{call_refusal, ObjectCall, ObjectCall::*};

const BARE: &str = "the call was refused";
const ERRNOS: &str = include_str!("../../../../src/syscall/microkernel/errnos.rs");
/// The errno the capability calls alone answer, kept beside their map.
const ERRNO_OF: &str = include_str!("../../../../src/syscall/microkernel/capability/errno_of.rs");
const TABLE_PAGE: &str = include_str!("../../../../docs/kernel/object-capabilities-table.md");
const IPC_PAGE: &str = include_str!("../../../../docs/kernel/object-capabilities-ipc.md");

/// Not reached here. Every one of the 65,536 object indexes live, a step
/// clock run out, and a derivation index broken twice need a table or a
/// clock no run fills. A thread inside a call is refused Busy as it enters
/// (rendezvous::enter) before the IPC rule can find it not running, and
/// both are EBUSY. Mint refuses only kinds a program cannot hold: make
/// makes endpoints and notifications, and both take a badge.
const UNREACHED: [&str; 6] = [
    "Full",
    "Cap(ClockExhausted)",
    "Ipc(ClockExhausted)",
    "Cap(IndexBroken)",
    "Ipc(NotRunning)",
    "Cap(NotMintable)",
];

/// Process 1 has room to reach its object quota; 3 admits no class; 4 has
/// no table.
const PIDS: [Pid; 4] = [1, 2, 3, 4];
const ROOMY: usize = 80;
const SLOTS: usize = 8;

fn key(p: Pid) -> usize {
    0x1000 * p as usize
}

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The name the kernel gives each errno value (ERRNO_X is EX).
fn names() -> BTreeMap<i64, String> {
    ERRNOS
        .lines()
        .chain(ERRNO_OF.lines())
        .filter_map(|l| {
            let l = l.trim();
            l.strip_prefix("pub const ERRNO_").or_else(|| l.strip_prefix("pub(super) const ERRNO_"))
        })
        .filter_map(|l| {
            let (name, rest) = l.split_once(": i64 = ")?;
            Some((rest.trim_end_matches(';').parse().ok()?, format!("E{name}")))
        })
        .collect()
}

/// The errnos of the Errors table of a page.
fn rows(page: &str) -> BTreeSet<String> {
    let at = page.find("## Errors").expect("an Errors section");
    page[at..]
        .lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .filter_map(|l| l.split_once('`').map(|(n, _)| n.to_string()))
        .collect()
}

fn page_of(call: ObjectCall) -> &'static str {
    match call {
        Send | Call | Receive | Reply | ReplyReceive | Signal | Wait => IPC_PAGE,
        _ => TABLE_PAGE,
    }
}

/// What the run saw: per call the errnos it answered, and every refusal of
/// the core by name.
#[derive(Default)]
struct Seen {
    answers: BTreeMap<String, BTreeSet<i64>>,
    calls: BTreeMap<String, ObjectCall>,
    refusals: BTreeSet<String>,
}

impl Seen {
    fn note(&mut self, call: ObjectCall, why: String, errno: i64) {
        self.answers.entry(format!("{call:?}")).or_default().insert(errno);
        self.calls.insert(format!("{call:?}"), call);
        self.refusals.insert(why);
    }

    fn refused(&mut self, call: ObjectCall, e: Refused) {
        let why = match e {
            Refused::Cap(c) => format!("Cap({c:?})"),
            Refused::Ipc(i) => format!("Ipc({i:?})"),
            Refused::Busy => "Busy".to_string(),
        };
        self.note(call, why, errno_of::refused(e));
    }
}

fn world(r: &mut Rng) -> Held {
    let mut h = Held::new(0, 0);
    for p in PIDS {
        let mask = if p == 3 { 0 } else { 1 << CLASS_IPC };
        let cap = if p == 1 { ROOMY } else { SLOTS };
        if p != 4 {
            open(&mut h, p, key(p), mask, cap);
            for t in 0..2 {
                join(&mut h, p, key(p), 10 * p + t);
            }
        }
    }
    for _ in 0..12 {
        let p = [1, 2][r.next(2)];
        let _ = make(&mut h, p, key(p), [3, 4][r.next(2)], 1 + r.next(SLOTS - 1) as Handle);
    }
    h
}

/// Process 1 makes into every slot it has, past its object quota.
fn fill(h: &mut Held, seen: &mut Seen) {
    for at in 1..ROOMY as Handle {
        if let Err(e) = make(h, 1, key(1), [3, 4][at as usize % 2], at) {
            let why = match e {
                MakeError::Cap(c) => format!("Cap({c:?})"),
                other => format!("{other:?}"),
            };
            seen.note(New, why, errno_of::make(e));
        }
    }
}

/// One call of a random kind, by a random caller, on random arguments.
fn step(h: &mut Held, r: &mut Rng, seen: &mut Seen) {
    let p = PIDS[r.next(PIDS.len())];
    let k = if r.next(10) == 0 { key(p) + 1 } else { key(p) };
    let tid = if r.next(12) == 0 { 99 } else { 10 * p + r.next(2) as Pid };
    let span = if p == 1 { ROOMY + 2 } else { SLOTS + 2 };
    let mut at = || r.next(span) as Handle;
    let (a, b) = (at(), at());
    let rights = [RIGHT_SEND, RIGHT_RECV, RIGHT_GRANT, 0b111, 0b1000][r.next(5)];
    let badge = r.next(3) as u64;
    let msg = Msg::EMPTY;
    match r.next(16) {
        0 => {
            let kind = [3, 4, 7][r.next(3)];
            if let Err(e) = make(h, p, k, kind, a) {
                let why = match e {
                    MakeError::Cap(c) => format!("Cap({c:?})"),
                    other => format!("{other:?}"),
                };
                seen.note(New, why, errno_of::make(e));
            }
        }
        1 | 2 => {
            let call = r.next(2) == 0;
            let carry = if r.next(3) == 0 { b } else { 0 };
            if let Err(e) = send(h, p, k, tid, a, msg, call, carry) {
                seen.refused(if call { Call } else { Send }, e);
            }
        }
        3 => {
            if let Err(e) = receive(h, p, k, tid, a, b) {
                seen.refused(Receive, e);
            }
        }
        4 => {
            if let Err(e) = reply(h, p, k, tid, msg) {
                seen.refused(Reply, e);
            }
        }
        5 => match reply(h, p, k, tid, msg) {
            Err(e) => seen.refused(ReplyReceive, e),
            Ok(_) => {
                if let Err(e) = receive(h, p, k, tid, a, b) {
                    seen.refused(ReplyReceive, e);
                }
            }
        },
        6 => {
            if let Err(e) = signal(h, p, k, tid, a, 1 << r.next(4)) {
                seen.refused(Signal, e);
            }
        }
        7 => {
            if let Err(e) = wait(h, p, k, tid, a, r.next(2) == 0) {
                seen.refused(Wait, e);
            }
            h.waits.unlist(tid);
        }
        8 | 9 | 10 | 11 | 12 => {
            let (call, c) = match r.next(5) {
                0 => (Copy, Call::Copy { src: a, dst: b, rights }),
                1 => (Mint, Call::Mint { src: a, dst: b, rights, badge }),
                2 => (Move, Call::Move { src: a, dst: b }),
                3 => (Delete, Call::Delete { slot: a }),
                _ => (Revoke, Call::Revoke { slot: a }),
            };
            if let Err(e) = run(h, p, k, c) {
                seen.refused(call, e);
            }
        }
        13 => {
            if let Err(c) = identify(h, p, k, a) {
                seen.note(Identify, format!("Cap({c:?})"), errno_of::cap(c));
            }
        }
        14 => {
            let _ = poll(h, p, key(p), tid);
        }
        _ => {
            let _ = give_up(h, p, key(p), tid);
        }
    }
}

#[test]
fn every_refusal_a_call_reaches_has_one_defined_errno_its_words_and_its_row() {
    let names = names();
    let mut seen = Seen::default();
    for seed in 1..=64u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut h = world(&mut r);
        if seed % 8 == 0 {
            fill(&mut h, &mut seen);
        }
        for _ in 0..4_000 {
            step(&mut h, &mut r, &mut seen);
        }
    }
    let mut faults = Vec::new();
    for (call, errnos) in &seen.answers {
        let c = seen.calls[call];
        let page = rows(page_of(c));
        for &e in errnos {
            let Some(name) = names.get(&e) else {
                faults.push(format!("{call}: {e} is no errno the kernel defines"));
                continue;
            };
            if call_refusal(c, e) == BARE {
                faults.push(format!("{call}: {name} has no words in nonos_libc"));
            }
            if !page.contains(name) {
                faults.push(format!("{call}: {name} has no row in the errno table of its page"));
            }
        }
    }
    let missed: Vec<_> = all_refusals()
        .into_iter()
        .filter(|w| !seen.refusals.contains(w) && !UNREACHED.contains(&w.as_str()))
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
    assert!(missed.is_empty(), "refusals no call reached: {missed:?}");
    for call in [New, Send, Call, Receive, Reply, ReplyReceive, Signal, Wait] {
        assert!(seen.answers.contains_key(&format!("{call:?}")), "{call:?} was never refused");
    }
    for call in [Copy, Mint, Move, Delete, Revoke, Identify] {
        assert!(seen.answers.contains_key(&format!("{call:?}")), "{call:?} was never refused");
    }
}

/// Every refusal the core can give an object call, by the name `Seen`
/// records it under.
fn all_refusals() -> Vec<String> {
    use super::core_rule::ipc::IpcError::*;
    let caps = [
        CapError::NoCaller,
        CapError::BadHandle,
        CapError::Empty,
        CapError::Occupied,
        CapError::RightsGrow,
        CapError::AlreadyBadged,
        CapError::NotMintable,
        CapError::ClassDenied,
        CapError::ClockExhausted,
        CapError::IndexBroken,
    ];
    let ipcs = [
        NotRunning,
        BadHandle,
        Empty,
        NotEndpoint,
        NotNotification,
        NoRight,
        OwesReply,
        NoCaller,
        NoReceiver,
        NoLanding,
        ClockExhausted,
    ];
    let mut all: Vec<String> = caps.iter().map(|c| format!("Cap({c:?})")).collect();
    all.extend(ipcs.iter().map(|i| format!("Ipc({i:?})")));
    all.extend(["Busy", "NotMade", "Full", "Quota"].map(String::from));
    all
}

// Exhaustive, so a refusal added to the core fails to build here until
// all_refusals lists it.
const _: fn(CapError) = |c| match c {
    CapError::NoCaller
    | CapError::BadHandle
    | CapError::Empty
    | CapError::Occupied
    | CapError::RightsGrow
    | CapError::AlreadyBadged
    | CapError::NotMintable
    | CapError::ClassDenied
    | CapError::ClockExhausted
    | CapError::IndexBroken => {}
};
const _: fn(super::core_rule::ipc::IpcError) = |i| {
    use super::core_rule::ipc::IpcError::*;
    match i {
        NotRunning | BadHandle | Empty | NotEndpoint | NotNotification | NoRight | OwesReply
        | NoCaller | NoReceiver | NoLanding | ClockExhausted => {}
    }
};
const _: fn(Refused, MakeError) = |e, m| {
    match e {
        Refused::Cap(_) | Refused::Ipc(_) | Refused::Busy => {}
    }
    match m {
        MakeError::Cap(_) | MakeError::NotMade | MakeError::Full | MakeError::Quota => {}
    }
};
