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
//! The prompt cache of the Tide backend, held to an exact reference: each
//! answer of an engine that read part of its prompt from the cache carries
//! the receipt a bare engine gives when the same head is put as a prefix
//! and only the rest is run. The receipt covers the whole context, where
//! the run started and how many tokens it ran, so a head read wrong or a
//! token run twice is another receipt. An ask that fails keeps nothing.

use agent_forge::engine::{Ask, Engine, EngineError, Message};

use crate::scratch::Scratch;
use crate::tide_reference::{reference, tiny, tokens, HOT, MAX};

fn task(said: &str) -> Vec<Message> {
    vec![Message::system("write the code"), Message::user(said)]
}

fn ask(messages: &[Message], seed: u64) -> Ask<'_> {
    Ask { model: "tiny", messages, max_tokens: MAX, temperature_milli: HOT, seed }
}

#[test]
fn each_answer_carries_the_receipt_of_its_head_put_as_a_prefix() {
    let s = Scratch::new("tide-cache");
    let (m, v, mut t) = tiny(&s);
    let later = task("add a, b, then print");
    let mut more = later.clone();
    more.extend([Message::assistant("a+b"), Message::user("now a-b")]);
    let other = vec![Message::system("x"), Message::user("y")];
    let asks = [task("add a, b"), task("add"), later.clone(), later, more, other];
    let (mut before, mut heads) = (Vec::new(), Vec::new());
    for (seed, messages) in asks.iter().enumerate() {
        let (input, stop) = tokens(&v, messages);
        let same = before.iter().zip(&input).take_while(|(a, b)| a == b).count();
        let head = Some(same.min(input.len() - 1)).filter(|n| *n >= 16).unwrap_or(0);
        let got = t.ask(&ask(messages, seed as u64)).unwrap_or_else(|e| panic!("{e}"));
        let want = reference(&m, &input, &stop, seed as u64, head);
        assert_eq!(got.receipt, Some(want), "ask {seed}");
        heads.push((head, before.len()));
        before = input;
    }
    // Each head against the kept prompt: none, cut from it twice, all but
    // the last token of the same prompt, the whole under a longer talk, none.
    let [(0, _), (a, ka), (b, kb), (c, kc), (d, kd), (0, _)] = heads[..] else {
        panic!("{heads:?}")
    };
    assert!(a > 0 && a < ka && b > 0 && b < kb && c == kc - 1 && d == kd, "{heads:?}");
}

#[test]
fn an_ask_that_fails_keeps_nothing() {
    let s = Scratch::new("tide-cache-failed");
    let (m, v, mut t) = tiny(&s);
    let first = task("add a, b");
    t.ask(&ask(&first, 1)).unwrap_or_else(|e| panic!("{e}"));
    // Past the context of the tiny model, on the head it shares with the
    // first: its session opens on that head and its request is refused.
    let long = task(&"add a, b ".repeat(20));
    assert!(matches!(t.ask(&ask(&long, 2)), Err(EngineError::Failed(_))));
    let (input, stop) = tokens(&v, &first);
    let again = t.ask(&ask(&first, 3)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.receipt, Some(reference(&m, &input, &stop, 3, 0)), "the whole prompt run");
}
