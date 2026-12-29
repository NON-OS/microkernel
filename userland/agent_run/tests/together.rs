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

//! Several asks answered from sessions open at the same time, against a
//! stand-in engine.tide that holds a set number of sessions: each answer
//! comes a few bytes a poll, so the asks open together are seen to share
//! the polls, and an engine with room for fewer answers the rest after.

use std::collections::BTreeMap;

use agent_run::tide::{Clock, Tide, Tokenizer, Wire};
use tide_abi::{
    errno, read, write, write_failure, Body, CpuClass, EndState, Frame, Handle, ModelInfo, Op,
    OpenSession, Poll, Priority, Status, Submit, TokensReply,
};

/// The stand-in engine: at most `room` sessions open, each answering its
/// prompt turned to upper case, `chunk` bytes a poll.
struct Engine {
    room: usize,
    chunk: usize,
    full: i32,
    model_gone: bool,
    next: u64,
    open: BTreeMap<u64, Vec<u32>>,
    most_open: usize,
    priorities: Vec<Priority>,
    /// The session each poll named, in order.
    polled: Vec<u64>,
    closed: Vec<u64>,
    models_closed: Vec<u64>,
}

impl Engine {
    fn new(room: usize) -> Engine {
        Engine {
            room,
            chunk: 2,
            full: errno::EBUSY,
            model_gone: false,
            next: 1,
            open: BTreeMap::new(),
            most_open: 0,
            priorities: vec![],
            polled: vec![],
            closed: vec![],
            models_closed: vec![],
        }
    }
}

impl Wire for Engine {
    fn call(&mut self, request: &[u8], reply: &mut [u8], _ms: u32) -> Result<usize, &'static str> {
        let msg = read(request).expect("a frame engine.tide reads");
        let op = msg.frame.op;
        let mut r = msg.body;
        let ok = Frame::reply(op, 0);
        Ok(match op {
            Op::OpenModel if self.model_gone => write_failure(reply, op, errno::ENOENT).unwrap(),
            Op::OpenModel => {
                let m = ModelInfo {
                    handle: 3,
                    n_layers: 28,
                    n_vocab: 256,
                    n_ctx_max: 4096,
                    n_experts: 0,
                    n_experts_used: 0,
                    layer_bytes_max: 1,
                    resident_bytes: 1,
                    streamed: false,
                    cpu_class: CpuClass::Scalar,
                };
                write(reply, ok, &m, &[]).unwrap()
            }
            Op::OpenSession => {
                let o = OpenSession::get(&mut r).unwrap();
                if self.open.len() >= self.room {
                    return Ok(write_failure(reply, op, self.full).unwrap());
                }
                self.priorities.push(o.priority);
                let id = self.next;
                self.next += 1;
                self.open.insert(id, vec![]);
                self.most_open = self.most_open.max(self.open.len());
                write(reply, ok, &Handle { id }, &[]).unwrap()
            }
            Op::Submit => {
                let s = Submit::get(&mut r).unwrap();
                let input: Vec<u32> = r.tokens(s.n_input).unwrap().iter().collect();
                let answer = input.iter().map(|&c| (c as u8).to_ascii_uppercase() as u32).collect();
                self.open.insert(s.session, answer);
                write(reply, ok, &Handle { id: 7 }, &[]).unwrap()
            }
            Op::Poll => {
                let p = Poll::get(&mut r).unwrap();
                self.polled.push(p.session);
                let left = self.open.get_mut(&p.session).expect("a poll of an open session");
                let n = left.len().min(self.chunk);
                let ids: Vec<u32> = left.drain(..n).collect();
                let state = if left.is_empty() { EndState::Stop } else { EndState::Running };
                let t = TokensReply { request: 7, wave: 1, state, n_tokens: n as u32, position: 0 };
                write(reply, ok, &t, &[&ids]).unwrap()
            }
            Op::CloseModel => {
                let h = Handle::get(&mut r).unwrap();
                self.models_closed.push(h.id);
                write(reply, ok, &Handle { id: h.id }, &[]).unwrap()
            }
            Op::CloseSession => {
                let h = Handle::get(&mut r).unwrap();
                self.open.remove(&h.id);
                self.closed.push(h.id);
                write(reply, ok, &Handle { id: h.id }, &[]).unwrap()
            }
            Op::Status => {
                let s = Status {
                    sessions_alive: self.open.len() as u32,
                    models_open: 1,
                    resident_bytes: 7 << 20,
                    kv_bytes: 3 << 20,
                    ..Status::default()
                };
                write(reply, ok, &s, &[]).unwrap()
            }
            _ => write(reply, ok, &Handle { id: 0 }, &[]).unwrap(),
        })
    }
}

struct Bytes;
impl Tokenizer for Bytes {
    fn prompt(&self, text: &str) -> (Vec<u32>, Vec<u32>) {
        (text.bytes().map(u32::from).collect(), vec![0])
    }
    fn text(&self, ids: &[u32]) -> Vec<u8> {
        ids.iter().map(|&i| i as u8).collect()
    }
}

struct Tick(u64);
impl Clock for Tick {
    fn now_ms(&mut self) -> u64 {
        self.0 += 10;
        self.0
    }
}

fn tide(e: Engine) -> Tide<Engine, Bytes, Tick> {
    Tide::new(e, Bytes, Tick(0), [5; 32], 600_000)
}

fn answers(t: &agent_run::tide::Together) -> Vec<Result<&str, &str>> {
    t.answers.iter().map(|a| a.as_deref().map_err(|e| *e)).collect()
}

#[test]
fn asks_open_together_share_the_polls_of_one_engine() {
    let mut t = tide(Engine::new(4));
    let mut pieces: Vec<(usize, String)> = vec![];
    let got =
        t.ask_together(&[("abcdef", 64), ("xyz", 64)], &mut |i, p| pieces.push((i, p.into())));
    assert_eq!(answers(&got), vec![Ok("ABCDEF"), Ok("XYZ")]);
    assert_eq!((got.held, got.refused), (2, None));
    assert_eq!(t.wire.most_open, 2);
    assert_eq!(t.wire.priorities, vec![Priority::Wave, Priority::Wave], "both ride each wave");
    // Session 2 is polled before session 1 has finished: the polls are shared.
    let first_done = t.wire.polled.iter().rposition(|&s| s == 1).unwrap();
    assert!(t.wire.polled[..first_done].contains(&2), "{:?}", t.wire.polled);
    let mut closed = t.wire.closed.clone();
    closed.sort_unstable();
    assert_eq!(closed, vec![1, 2], "every session is closed");
    assert!(t.wire.open.is_empty());
    let of = |i| pieces.iter().filter(|p| p.0 == i).map(|p| p.1.as_str()).collect::<String>();
    assert_eq!((of(0), of(1)), ("ABCDEF".to_string(), "XYZ".to_string()));
}

#[test]
fn an_engine_with_room_for_fewer_answers_the_rest_after_and_says_why() {
    let mut t = tide(Engine::new(1));
    let got = t.ask_together(&[("ab", 64), ("cd", 64)], &mut |_, _| {});
    assert_eq!(answers(&got), vec![Ok("AB"), Ok("CD")]);
    assert_eq!(got.held, 1);
    assert_eq!(got.refused, Some("engine.tide is busy with other work"));
    assert_eq!(t.wire.most_open, 1);
    assert!(t.wire.open.is_empty());
}

#[test]
fn no_memory_for_a_second_session_is_waited_out_as_well() {
    let mut e = Engine::new(1);
    e.full = errno::ENOMEM;
    let mut t = tide(e);
    let got = t.ask_together(&[("ab", 64), ("cd", 64)], &mut |_, _| {});
    assert_eq!(answers(&got), vec![Ok("AB"), Ok("CD")]);
    assert_eq!(got.refused, Some("engine.tide has no memory for the coder model"));
}

#[test]
fn an_engine_with_no_room_at_all_ends_each_ask_with_its_line() {
    let mut t = tide(Engine::new(0));
    let got = t.ask_together(&[("ab", 64), ("cd", 64)], &mut |_, _| {});
    let busy = Err("engine.tide is busy with other work");
    assert_eq!(answers(&got), vec![busy, busy]);
    assert_eq!(got.held, 0);
}

#[test]
fn a_missing_model_ends_every_ask_before_any_session() {
    let mut e = Engine::new(4);
    e.model_gone = true;
    let mut t = tide(e);
    let got = t.ask_together(&[("ab", 64), ("cd", 64)], &mut |_, _| {});
    let gone = Err("the coder model is not on this machine");
    assert_eq!(answers(&got), vec![gone, gone]);
    assert_eq!(t.wire.most_open, 0);
}

#[test]
fn a_lone_ask_is_interactive() {
    let mut t = tide(Engine::new(4));
    let got = t.ask_together(&[("ok", 64)], &mut |_, _| {});
    assert_eq!(answers(&got), vec![Ok("OK")]);
    assert_eq!(t.wire.priorities, vec![Priority::Interactive]);
}

#[test]
fn an_answer_past_its_time_ends_and_its_session_is_closed() {
    let mut e = Engine::new(4);
    e.chunk = 0;
    let mut t = Tide::new(e, Bytes, Tick(0), [5; 32], 1_000);
    let got = t.ask_together(&[("ab", 64), ("cd", 64)], &mut |_, _| {});
    let late = Err("engine.tide did not finish the answer in the time given");
    assert_eq!(answers(&got), vec![late, late]);
    assert!(t.wire.open.is_empty());
}

#[test]
fn the_model_opens_once_and_the_status_of_the_engine_is_read() {
    let mut t = tide(Engine::new(4));
    assert_eq!(t.open().map(|m| (m.handle, m.streamed)), Ok((3, false)));
    assert_eq!(t.open().map(|m| m.handle), Ok(3), "opened once, then kept");
    let s = t.status().unwrap();
    assert_eq!(
        (s.models_open, s.sessions_alive, s.resident_bytes, s.kv_bytes),
        (1, 0, 7 << 20, 3 << 20)
    );
    t.close_model();
    assert_eq!(t.wire.models_closed, vec![3]);
    t.close_model();
    assert_eq!(t.wire.models_closed, vec![3], "closed once");
    assert_eq!(t.open().map(|m| m.handle), Ok(3), "opened again on the next ask");
    let mut e = Engine::new(4);
    e.model_gone = true;
    let mut t = tide(e);
    assert_eq!(t.open().map(|m| m.handle), Err("the coder model is not on this machine"));
}
