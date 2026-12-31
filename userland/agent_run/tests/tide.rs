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

//! The engine.tide client against a stand-in service that reads each real
//! request frame and answers from a script: every failure ends the ask with
//! one line, and none of them hangs.

use std::collections::VecDeque;

use agent_run::tide::OnEngine;
use agent_run::tide::{Clock, Tide, Tokenizer, Wire};
use agent_run::Engine;
use tide_abi::{
    errno, pack_text, read, text_words, unpack_text, write, CpuClass, EndState, Frame, Handle, Ids,
    ModelInfo, Op, Text, TextTokens, TokensReply,
};

/// What the service does when it is next asked `op`.
#[derive(Clone)]
enum Say {
    Fail(i32),
    Tokens(EndState, Vec<u32>),
    Garbage,
    WrongOp,
    Silent,
}

#[derive(Default)]
struct Service {
    script: VecDeque<(Op, Say)>,
    seen: Vec<Op>,
    /// The longest each call of `seen` was given.
    given: Vec<u32>,
}

impl Wire for Service {
    fn call(
        &mut self,
        request: &[u8],
        reply: &mut [u8],
        timeout_ms: u32,
    ) -> Result<usize, &'static str> {
        let op = read(request).expect("the client sends frames engine.tide reads").frame.op;
        self.seen.push(op);
        self.given.push(timeout_ms);
        let say = match self.script.front() {
            Some((o, s)) if *o == op => {
                let s = s.clone();
                self.script.pop_front();
                s
            }
            _ => Say::Tokens(EndState::Stop, vec![]),
        };
        let w = |r: &mut [u8], status: i32| -> usize {
            let f = Frame::reply(op, status);
            match op {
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
                    write(r, f, &m, &[]).unwrap()
                }
                _ => write(r, f, &Handle { id: 9 }, &[]).unwrap(),
            }
        };
        Ok(match say {
            Say::Fail(e) => tide_abi::write_failure(reply, op, e).unwrap(),
            Say::Garbage => {
                reply[..5].copy_from_slice(b"hello");
                5
            }
            Say::WrongOp => {
                write(reply, Frame::reply(Op::Status, 0), &Handle { id: 9 }, &[]).unwrap()
            }
            Say::Silent => return Err("engine.tide did not answer in time"),
            Say::Tokens(state, ids) if op == Op::Poll => {
                let t = TokensReply {
                    request: 11,
                    wave: 1,
                    state,
                    n_tokens: ids.len() as u32,
                    position: 0,
                };
                write(reply, Frame::reply(op, 0), &t, &[&ids]).unwrap()
            }
            Say::Tokens(..) if op == Op::Tokenize || op == Op::Detokenize => words(request, reply),
            Say::Tokens(..) => w(reply, 0),
        })
    }
}

/// engine.tide with a vocabulary of bytes: each byte its own token, 300
/// and 301 the start of a user turn and of the turn of the assistant, 302 the
/// end of a turn.
fn words(request: &[u8], reply: &mut [u8]) -> usize {
    let msg = read(request).unwrap();
    let mut r = msg.body;
    match msg.frame.op {
        Op::Tokenize => {
            let t: Text = tide_abi::Body::get(&mut r).unwrap();
            assert_eq!(t.chat, 1, "the ask goes as a user turn");
            let w: Vec<u32> = r.tokens(text_words(t.n_bytes)).unwrap().iter().collect();
            let mut bytes = vec![0u8; t.n_bytes as usize];
            unpack_text(&w, t.n_bytes, &mut bytes).unwrap();
            let mut ids = vec![300];
            ids.extend(bytes.iter().map(|b| u32::from(*b)));
            ids.push(301);
            let body = TextTokens { n_tokens: ids.len() as u32, n_stop: 1 };
            write(reply, Frame::reply(Op::Tokenize, 0), &body, &[&ids, &[302]]).unwrap()
        }
        _ => {
            let q: Ids = tide_abi::Body::get(&mut r).unwrap();
            let ids: Vec<u32> = r.tokens(q.n_tokens).unwrap().iter().collect();
            let bytes: Vec<u8> = ids.iter().filter(|i| **i < 256).map(|i| *i as u8).collect();
            let mut w = vec![0u32; text_words(bytes.len() as u32) as usize];
            pack_text(&bytes, &mut w).unwrap();
            let body = Text { model: q.model, chat: 0, n_bytes: bytes.len() as u32 };
            write(reply, Frame::reply(Op::Detokenize, 0), &body, &[&w]).unwrap()
        }
    }
}

/// One token per byte, as a vocabulary of bytes would be.
struct Bytes;
impl Tokenizer for Bytes {
    fn prompt(&self, text: &str) -> (Vec<u32>, Vec<u32>) {
        (text.bytes().map(u32::from).collect(), vec![0])
    }
    fn text(&self, ids: &[u32]) -> Vec<u8> {
        ids.iter().map(|&i| i as u8).collect()
    }
}

/// A clock that moves a second each time it is read.
struct Tick(u64);
impl Clock for Tick {
    fn now_ms(&mut self) -> u64 {
        self.0 += 1_000;
        self.0
    }
}

fn tide(script: Vec<(Op, Say)>) -> Tide<Service, Bytes, Tick> {
    Tide::new(
        Service { script: script.into(), seen: vec![], given: vec![] },
        Bytes,
        Tick(0),
        [5; 32],
        60_000,
    )
}

fn ids(s: &str) -> Vec<u32> {
    s.bytes().map(u32::from).collect()
}

#[test]
fn a_model_of_gigabytes_has_minutes_to_open_and_no_other_call_has() {
    let mut t = tide(vec![(Op::Poll, Say::Tokens(EndState::Stop, ids("done")))]);
    assert!(t.ask("add", 32).is_ok());
    let wire = &t.wire;
    for (op, ms) in wire.seen.iter().zip(&wire.given) {
        let slow_stick = 5_000_000 / 30; // 5 GB at 30 MB a second, in ms
        match op {
            Op::OpenModel => assert!(*ms > slow_stick, "{ms} ms"),
            _ => assert!(*ms <= 20_000, "{op:?}: {ms} ms"),
        }
    }
    assert!(wire.seen.contains(&Op::OpenModel));
}

#[test]
fn an_answer_comes_back_as_text_and_the_session_is_closed() {
    let mut t = tide(vec![
        (Op::Poll, Say::Tokens(EndState::Running, ids("def add"))),
        (Op::Poll, Say::Tokens(EndState::Stop, ids("(a, b): ..."))),
    ]);
    assert_eq!(t.ask("write add", 64).unwrap(), "def add(a, b): ...");
    let want = [
        Op::OpenModel,
        Op::OpenSession,
        Op::Submit,
        Op::Poll,
        Op::Poll,
        Op::Cancel,
        Op::CloseSession,
    ];
    assert_eq!(t.wire.seen, want);
    t.ask("again", 64).unwrap();
    assert_eq!(
        t.wire.seen.iter().filter(|o| **o == Op::OpenModel).count(),
        1,
        "the model is opened once"
    );
}

#[test]
fn each_failure_ends_the_ask_with_its_line() {
    let cases: Vec<(Vec<(Op, Say)>, &str)> = vec![
        (vec![(Op::OpenModel, Say::Fail(errno::ENOENT))], "the coder model is not on this machine"),
        (vec![(Op::OpenSession, Say::Fail(errno::EBUSY))], "engine.tide is busy with other work"),
        (
            vec![(Op::Submit, Say::Fail(errno::ESRCH))],
            "engine.tide started again since this model was opened",
        ),
        (
            vec![(Op::OpenModel, Say::Fail(errno::ENOMEM))],
            "engine.tide has no memory for the coder model",
        ),
        (
            vec![(Op::Poll, Say::Tokens(EndState::Cancelled, ids("def")))],
            "engine.tide stopped the answer half way",
        ),
        (
            vec![(Op::Poll, Say::Tokens(EndState::Length, ids("def")))],
            "the answer ran past the length allowed",
        ),
        (
            vec![(Op::Poll, Say::Tokens(EndState::Context, vec![]))],
            "the ask did not fit the context of the coder model",
        ),
        (
            vec![(Op::Poll, Say::Tokens(EndState::Memory, vec![]))],
            "engine.tide had no room in memory for the answer",
        ),
        (vec![(Op::Submit, Say::Garbage)], "engine.tide sent a reply this agent cannot read"),
        (vec![(Op::Poll, Say::WrongOp)], "engine.tide answered another request"),
        (vec![(Op::Poll, Say::Silent)], "engine.tide did not answer in time"),
        (
            vec![(Op::Poll, Say::Tokens(EndState::Stop, vec![0xff, 0xfe]))],
            "the answer of the coder model was not text",
        ),
    ];
    for (script, line) in cases {
        let mut t = tide(script);
        assert_eq!(t.ask("write add", 64), Err(line));
    }
}

#[test]
fn a_session_opened_is_closed_even_when_the_answer_fails() {
    let mut t = tide(vec![(Op::Poll, Say::Tokens(EndState::Cancelled, vec![]))]);
    assert!(t.ask("write add", 64).is_err());
    assert_eq!(t.wire.seen[t.wire.seen.len() - 2..], [Op::Cancel, Op::CloseSession]);
}

#[test]
fn an_engine_that_never_finishes_is_given_up_on() {
    let running: Vec<(Op, Say)> =
        (0..1000).map(|_| (Op::Poll, Say::Tokens(EndState::Running, vec![]))).collect();
    let mut t = tide(running);
    assert_eq!(
        t.ask("write add", 64),
        Err("engine.tide did not finish the answer in the time given")
    );
    assert!(t.wire.seen.len() < 100, "it stops on the clock, not on the script");
}

#[test]
fn an_engine_that_sends_more_than_was_asked_is_refused() {
    let flood: Vec<(Op, Say)> = (0..10)
        .map(|_| (Op::Poll, Say::Tokens(EndState::Running, vec![b'a' as u32; 256])))
        .collect();
    let mut t = tide(flood);
    assert_eq!(t.ask("write add", 64), Err("engine.tide sent more tokens than were asked for"));
}

#[test]
fn the_answer_is_shown_as_it_comes_and_a_split_character_waits_for_its_end() {
    let e = "é".as_bytes();
    let mut first = ids("x = '");
    first.push(u32::from(e[0]));
    let mut second = vec![u32::from(e[1])];
    second.extend(ids("'"));
    let mut t = tide(vec![
        (Op::Poll, Say::Tokens(EndState::Running, first)),
        (Op::Poll, Say::Tokens(EndState::Running, vec![])),
        (Op::Poll, Say::Tokens(EndState::Stop, second)),
    ]);
    let mut pieces = Vec::new();
    let all = t.ask_shown("write x", 64, &mut |p| pieces.push(p.to_string())).unwrap();
    assert_eq!(all, "x = 'é'");
    assert_eq!(pieces, ["x = '", "é'"], "no half character, no empty piece");
}

#[test]
fn an_agent_with_no_vocabulary_has_engine_tide_tokenize_for_it() {
    let script = vec![
        (Op::Poll, Say::Tokens(EndState::Running, ids("def "))),
        (Op::Poll, Say::Tokens(EndState::Stop, [ids("f()"), vec![302]].concat())),
    ];
    let mut t = Tide::new(
        Service { script: script.into(), seen: vec![], given: vec![] },
        OnEngine,
        Tick(0),
        [5; 32],
        60_000,
    );
    let mut pieces = Vec::new();
    let all = t.ask_shown("write f", 64, &mut |p| pieces.push(p.to_string())).unwrap();
    assert_eq!(all, "def f()", "the stop token is no text");
    assert_eq!(pieces.concat(), "def f()");
    let seen = &t.wire.seen;
    assert_eq!(seen[..4], [Op::OpenModel, Op::OpenSession, Op::Tokenize, Op::Submit]);
    assert!(
        seen.iter().filter(|o| **o == Op::Detokenize).count() >= 2,
        "the words decoded as they come"
    );
}

#[test]
fn an_engine_that_reads_no_vocabulary_is_said_so() {
    let script = vec![(Op::Tokenize, Say::Fail(errno::ENOSYS))];
    let mut t = Tide::new(
        Service { script: script.into(), seen: vec![], given: vec![] },
        OnEngine,
        Tick(0),
        [5; 32],
        60_000,
    );
    assert_eq!(
        t.ask("write f", 64),
        Err("engine.tide reads no vocabulary of the coder model in this build")
    );
    assert!(t.wire.seen.ends_with(&[Op::Cancel, Op::CloseSession]), "the session is closed");
}
