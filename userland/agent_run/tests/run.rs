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

//! One run held on the host with stand-ins for the model, the folder and
//! the box: what it writes, what it refuses, and the records it leaves.

use std::collections::{BTreeMap, VecDeque};

use agent_run::{Answer, BoxEnd, Ended, Engine, Folder, Run, Sealed, Step, TestBox, Verdict};
use nonos_eventlog::{Event, Kind, LogHeader, LogReader, Outcome};

const TEST: &str = "import unittest\nfrom solution import add\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertEqual(add(2, 3), 5)\n";
const GOOD: &str = "FILE: solution.py\n```python\ndef add(a, b):\n    return a + b\n```\n";
const BAD: &str = "FILE: solution.py\n```python\ndef add(a, b):\n    return a - b\n```\n";

struct Model {
    answers: VecDeque<Answer>,
    asked: Vec<String>,
}
impl Engine for Model {
    fn ask(&mut self, prompt: &str, _max_new: u32) -> Answer {
        self.asked.push(prompt.into());
        self.answers.pop_front().unwrap_or(Err("no more answers"))
    }
}

#[derive(Default)]
struct Dir(BTreeMap<String, Vec<u8>>);
impl Folder for Dir {
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), &'static str> {
        self.0.insert(path.into(), bytes.to_vec());
        Ok(())
    }
}

/// Passes when the file adds; runs the sealed test whose digest it is given.
struct Box1 {
    digest: [u8; 32],
}
impl TestBox for Box1 {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        let adds = files.iter().any(|(_, b)| String::from_utf8_lossy(b).contains("a + b"));
        let said = if adds { String::new() } else { "AssertionError: -1 != 5".into() };
        let (passed, failed) = if adds { (1, 0) } else { (0, 1) };
        Ok(Verdict { passed, failed, duration_ms: 40, said, sealed_digest: self.digest })
    }
}

/// Killed at its time limit on the first run, then the same as `Box1`.
struct Slow {
    killed: bool,
    then: Box1,
}
impl TestBox for Slow {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        if !self.killed {
            self.killed = true;
            return Err(BoxEnd { why: "killed at its time limit", started: true, exit: -9 });
        }
        self.then.run(files)
    }
}

fn sealed() -> Sealed {
    Sealed::new("test_solution.py", TEST)
}

fn run(tries: u8) -> Run {
    let header = LogHeader { log_id: [7; 16], start_ms: 1_800_000_000_000 };
    Run::new(
        "a function add(a, b) that returns their sum",
        "solution.py",
        sealed(),
        tries,
        header,
        0,
    )
}

fn model(answers: &[Answer]) -> Model {
    Model { answers: answers.iter().cloned().collect(), asked: Vec::new() }
}

fn kinds(r: &Run) -> Vec<u16> {
    LogReader::new(r.log.w.bytes()).unwrap().map(|rec| rec.unwrap().head.kind).collect()
}

fn outcome(r: &Run) -> Option<Outcome> {
    LogReader::new(r.log.w.bytes()).unwrap().find_map(|rec| match rec.unwrap().event() {
        Ok(Event::TaskClose(c)) => Some(c.outcome),
        _ => None,
    })
}

#[test]
fn a_run_ships_once_the_sealed_test_passes() {
    let (mut r, mut m, mut d) = (run(3), model(&[Ok(GOOD.into())]), Dir::default());
    let mut b = Box1 { digest: sealed().digest };
    assert_eq!(r.approve(1, true), Step::Again);
    let Step::Ended(Ended::Shipped { path, digest }) = r.step(&mut m, &mut d, &mut b, 2) else {
        panic!("shipped")
    };
    assert_eq!(path, "solution.py");
    assert_eq!(d.0["solution.py"], b"def add(a, b):\n    return a + b\n");
    assert_eq!(digest, nonos_hash::sha256(&d.0["solution.py"]));
    let want = [
        Kind::TestSealed,
        Kind::SealedApproval,
        Kind::TaskOpen,
        Kind::Edit,
        Kind::TestRun,
        Kind::TaskClose,
        Kind::BuildDone,
    ];
    assert_eq!(kinds(&r), want.map(|k| k as u16));
    assert!(m.asked[0].contains(TEST), "the coder sees the sealed test whole");
}

#[test]
fn nothing_is_asked_before_the_person_approves_and_a_no_ends_the_run() {
    let (mut r, mut m, mut d) = (run(3), model(&[Ok(GOOD.into())]), Dir::default());
    let mut b = Box1 { digest: sealed().digest };
    assert_eq!(r.step(&mut m, &mut d, &mut b, 1), Step::Waiting);
    assert!(m.asked.is_empty());
    assert!(matches!(r.approve(2, false), Step::Ended(Ended::NotShipped(_))));
    assert_eq!(r.step(&mut m, &mut d, &mut b, 3), r.approve(4, true), "an ended run stays ended");
    assert!(m.asked.is_empty() && d.0.is_empty());
}

#[test]
fn a_failed_try_is_told_to_the_next_and_the_tries_run_out() {
    let (mut r, mut m, mut d) = (run(2), model(&[Ok(BAD.into()), Ok(GOOD.into())]), Dir::default());
    let mut b = Box1 { digest: sealed().digest };
    r.approve(1, true);
    assert_eq!(r.step(&mut m, &mut d, &mut b, 2), Step::Again);
    assert!(matches!(r.step(&mut m, &mut d, &mut b, 3), Step::Ended(Ended::Shipped { .. })));
    assert!(m.asked[1].contains("AssertionError: -1 != 5"), "the second ask carries the failure");

    let (mut r, mut m) = (run(2), model(&[Ok(BAD.into()), Ok(BAD.into())]));
    r.approve(1, true);
    r.step(&mut m, &mut d, &mut b, 2);
    assert!(matches!(r.step(&mut m, &mut d, &mut b, 3), Step::Ended(Ended::NotShipped(_))));
    assert_eq!(outcome(&r), Some(Outcome::Failed));
}

#[test]
fn the_agent_never_writes_the_sealed_test_or_outside_its_file() {
    for path in [
        "test_solution.py",
        "./test_solution.py",
        "/test_solution.py",
        "../x.py",
        "/etc/passwd",
        "other.py",
    ] {
        let answer = format!("FILE: {path}\n```python\nimport os\n```\n");
        let (mut r, mut m, mut d) = (run(3), model(&[Ok(answer)]), Dir::default());
        let mut b = Box1 { digest: sealed().digest };
        r.approve(1, true);
        assert!(
            matches!(r.step(&mut m, &mut d, &mut b, 2), Step::Ended(Ended::NotShipped(_))),
            "{path}"
        );
        assert!(d.0.is_empty(), "{path}: nothing written");
        assert_eq!(outcome(&r), Some(Outcome::Refused), "{path}");
    }
}

#[test]
fn a_box_that_ran_another_sealed_test_refuses_the_ship() {
    let (mut r, mut m, mut d) = (run(3), model(&[Ok(GOOD.into())]), Dir::default());
    let mut b = Box1 { digest: [9; 32] };
    r.approve(1, true);
    let Step::Ended(Ended::NotShipped(why)) = r.step(&mut m, &mut d, &mut b, 2) else {
        panic!("refused")
    };
    assert!(why.contains("not the one approved"), "{why}");
}

#[test]
fn a_halt_or_a_silent_model_ends_the_run_unshipped() {
    let (mut r, mut m, mut d) =
        (run(3), model(&[Err("engine.tide is not running")]), Dir::default());
    let mut b = Box1 { digest: sealed().digest };
    r.approve(1, true);
    let Step::Ended(Ended::NotShipped(why)) = r.step(&mut m, &mut d, &mut b, 2) else {
        panic!("ended")
    };
    assert!(why.contains("engine.tide is not running"));
    let mut r = run(3);
    r.approve(1, true);
    assert!(matches!(r.halt(2), Step::Ended(Ended::NotShipped(_))));
    assert_eq!(outcome(&r), Some(Outcome::Abandoned));
}

#[test]
fn an_answer_without_a_file_costs_a_try() {
    let (mut r, mut m, mut d) =
        (run(2), model(&[Ok("I would write add.".into()), Ok(GOOD.into())]), Dir::default());
    let mut b = Box1 { digest: sealed().digest };
    r.approve(1, true);
    assert_eq!(r.step(&mut m, &mut d, &mut b, 2), Step::Again);
    assert!(matches!(r.step(&mut m, &mut d, &mut b, 3), Step::Ended(Ended::Shipped { .. })));
}

#[test]
fn a_box_killed_at_its_limit_costs_a_try_not_the_run() {
    let (mut r, mut m, mut d) = (run(2), model(&[Ok(BAD.into()), Ok(GOOD.into())]), Dir::default());
    let mut b = Slow { killed: false, then: Box1 { digest: sealed().digest } };
    r.approve(1, true);
    assert_eq!(r.step(&mut m, &mut d, &mut b, 2), Step::Again);
    assert!(m.asked.len() == 1 && r.tries_left == 1);
    assert!(matches!(r.step(&mut m, &mut d, &mut b, 3), Step::Ended(Ended::Shipped { .. })));
    assert!(m.asked[1].contains("killed at its time limit"), "the next ask is told");
    let boxed =
        LogReader::new(r.log.w.bytes()).unwrap().find_map(|rec| match rec.unwrap().event() {
            Ok(Event::BoxRun(b)) => Some((b.started, b.exit, b.preset.to_string())),
            _ => None,
        });
    assert_eq!(boxed, Some((true, -9, "killed at its time limit".to_string())));

    let (mut r, mut m) = (run(1), model(&[Ok(GOOD.into())]));
    let mut b = Slow { killed: false, then: Box1 { digest: sealed().digest } };
    r.approve(1, true);
    let Step::Ended(Ended::NotShipped(why)) = r.step(&mut m, &mut d, &mut b, 2) else {
        panic!("the last try ends the run")
    };
    assert!(why.contains("no try is left"), "{why}");
}

/// A box whose sealed test passes whatever is laid in it.
struct Always {
    digest: [u8; 32],
}
impl TestBox for Always {
    fn run(&mut self, _files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        Ok(Verdict {
            passed: 1,
            failed: 0,
            duration_ms: 5,
            said: String::new(),
            sealed_digest: self.digest,
        })
    }
}

#[test]
fn the_sealed_test_runs_red_before_any_code_and_the_run_goes_on() {
    let mut r = run(3);
    let mut b = Box1 { digest: sealed().digest };
    assert_eq!(r.red_first(&mut b, &mut agent_run::Unseen, 1), Step::Waiting, "not before the yes");
    r.approve(1, true);
    assert_eq!(r.red_first(&mut b, &mut agent_run::Unseen, 2), Step::Again);
    let tested = LogReader::new(r.log.w.bytes())
        .unwrap()
        .filter_map(|rec| match rec.unwrap().event() {
            Ok(Event::TestRun(t)) => Some((t.passed, t.failed)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(tested, vec![(0, 1)], "the red run is in the log");
    let (mut m, mut d) = (model(&[Ok(GOOD.into())]), Dir::default());
    assert!(matches!(r.step(&mut m, &mut d, &mut b, 3), Step::Ended(Ended::Shipped { .. })));
    assert_eq!(
        r.red_first(&mut b, &mut agent_run::Unseen, 4),
        r.red_first(&mut b, &mut agent_run::Unseen, 5)
    );
}

#[test]
fn a_sealed_test_that_passes_before_any_code_proves_nothing_and_ends_the_run() {
    let mut r = run(3);
    r.approve(1, true);
    let step = r.red_first(&mut Always { digest: sealed().digest }, &mut agent_run::Unseen, 2);
    assert_eq!(
        step,
        Step::Ended(Ended::NotShipped(
            "the sealed test passes before any code is written, so it proves nothing".into()
        ))
    );
    assert_eq!(outcome(&r), Some(Outcome::Refused));
}

#[test]
fn a_box_that_cannot_run_the_test_before_any_code_ends_the_run_with_why() {
    let mut r = run(3);
    r.approve(1, true);
    let mut slow = Slow { killed: false, then: Box1 { digest: sealed().digest } };
    let step = r.red_first(&mut slow, &mut agent_run::Unseen, 2);
    assert_eq!(
        step,
        Step::Ended(Ended::NotShipped(
            "the sealed test did not run before any code: killed at its time limit".into()
        ))
    );
    assert_eq!(outcome(&r), Some(Outcome::Failed));
    let mut r = run(3);
    r.approve(1, true);
    let step = r.red_first(&mut Box1 { digest: [9; 32] }, &mut agent_run::Unseen, 2);
    assert_eq!(
        step,
        Step::Ended(Ended::NotShipped(
            "the sealed test the box ran is not the one approved".into()
        ))
    );
}
