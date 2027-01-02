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

use agent_run::{Lang, Role, Show};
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
        Words::Goal { goal: "add two numbers".into(), model: None, lang: Lang::Python }
    );
    assert_eq!(
        w(&["--model", "coder-1.5b", "\"reverse a string\""]),
        Words::Goal {
            goal: "reverse a string".into(),
            model: Some("coder-1.5b"),
            lang: Lang::Python
        }
    );
}

#[test]
fn words_it_does_not_take_are_refused_by_name() {
    assert_eq!(w(&["--model"]), Words::Refused("--model needs a tier, such as coder-7b".into()));
    assert_eq!(
        w(&["--model", "gpt", "x"]),
        Words::Refused(
            "no coder model is named gpt; the tiers are coder-32b, coder-14b, coder-7b, coder-1.5b"
                .into()
        )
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

/// engine.tide as the agent sees it on a machine: each tier refused, held
/// or streamed, and what was opened and closed.
struct Machine {
    says: Vec<(&'static str, Result<bool, &'static str>)>,
    opened: Vec<&'static str>,
    closed: Vec<&'static str>,
}

impl nonos_agent::models::Opener for Machine {
    fn open(&mut self, tier: &'static str) -> Result<bool, &'static str> {
        self.opened.push(tier);
        self.says
            .iter()
            .find(|s| s.0 == tier)
            .map(|s| s.1)
            .unwrap_or(Err("the coder model is not on this machine"))
    }
    fn close(&mut self, tier: &'static str) {
        self.closed.push(tier);
    }
}

fn machine(says: &[(&'static str, Result<bool, &'static str>)]) -> Machine {
    Machine { says: says.to_vec(), opened: vec![], closed: vec![] }
}

#[test]
fn the_largest_coder_held_in_memory_is_chosen_and_the_streamed_ones_closed() {
    use nonos_agent::models::choose;
    // A 4 GB machine: the larger tiers open, but only streamed.
    let mut m = machine(&[
        ("coder-32b", Ok(true)),
        ("coder-14b", Ok(true)),
        ("coder-7b", Ok(true)),
        ("coder-1.5b", Ok(false)),
    ]);
    let mut said = vec![];
    assert_eq!(choose(&TIERS, &mut m, &mut |s| said.push(s)), Ok(("coder-1.5b", false)));
    let mut closed = m.closed.clone();
    closed.sort_unstable();
    assert_eq!(closed, vec!["coder-14b", "coder-32b", "coder-7b"], "nothing opened is left open");
    assert!(said[0].starts_with("coder-32b: streamed from the drive"));
    assert_eq!(said.last().unwrap(), "coder-1.5b: held in memory");
    // An 8 GB machine: coder-7b is held.
    let mut m = machine(&[
        ("coder-32b", Err("engine.tide has no memory for the coder model")),
        ("coder-7b", Ok(false)),
        ("coder-1.5b", Ok(false)),
    ]);
    let mut said = vec![];
    assert_eq!(choose(&TIERS, &mut m, &mut |s| said.push(s)), Ok(("coder-7b", false)));
    assert_eq!(m.opened, vec!["coder-32b", "coder-14b", "coder-7b"], "no smaller one is opened");
    assert!(m.closed.is_empty());
    assert_eq!(said[0], "coder-32b: engine.tide has no memory for the coder model");
}

#[test]
fn a_streamed_model_is_used_when_none_is_held_or_when_it_is_the_one_asked_for() {
    use nonos_agent::models::choose;
    let mut m = machine(&[("coder-32b", Ok(true)), ("coder-7b", Ok(true))]);
    let mut said = vec![];
    assert_eq!(choose(&TIERS, &mut m, &mut |s| said.push(s)), Ok(("coder-32b", true)));
    assert_eq!(m.closed, vec!["coder-7b"]);
    assert!(said.last().unwrap().contains("the streamed one is used"));
    let mut m = machine(&[("coder-32b", Ok(true))]);
    assert_eq!(choose(&["coder-32b"], &mut m, &mut |_| {}), Ok(("coder-32b", true)));
    let mut m = machine(&[]);
    let mut said = vec![];
    assert_eq!(
        choose(&TIERS, &mut m, &mut |s| said.push(s)),
        Err("No coder model is on this machine, so nothing was started.")
    );
    assert_eq!(said.len(), 4, "each tier is said with why");
}

#[test]
fn a_person_reads_one_plain_sentence_for_a_missing_model_or_short_memory() {
    use nonos_agent::models::{choose, none_opened, NOT_RUNNING};
    let missing = agent_run::errno_line(tide_abi::Op::OpenModel, tide_abi::errno::ENOENT);
    let short = agent_run::errno_line(tide_abi::Op::OpenModel, tide_abi::errno::ENOMEM);
    assert_eq!(missing, "the coder model is not on this machine");
    assert_eq!(short, "engine.tide has no memory for the coder model");
    // The coder asked for is not on the machine.
    let mut m = machine(&[]);
    assert_eq!(
        choose(&["coder-1.5b"], &mut m, &mut |_| {}),
        Err("No coder model is on this machine, so nothing was started.")
    );
    // The larger ones are not there and the one that is did not fit.
    let mut m = machine(&[("coder-1.5b", Err(short))]);
    let mut said = vec![];
    assert_eq!(
        choose(&TIERS, &mut m, &mut |s| said.push(s)),
        Err("This machine has too little memory for a coder model, so nothing was started.")
    );
    assert_eq!(said.last().unwrap(), "coder-1.5b: engine.tide has no memory for the coder model");
    assert_eq!(
        none_opened(&[NOT_RUNNING, NOT_RUNNING]),
        "engine.tide is not running, so nothing was started."
    );
    assert_eq!(none_opened(&[]), "engine.tide opened no coder model, so nothing was started.");
    assert_eq!(
        none_opened(&[missing, "engine.tide is busy with other work"]),
        "engine.tide opened no coder model, so nothing was started."
    );
    for s in [none_opened(&[missing]), none_opened(&[short]), none_opened(&[NOT_RUNNING])] {
        let one = s.ends_with('.') && !s[..s.len() - 1].contains(". ") && !s.contains('\n');
        assert!(one, "one sentence: {s}");
    }
}

#[test]
fn a_language_is_taken_by_its_name_and_python_is_the_default() {
    for (word, lang) in
        [("rust", Lang::Rust), ("c", Lang::C), ("Go", Lang::Go), ("python", Lang::Python)]
    {
        assert_eq!(
            w(&["--lang", word, "add", "two", "numbers"]),
            Words::Goal { goal: "add two numbers".into(), model: None, lang },
            "{word}"
        );
    }
    assert!(matches!(w(&["--lang"]), Words::Refused(w) if w.contains("needs a language")));
    assert!(
        matches!(w(&["--lang", "cobol", "x"]), Words::Refused(w) if w.contains("no language is named cobol"))
    );
    assert!(USAGE.contains("--lang <name>") && USAGE.contains("go only with its library prebuilt"));
}
