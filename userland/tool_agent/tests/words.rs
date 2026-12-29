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

//! The words of the command, the coder models in their order, and what the
//! person sees printed.

use agent_run::{Role, Show};
use nonos_agent::models::{bytes, digest, order, TIERS};
use nonos_agent::print::{Printer, Task};
use nonos_agent::words::{read, Words, GOAL_MAX, USAGE};

fn w(args: &[&str]) -> Words {
    read(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn agent_alone_or_asking_for_help_says_how() {
    for args in [&[][..], &["--help"], &["-h"], &["help"], &["\"\""], &["--model", "coder-7b"]] {
        assert_eq!(w(args), Words::Usage, "{args:?}");
    }
    assert!(USAGE.starts_with("usage: agent \"<goal>\""));
    assert!(USAGE.contains("Nothing is written before you type yes"));
    assert!(USAGE.contains("Ctrl+C"));
}

#[test]
fn the_words_of_a_goal_are_joined_and_a_model_is_taken_by_its_tier() {
    assert_eq!(
        w(&["add", "two", "numbers"]),
        Words::Goal { goal: "add two numbers".into(), model: None }
    );
    assert_eq!(
        w(&["--model", "coder-1.5b", "\"reverse a string\""]),
        Words::Goal { goal: "reverse a string".into(), model: Some("coder-1.5b") }
    );
}

#[test]
fn words_it_does_not_take_are_refused_by_name() {
    assert_eq!(w(&["--model"]), Words::Refused("--model needs a tier, such as coder-7b".into()));
    assert_eq!(
        w(&["--model", "gpt", "x"]),
        Words::Refused("no coder model is named gpt; the tiers are coder-32b, coder-14b, coder-7b, coder-1.5b".into())
    );
    assert_eq!(w(&["--net", "x"]), Words::Refused("agent takes no --net".into()));
    let long = "x".repeat(GOAL_MAX + 1);
    assert!(matches!(w(&[&long]), Words::Refused(_)));
}

#[test]
fn each_coder_tier_is_in_the_signed_set_largest_first() {
    for t in TIERS {
        assert!(digest(t).is_some(), "{t}");
    }
    let sizes: Vec<u64> = TIERS.iter().map(|t| bytes(t)).collect();
    assert!(sizes.windows(2).all(|p| p[0] > p[1]), "{sizes:?}");
    assert_eq!(order(None), TIERS.to_vec());
    assert_eq!(order(Some("coder-7b")), vec!["coder-7b"]);
    assert_eq!(digest("coder-9000"), None);
}

#[test]
fn a_stream_of_words_that_changes_hands_starts_on_a_line_of_its_own() {
    let mut p = Printer::new(Vec::new());
    Task { to: &mut p, task: 1 }.words(Role::Coder, "def a");
    Task { to: &mut p, task: 1 }.words(Role::Coder, "():");
    Task { to: &mut p, task: 2 }.words(Role::Coder, "def b");
    Task { to: &mut p, task: 2 }.line(Role::Tester, "runs test_b.py in the box");
    Task { to: &mut p, task: 0 }.block(Role::Run, "shipped b.py", "x = 1\n");
    Task { to: &mut p, task: 0 }.block(Role::Tester, "out", "");
    p.end();
    let out = String::from_utf8(p.out).unwrap();
    assert_eq!(
        out,
        "coder 1 writes:\ndef a():\ncoder 2 writes:\ndef b\ntester 2: runs test_b.py in the box\nrun: shipped b.py\n    x = 1\ntester: out\n    (nothing)\n"
    );
}
