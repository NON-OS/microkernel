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
//! What Tide spends for the forge is summed over every engine it opens: a
//! model loaded in place of another adds what the one before ran. A question
//! asked again opens on the prompt the first kept, so it is read rather
//! than run, and its memo key, which names that prompt, is not the first.

use std::fs;

use agent_forge::engine::{Ask, Engine, Message, ModelFile, Spent, Tide};

use crate::scratch::Scratch;
use crate::tiny_vocab::tiny_with_vocab;

/// One model file under two names, so asking the other loads it afresh.
fn twins(s: &Scratch) -> Tide {
    let path = s.path().join("tiny.gguf");
    fs::write(&path, tiny_with_vocab(7)).unwrap_or_else(|e| panic!("{e}"));
    let file = |name: &str| ModelFile { name: name.into(), path: path.clone(), lora: None };
    Tide::new(vec![file("tiny"), file("twin")], 1).unwrap_or_else(|e| panic!("{e}"))
}

fn asked(t: &mut Tide, model: &str, messages: &[Message]) -> u64 {
    let ask = Ask { model, messages, max_tokens: 6, temperature_milli: 0, seed: 1 };
    t.ask(&ask).unwrap_or_else(|e| panic!("{e}")).tokens_in
}

#[test]
fn what_tide_spends_is_kept_across_a_model_loaded_in_place_of_another() {
    let s = Scratch::new("tide-spent");
    let mut t = twins(&s);
    assert_eq!(t.spent(), Spent::default());
    let q = [Message::system("be brief"), Message::user("add two numbers")];
    let n = asked(&mut t, "tiny", &q);
    let first = t.spent();
    assert!(first.waves > 0);
    assert_eq!((first.input, first.held), (n, 0), "a fresh engine runs the whole question");
    asked(&mut t, "tiny", &q);
    let again = t.spent().since(first);
    assert_eq!((again.input, again.held), (n, n - 1), "all but the last token read from the cache");
    let before = t.spent();
    asked(&mut t, "twin", &q);
    let swapped = t.spent().since(before);
    assert_eq!(swapped.waves, first.waves, "the waves of the engine closed are kept");
    assert_eq!((swapped.input, swapped.held), (n, 0));
    let all = t.spent();
    assert_eq!((all.memo_asked, all.memo_answered), (3, 0), "every ask is asked of the memo");
    assert_eq!(all, first.plus(again).plus(swapped));
}
