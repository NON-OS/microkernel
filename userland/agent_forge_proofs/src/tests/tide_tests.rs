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

//! The Tide backend on Tide itself: a tiny model of seeded weights with a
//! vocabulary, read, tokenized as ChatML, run in waves and decoded. Its
//! answers repeat exactly for one seed, carry a receipt that names the seed,
//! and stop within the token limit; a model with no vocabulary is refused.
//! The question is the source of copy drafts: an answer that repeats a run
//! of it is made in fewer waves, and is the answer it would be without.

use std::fs;

use agent_forge::engine::{Ask, Engine, EngineError, Message, ModelFile, Tide};
use agent_tokens::{chat, Vocab};
use tide_engine::gguf::Gguf;

use crate::scratch::Scratch;
use crate::tiny_vocab::tiny_with_vocab;

fn tide(s: &Scratch, bytes: &[u8]) -> Tide {
    let path = s.path().join("tiny.gguf");
    fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
    Tide::new(vec![ModelFile { name: "tiny".into(), path, lora: None }], 1)
        .unwrap_or_else(|e| panic!("{e}"))
}

fn ask<'a>(messages: &'a [Message], seed: u64, temperature_milli: u32) -> Ask<'a> {
    Ask { model: "tiny", messages, max_tokens: 6, temperature_milli, seed }
}

#[test]
fn an_answer_repeats_for_one_seed_and_its_receipt_names_the_run() {
    let s = Scratch::new("tide");
    let bytes = tiny_with_vocab(7);
    let mut t = tide(&s, &bytes);
    let messages = [Message::system("be brief"), Message::user("add two numbers")];
    let a = t.ask(&ask(&messages, 1, 0)).unwrap_or_else(|e| panic!("{e}"));
    let b = t.ask(&ask(&messages, 1, 0)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((&a.text, a.tokens_out), (&b.text, b.tokens_out), "one question, one answer");
    assert_ne!(a.receipt, b.receipt, "the second read the first prompt from the cache");
    let again = tide(&s, &bytes).ask(&ask(&messages, 1, 0)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again, a, "a fresh engine runs the whole prompt, as the first ask did");
    assert!(a.receipt.is_some());
    assert_eq!(a.session, 0, "the forge's own engine is no engine.tide session to join");
    assert!((1..=6).contains(&a.tokens_out), "{}", a.tokens_out);
    let g = Gguf::parse(&bytes).unwrap_or_else(|e| panic!("{e:?}"));
    let v = Vocab::read(&g).unwrap_or_else(|e| panic!("{e:?}"));
    let (want, _) = chat(&v, &[("system", "be brief"), ("user", "add two numbers")]);
    assert_eq!(a.tokens_in, want.len() as u64, "the question went in as ChatML");
    let c = t.ask(&ask(&messages, 2, 700)).unwrap_or_else(|e| panic!("{e}"));
    assert_ne!(c.receipt, a.receipt, "another seed and temperature is another receipt");
}

#[test]
fn a_model_without_a_vocabulary_or_a_name_is_refused() {
    let s = Scratch::new("tide-refused");
    let mut bare = tide(&s, &crate::tiny::model("qwen2", 7));
    let messages = [Message::user("hi")];
    match bare.ask(&ask(&messages, 1, 0)) {
        Err(EngineError::Failed(why)) => assert!(why.contains("Missing"), "{why}"),
        other => panic!("{other:?}"),
    }
    let other = Ask { model: "absent", ..ask(&messages, 1, 0) };
    assert!(matches!(bare.ask(&other), Err(EngineError::UnknownModel(_))));
}

#[test]
fn an_answer_that_repeats_the_question_is_copied_in_fewer_waves() {
    let s = Scratch::new("tide-copy");
    let bytes = tiny_with_vocab(7);
    let long = |m| Ask { max_tokens: 24, ..ask(m, 1, 0) };
    let plain = [Message::user("add two numbers")];
    let mut t = tide(&s, &bytes);
    let alone = t.ask(&long(&plain)).unwrap_or_else(|e| panic!("{e}"));
    let spent = t.spent();
    assert_eq!((spent.waves, spent.drafted), (24, 0), "no run of the answer, a wave a token");
    let said = [Message::user(&alone.text)];
    let mut t = tide(&s, &bytes);
    let copied = t.ask(&long(&said)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(copied.text, alone.text, "the model makes this run whatever it is asked");
    let spent = t.spent();
    assert_eq!((spent.waves, spent.drafted), (3, 21), "the run is copied from the question");
}
