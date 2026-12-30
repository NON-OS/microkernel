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
//! The order of a raise or a close, the focus questions of the input router
//! and the notices, as the window manager loop runs them (server/runner/
//! run.rs), in a model built from the real pieces: questions_first, the
//! pending notices, the owed KEYS notices and the notice rules. Every
//! ordering of raises, closes and questions up to six long is served with
//! every pattern of full inboxes, a hung program among them whose inbox
//! never takes anything. In each: a question is answered from the focus
//! after every request before it and before any request after it, so it
//! waits behind no more than the request being served; the work between
//! two reads of the queue is bounded by what was new and what was waiting;
//! and once inboxes take again every subscriber hears the latest focus.

use std::collections::VecDeque;

use crate::focus::model::FocusedRef;
use crate::focus::notice::{focus_notice, keys_notices};
use crate::focus::owed_keys::{Owed, OwedKeys, OWED_MAX};
use crate::protocol::notify_send::Sent;
use crate::protocol::pending_notices::{Notice, Pending, PENDING_MAX};
use crate::protocol::questions_first::{questions_first, Took};
use crate::protocol::{encode_notify, NOTIFY_KIND_FOCUSED, NOTIFY_LEN};

const RUN: &str = include_str!("../../capsule_wm/src/server/runner/run.rs");

/// Window owners; the last is a hung program.
const OWNERS: [u32; 3] = [40, 41, 42];
const HUNG: u32 = 42;
/// Subscribers: the input router and the desktop shell.
const SUBS: [u32; 2] = [7, 52];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Msg {
    Raise(u32),
    Close(u32),
    Question(usize),
}

fn at(owner: u32) -> Option<FocusedRef> {
    Some(FocusedRef { owner_pid: owner, window_id: owner + 1000 })
}

/// Every ordering of the alphabet up to `len` long.
fn orderings(len: usize) -> Vec<Vec<Msg>> {
    let mut alphabet: Vec<Msg> = Vec::new();
    for &o in &OWNERS {
        alphabet.push(Msg::Raise(o));
        alphabet.push(Msg::Close(o));
    }
    alphabet.push(Msg::Question(0));
    let mut all = vec![Vec::new()];
    let mut out = Vec::new();
    for _ in 0..len {
        let mut next = Vec::new();
        for seq in &all {
            for m in &alphabet {
                let mut s: Vec<Msg> = seq.clone();
                s.push(*m);
                next.push(s);
            }
        }
        out.extend(next.iter().cloned());
        all = next;
    }
    // Number the questions in the order they were asked.
    for seq in out.iter_mut() {
        let mut q = 0;
        for m in seq.iter_mut() {
            if let Msg::Question(_) = m {
                *m = Msg::Question(q);
                q += 1;
            }
        }
    }
    out
}

/// The focus after `m`, as the handlers leave it.
fn apply(focus: Option<FocusedRef>, m: Msg) -> Option<FocusedRef> {
    match m {
        Msg::Raise(o) => at(o),
        Msg::Close(o) if focus == at(o) => None,
        _ => focus,
    }
}

/// Inboxes: `full_turns` turns full for each receiver (u32::MAX: never takes).
struct Inboxes {
    full_turns: Vec<(u32, u32)>,
    turn: u32,
    got: Vec<(u32, [u8; NOTIFY_LEN])>,
    sends: usize,
}

impl Inboxes {
    fn send(&mut self, to: u32, frame: &[u8; NOTIFY_LEN]) -> Sent {
        self.sends += 1;
        let full = self.full_turns.iter().find(|(p, _)| *p == to).map_or(0, |(_, t)| *t);
        if to == HUNG || self.turn < full {
            Sent::Again
        } else {
            self.got.push((to, *frame));
            Sent::Done
        }
    }
}

struct Outcome {
    /// Served requests and answered questions, in the order the loop did them.
    timeline: Vec<Msg>,
    /// The turn of the loop each was served or answered in.
    turns: Vec<u32>,
    answers: Vec<(usize, Option<FocusedRef>)>,
    focus: Option<FocusedRef>,
    inboxes: Inboxes,
}

/// The run loop of the window manager, modelled with the real pieces.
fn serve(seq: &[Msg], full_turns: Vec<(u32, u32)>) -> Outcome {
    let mut queue: VecDeque<Msg> = seq.iter().copied().collect();
    let mut held: Option<Msg> = None;
    let mut focus: Option<FocusedRef> = None;
    let (mut owed, mut pending) = (OwedKeys::new(), Pending::new());
    let mut inboxes = Inboxes { full_turns, turn: 0, got: Vec::new(), sends: 0 };
    let (mut timeline, mut answers, mut turns) = (Vec::new(), Vec::new(), Vec::new());
    for _turn in 0..64 {
        inboxes.turn += 1;
        let receivers = SUBS.iter().chain(OWNERS.iter());
        let waiting: usize = receivers.map(|&r| pending.waiting_for(r)).sum();
        let start = inboxes.sends;
        // Owed and pending notices offered again, once each.
        owed.offer_again(|n| {
            let mut f = [0u8; NOTIFY_LEN];
            encode_notify(&mut f, 9, n.owner_pid, n.window_id, n.has as u32, 0);
            inboxes.send(n.owner_pid, &f) == Sent::Again
        });
        assert!(inboxes.sends - start <= OWED_MAX, "each owed tried once");
        let before = inboxes.sends;
        let mut gone = [0u32; 4];
        let _ = pending.offer_again(|n| inboxes.send(n.to, &n.frame), &mut gone);
        assert!(inboxes.sends - before <= waiting, "each waiting tried once at most");
        let before = inboxes.sends;
        let Some(m) = held.take().or_else(|| queue.pop_front()) else {
            continue;
        };
        timeline.push(m);
        turns.push(inboxes.turn);
        let was = focus;
        focus = apply(focus, m);
        if let Msg::Question(q) = m {
            answers.push((q, focus));
        }
        let mut asked: Vec<Msg> = Vec::new();
        let _ = questions_first(
            &mut held,
            &mut queue,
            |q: &mut VecDeque<Msg>| match q.pop_front() {
                None => Took::Empty,
                Some(m) => Took::Message(m, matches!(m, Msg::Question(_))),
            },
            |_, m| asked.push(*m),
        );
        for m in asked {
            let Msg::Question(q) = m else { unreachable!() };
            timeline.push(m);
            turns.push(inboxes.turn);
            answers.push((q, focus));
        }
        for (owner_pid, window_id, has) in keys_notices(was, focus).into_iter().flatten() {
            let mut f = [0u8; NOTIFY_LEN];
            encode_notify(&mut f, 9, owner_pid, window_id, has as u32, 0);
            owed.tell(Owed { owner_pid, window_id, has }, |_| {
                inboxes.send(owner_pid, &f) == Sent::Again
            });
        }
        if let Some((pid, win)) = focus_notice(was, focus) {
            let mut frame = [0u8; NOTIFY_LEN];
            encode_notify(&mut frame, NOTIFY_KIND_FOCUSED, pid, win, 0, 0);
            for to in SUBS {
                let _ = pending.send(Notice { to, frame }, |n| inboxes.send(n.to, &n.frame));
            }
        }
        // Bounded: each waiting notice once, two KEYS notices, a focus notice
        // to each subscriber; nothing is tried twice in a turn.
        assert!(inboxes.sends - before <= 2 + SUBS.len(), "bounded work in a turn");
    }
    Outcome { timeline, turns, answers, focus, inboxes }
}

fn patterns() -> Vec<Vec<(u32, u32)>> {
    let mut out = Vec::new();
    for router in [0, 1, 3, 70] {
        for shell in [0, 2, 70] {
            for owner in [0, 2] {
                out.push(vec![(7, router), (52, shell), (40, owner), (41, owner)]);
            }
        }
    }
    out
}

#[test]
fn every_question_is_answered_in_its_place_whatever_inbox_is_full() {
    let seqs = orderings(5);
    let pats = patterns();
    let mut served = 0usize;
    for seq in &seqs {
        let mut want_focus = None;
        let mut want = Vec::new();
        for &m in seq {
            want_focus = apply(want_focus, m);
            if let Msg::Question(q) = m {
                want.push((q, want_focus));
            }
        }
        for pat in &pats {
            let out = serve(seq, pat.clone());
            assert_eq!(out.timeline, *seq, "served in queue order: {seq:?}");
            assert!(out.answers == want, "answered from the focus in its place: {seq:?} {pat:?}");
            assert!(out.focus == want_focus, "{seq:?}");
            // A question behind a request is answered in the turn of that
            // request, before the loop reads the queue to wait again.
            for i in 1..seq.len() {
                if matches!(seq[i], Msg::Question(_)) {
                    assert_eq!(out.turns[i], out.turns[i - 1], "in the same turn: {seq:?}");
                }
            }
            served += 1;
        }
    }
    assert!(served > 100_000, "{served} runs");
}

#[test]
fn every_subscriber_hears_the_latest_focus_once_its_inbox_takes() {
    for seq in orderings(4) {
        let (mut f, mut moved) = (None, false);
        for &m in &seq {
            let was = f;
            f = apply(f, m);
            moved |= was != f;
        }
        if !moved {
            continue;
        }
        let latest = f.map_or((0, 0), |r| (r.owner_pid, r.window_id));
        for pat in patterns() {
            let out = serve(&seq, pat.clone());
            for to in SUBS {
                let full = pat.iter().find(|(p, _)| *p == to).map_or(0, |(_, t)| *t);
                if full >= 60 {
                    continue;
                }
                let word = |f: &[u8; NOTIFY_LEN], at: usize| {
                    u32::from_le_bytes([f[at], f[at + 1], f[at + 2], f[at + 3]])
                };
                let last = out
                    .inboxes
                    .got
                    .iter()
                    .rev()
                    .find(|(p, f)| *p == to && word(f, 8) == NOTIFY_KIND_FOCUSED)
                    .map(|(_, f)| (word(f, 12), word(f, 16)));
                assert_eq!(last, Some(latest), "{to} hears the latest: {seq:?} {pat:?}");
            }
        }
    }
}

#[test]
fn a_hung_program_delays_no_one_and_waits_bounded() {
    let mut pending = Pending::new();
    let mut tries = 0;
    for i in 0..(PENDING_MAX as u32 * 3) {
        let mut frame = [0u8; NOTIFY_LEN];
        encode_notify(&mut frame, 1, i, i, 0, 0);
        let _ = pending.send(Notice { to: HUNG, frame }, |_| {
            tries += 1;
            Sent::Again
        });
    }
    assert_eq!(tries, 1, "behind its first, the rest wait without a try");
    assert_eq!(pending.waiting_for(HUNG), PENDING_MAX, "bounded");
    assert_eq!(pending.given_way, PENDING_MAX as u32 * 2);
    let mut frame = [0u8; NOTIFY_LEN];
    encode_notify(&mut frame, 1, 1, 1, 0, 0);
    let mut sent_to = Vec::new();
    let _ = pending.send(Notice { to: 7, frame }, |n| {
        sent_to.push(n.to);
        Sent::Done
    });
    assert_eq!(sent_to, vec![7], "another receiver is sent to at once");
    let mut offered = 0;
    let _ = pending.offer_again(
        |_| {
            offered += 1;
            Sent::Again
        },
        &mut [0; 4],
    );
    assert_eq!(offered, 1, "a full receiver is tried once a turn, not once a notice");
}

#[test]
fn the_loop_answers_questions_before_it_tells_and_never_yields() {
    for step in ["sweep_dead(&mut ctx);", "dispatch(&mut ctx, sender_pid, req, body, &mut tx);"] {
        let at = RUN.find(step).expect(step);
        let after = RUN[at + step.len()..].trim_start();
        assert!(
            after.starts_with("answer_waiting(&mut ctx, &mut held, &mut ahead, &mut tx);"),
            "{step}"
        );
        let told = after.find("tell_if_moved(&mut ctx, was);").expect("told after");
        assert!(told < 80, "{step}: told right after the questions");
    }
    let server =
        std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_wm/src/server"));
    let mut stack = vec![server.expect("readable").flatten().map(|e| e.path()).collect::<Vec<_>>()];
    while let Some(paths) = stack.pop() {
        for p in paths {
            if p.is_dir() {
                stack.push(std::fs::read_dir(&p).unwrap().flatten().map(|e| e.path()).collect());
            } else if p.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&p).unwrap();
                assert!(!text.contains("mk_yield"), "{} waits in a loop of yields", p.display());
            }
        }
    }
}
