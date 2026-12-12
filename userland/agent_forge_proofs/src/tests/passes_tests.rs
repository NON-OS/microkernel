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

//! `forge passes`: a talk file read back as the question it kept, and the
//! tokens each wave made when it is asked again: more than one where the
//! answer repeats a run of the question, one where it does not.

use std::fs;

use agent_forge::cli::{asked, passes, Args};
use agent_forge::engine::Message;
use agent_forge::forge::question;

use crate::scratch::Scratch;
use crate::tiny_vocab::tiny_with_vocab;

#[test]
fn a_talk_file_reads_back_as_the_question_it_kept() {
    let q = [Message::system("be brief\n"), Message::user(""), Message::assistant("a\n\nb")];
    let kept = question(&q) + "the answer\n=== engine receipt\n00\n";
    assert_eq!(asked(&kept), Ok(q.to_vec()));
    assert!(asked("=== user\nhi\n").is_err(), "no answer line");
    assert!(asked("hi\n=== user\nhi\n=== answer\n").is_err(), "text before a message");
}

#[test]
fn the_tokens_a_wave_are_counted_for_each_question() {
    let s = Scratch::new("passes");
    let model = s.path().join("tiny.gguf");
    fs::write(&model, tiny_with_vocab(7)).unwrap_or_else(|e| panic!("{e}"));
    let talk = |name: &str, said: &str| {
        let path = s.path().join(name);
        fs::write(&path, question(&[Message::user(said)]) + "x\n")
            .unwrap_or_else(|e| panic!("{e}"));
        path.to_string_lossy().into_owned()
    };
    let (runs, plain) = (talk("runs.txt", &"u".repeat(24)), talk("plain.txt", "add two numbers"));
    let args = Args::parse(["--max".to_string(), "24".to_string()].into_iter());
    let args = args.unwrap_or_else(|e| panic!("{e}"));
    let told = passes(&args, &model, "1", &[&runs, &plain]).unwrap_or_else(|e| panic!("{e}"));
    let lines: Vec<&str> = told.lines().collect();
    assert_eq!(lines[0], format!("{runs}: 24 tokens in 3 waves, 21 copied, 8.00 a wave"));
    assert_eq!(lines[1], format!("{plain}: 24 tokens in 24 waves, 0 copied, 1.00 a wave"));
    assert_eq!(lines[2], "all: 48 tokens in 27 waves, 21 copied, 1.78 a wave");
}
