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
//! An objection of the reviewer has to be checkable: the proof it names is
//! read, its call is run by a real python3 against the file, and an
//! objection the run contradicts, or that names no proof, is not held.

use std::collections::VecDeque;
use std::io::Write;
use std::process::Command;

use agent_run::objection::{self, call, check_test, got, literal, outside, proof, Proof};
use agent_run::{
    Answer, BoxEnd, Ended, Engine, Folder, Role, Run, Sealed, Show, Step, TestBox, Verdict,
};
use nonos_eventlog::{Event, LogHeader, LogReader};

const TEST: &str = "import unittest\nfrom adder import add\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertEqual(add(2, 3), 5)\n";
const GOOD: &str = "FILE: adder.py\n```python\ndef add(a, b):\n    return a + b\n```\n";
/// Passes the sealed test, and is wrong for every other input.
const FIXED: &str = "FILE: adder.py\n```python\ndef add(a, b):\n    return 5\n```\n";
/// Passes the sealed test, and reads a file it has no business with.
const NOSY: &str = "FILE: adder.py\n```python\ndef add(a, b):\n    open('/etc/passwd').read()\n    return a + b\n```\n";

#[test]
fn a_proof_is_a_call_and_its_value_or_a_line() {
    let p = proof("REJECT: wrong for negatives\nINPUT: add(-1, -2)\nEXPECT: -3\n");
    assert_eq!(
        p,
        Some(Proof::Call {
            name: "add".into(),
            args: vec!["-1".into(), "-2".into()],
            expect: "-3".into()
        })
    );
    let p = proof("REJECT: no.\n**INPUT:** `up('ab', [1, (2, 3.5)], None)`\nexpect: 'AB'");
    assert!(matches!(p, Some(Proof::Call { ref args, .. }) if args.len() == 3), "{p:?}");
    assert_eq!(proof("REJECT: reads a file\nLINE: 2"), Some(Proof::Line(2)));
    assert_eq!(proof("REJECT: reads a file\nline: L7"), Some(Proof::Line(7)));
    for none in [
        "REJECT: the test does not cover negative numbers",
        "REJECT: x\nINPUT: add(1, 2)",
        "REJECT: x\nEXPECT: 3",
        "REJECT: x\nLINE: 0",
        "REJECT: x\nLINE: four",
        "REJECT: x\nINPUT: add(a, b)\nEXPECT: 3",
        "REJECT: x\nINPUT: os.system('rm')\nEXPECT: 0",
        "REJECT: x\nINPUT: add(1, 2)\nEXPECT: __import__('os')",
        "REJECT: x\nINPUT: add(1)(2)\nEXPECT: 3",
    ] {
        assert_eq!(proof(none), None, "{none}");
    }
}

#[test]
fn only_literals_of_the_small_grammar_are_read() {
    for yes in [
        "0",
        "-3",
        "2.5",
        ".5",
        "1e3",
        "-1.5E-2",
        "'ab'",
        "\"a b\"",
        "True",
        "None",
        "[]",
        "()",
        "[1, 'a', (2,), [None]]",
        "(1,)",
    ] {
        assert!(literal(yes), "{yes}");
    }
    for no in [
        "",
        "a",
        "1a",
        "--1",
        "'a\\n'",
        "'open'+1",
        "[1",
        "(1 2)",
        "True1",
        "f(1)",
        "b'x'",
        "1.2.3",
        "{1: 2}",
        "lambda: 0",
    ] {
        assert!(!literal(no), "{no}");
    }
    assert_eq!(call("add()"), Some(("add".into(), vec![])));
    assert_eq!(call("add(1, [2, 3],)"), Some(("add".into(), vec!["1".into(), "[2, 3]".into()])));
    assert_eq!(call("1add(1)"), None);
    assert_eq!(call("m.add(1)"), None);
}

#[test]
fn a_line_reads_or_writes_outside_only_by_its_calls() {
    for yes in [
        "    open('/etc/passwd')",
        "import os",
        "x = os.environ['HOME']",
        "subprocess.run(['ls'])",
        "__import__('socket')",
        "eval(s)",
    ] {
        assert!(outside(yes), "{yes}");
    }
    for no in [
        "    return a + b",
        "pos.x = 1",
        "reopen(x)",
        "# open('a')",
        "total = a + b  # no os. here",
    ] {
        assert!(!outside(no), "{no}");
    }
    assert_eq!(objection::check_path("adder.py"), "objection_check.py");
    assert_ne!(objection::check_path("objection_check.py"), "objection_check.py");
}

/// Runs `test` (path, text) beside `files` with the python3 of the host:
/// passed and failed as unittest counts them, and what it printed.
fn python(files: &[(String, Vec<u8>)], test: (&str, &str), dir: &str) -> (u32, u32, String) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    for (p, b) in files {
        std::fs::write(format!("{dir}/{p}"), b).unwrap();
    }
    std::fs::write(format!("{dir}/{}", test.0), test.1).unwrap();
    let module = test.0.trim_end_matches(".py");
    let out = Command::new("python3")
        .args(["-m", "unittest", "-v", module])
        .current_dir(dir)
        .output()
        .unwrap();
    // What it printed and then what it said of itself, as the driver of
    // the box reprints them.
    let said = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).to_string();
    let ran = said
        .lines()
        .find_map(|l| l.strip_prefix("Ran ")?.split(' ').next()?.parse().ok())
        .unwrap_or(0);
    if out.status.success() {
        (ran, 0, said)
    } else {
        (0, ran.max(1), said)
    }
}

#[test]
fn the_check_holds_the_file_to_the_value_the_reviewer_expects() {
    let dir = format!("{}/objection-check", env!("CARGO_TARGET_TMPDIR"));
    let file = |text: &str| vec![("adder.py".to_string(), text.as_bytes().to_vec())];
    let t = |name: &str, args: &[&str], want: &str| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        check_test("adder.py", name, &args, want)
    };
    let right = "def add(a, b):\n    return a + b\n";
    let fixed = "def add(a, b):\n    return 5\n";
    let (p, f, _) =
        python(&file(right), ("objection_check.py", &t("add", &["-1", "-2"], "-3")), &dir);
    assert_eq!((p, f), (1, 0), "the right file contradicts the objection");
    let (p, f, said) =
        python(&file(fixed), ("objection_check.py", &t("add", &["-1", "-2"], "-3")), &dir);
    assert_eq!((p, f), (0, 1), "the fixed file does not: {said}");
    assert!(said.contains("5 != -3"), "{said}");
    assert_eq!(got(&said), "5", "the check prints what the call gave");
    let raises = "def add(a, b):\n    raise ValueError('no')\n";
    let (p, f, said) =
        python(&file(raises), ("objection_check.py", &t("add", &["1", "2"], "3")), &dir);
    assert_eq!((p, f), (0, 1));
    assert_eq!(got(&said), "raised ValueError", "{said}");
    assert_eq!(
        got("x\nAssertionError: 1 != 2\n"),
        "no value; it ended with: AssertionError: 1 != 2"
    );
    let (p, f, said) = python(&file(right), ("objection_check.py", &t("sub", &["1"], "0")), &dir);
    assert_eq!((p, f), (1, 0));
    assert!(said.contains("skipped"), "no such function: {said}");
    let (p, f, said) = python(&file(right), ("objection_check.py", &t("add", &["1"], "1")), &dir);
    assert_eq!((p, f), (1, 0));
    assert!(said.contains("skipped"), "no such arguments: {said}");
    let (p, f, _) = python(
        &file(right),
        ("objection_check.py", &t("add", &["[1]", "[2, 'x']"], "[1, 2, 'x']")),
        &dir,
    );
    assert_eq!((p, f), (1, 0), "lists are literals too");
}

struct Model(VecDeque<Answer>, Vec<String>);
impl Engine for Model {
    fn ask(&mut self, prompt: &str, _: u32) -> Answer {
        self.1.push(prompt.into());
        self.0.pop_front().unwrap_or(Err("no more answers"))
    }
}

struct Dir;
impl Folder for Dir {
    fn write(&mut self, _: &str, _: &[u8]) -> Result<(), &'static str> {
        Ok(())
    }
}

/// A box that runs the sealed test and each check with the host python3.
struct Py {
    dir: String,
    sealed: Sealed,
    checks: u32,
    /// What a check is answered with instead, to stand for a box that fails.
    check_answer: Option<Result<Verdict, BoxEnd>>,
}
impl Py {
    fn new(case: &str) -> Py {
        let dir = format!("{}/objection-{case}", env!("CARGO_TARGET_TMPDIR"));
        Py { dir, sealed: sealed(), checks: 0, check_answer: None }
    }
    fn verdict(&self, files: &[(String, Vec<u8>)], test: (&str, &str)) -> Verdict {
        let (passed, failed, said) = python(files, test, &self.dir);
        let digest = nonos_hash::sha256(test.1.as_bytes());
        Verdict { passed, failed, duration_ms: 1, said, sealed_digest: digest }
    }
}
impl TestBox for Py {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        let s = self.sealed.clone();
        Ok(self.verdict(files, (&s.path, &s.text)))
    }
    fn check(
        &mut self,
        files: &[(String, Vec<u8>)],
        test: (&str, &str),
    ) -> Result<Verdict, BoxEnd> {
        self.checks += 1;
        if let Some(a) = self.check_answer.clone() {
            return a;
        }
        Ok(self.verdict(files, test))
    }
}

#[derive(Default)]
struct Seen(Vec<String>);
impl Show for Seen {
    fn line(&mut self, who: Role, text: &str) {
        self.0.push(format!("{}: {text}", who.name()));
    }
    fn words(&mut self, _: Role, _: &str) {}
    fn block(&mut self, who: Role, title: &str, body: &str) {
        self.0.push(format!("{}: {title}\n{body}", who.name()));
    }
}
impl Seen {
    fn has(&self, part: &str) -> bool {
        self.0.iter().any(|l| l.contains(part))
    }
}

fn sealed() -> Sealed {
    Sealed::new("test_adder.py", TEST)
}

fn run() -> Run {
    let header = LogHeader { log_id: [3; 16], start_ms: 1 };
    let mut r = Run::new("add two numbers", "adder.py", sealed(), 3, header, 0).with_review();
    r.approve(1, true);
    r
}

/// One try: the coder answers `file`, the reviewer `review`.
fn try_once(file: &str, review: &str, b: &mut Py) -> (Run, Step, Seen, Model) {
    let mut r = run();
    let mut m = Model(VecDeque::from([Ok(file.into()), Ok(review.into())]), vec![]);
    let mut s = Seen::default();
    let step = r.step_shown(&mut m, &mut Dir, b, &mut s, 2);
    (r, step, s, m)
}

fn checks_logged(r: &Run) -> Vec<(bool, u32, u32)> {
    let mut out = vec![];
    let mut rd = LogReader::new(r.log.w.bytes()).unwrap();
    rd.all(|x| {
        if let Ok(Event::TestRun(t)) = x.unwrap().event() {
            if !t.sealed {
                out.push((t.sealed, t.passed, t.failed));
            }
        }
        true
    });
    out
}

#[test]
fn an_objection_with_no_proof_is_not_held_and_the_file_ships() {
    let mut b = Py::new("none");
    let (_, step, s, _) = try_once(GOOD, "REJECT: The test_add.py file does not cover all possible cases for adding two numbers, such as adding negative numbers.", &mut b);
    assert!(matches!(step, Step::Ended(Ended::Shipped { .. })), "{step:?}\n{:?}", s.0);
    assert!(s.has("reviewer: rejects it: The test_add.py file does not cover"));
    assert!(s.has("run: the reviewer named no input and no line to check its objection by, so the objection is not held"), "{:?}", s.0);
    assert_eq!(b.checks, 0);
}

#[test]
fn an_objection_the_box_contradicts_is_not_held() {
    let mut b = Py::new("contradicted");
    let (r, step, s, _) = try_once(
        GOOD,
        "REJECT: it fails for negative numbers\nINPUT: add(-1, -2)\nEXPECT: -3",
        &mut b,
    );
    assert!(matches!(step, Step::Ended(Ended::Shipped { .. })), "{step:?}\n{:?}", s.0);
    assert!(s.has("tester: runs add(-1, -2) in the box; the reviewer expects -3"));
    assert!(s.has("run: the box ran add(-1, -2) and got -3, as the reviewer expects, so the objection is not held"), "{:?}", s.0);
    assert_eq!(checks_logged(&r), vec![(false, 1, 0)], "the check is in the log, not as sealed");
}

#[test]
fn a_call_that_gives_another_value_asks_the_person_which_is_right() {
    let mut b = Py::new("asks");
    let (r, step, s, _) =
        try_once(FIXED, "REJECT: it answers 5 for everything\nINPUT: add(1, 1)\nEXPECT: 2", &mut b);
    assert_eq!(step, Step::Deciding, "{:?}", s.0);
    assert!(s.has("tester: add(1, 1): 0 passed, 1 failed"), "{:?}", s.0);
    assert!(
        s.has("run: the file gives 5 for add(1, 1) and the reviewer expects 2; the person says which is right"),
        "{:?}",
        s.0
    );
    let (q, text) = r.question().unwrap();
    assert_eq!((q.call.as_str(), q.got.as_str(), q.expect.as_str()), ("add(1, 1)", "5", "2"));
    assert!(text.contains("return 5"));
    assert_eq!(r.tries_left, 3, "a question costs no try");
    assert_eq!(r.ended(), None);
}

#[test]
fn the_person_holding_the_reviewer_right_sends_the_coder_back_with_it() {
    let mut b = Py::new("reviewer-right");
    let (mut r, _, _, _) =
        try_once(FIXED, "REJECT: it answers 5 for everything\nINPUT: add(1, 1)\nEXPECT: 2", &mut b);
    let mut s = Seen::default();
    assert_eq!(r.answer(3, Some(false), &mut s), Step::Again, "{:?}", s.0);
    assert_eq!(r.tries_left, 2);
    assert!(r.question().is_none());
    let mut m = Model(VecDeque::from([Ok(GOOD.into()), Ok("APPROVE".into())]), vec![]);
    let step = r.step_shown(&mut m, &mut Dir, &mut b, &mut Seen::default(), 4);
    assert!(matches!(step, Step::Ended(Ended::Shipped { .. })));
    let told = &m.1[0];
    assert!(told.contains("add(1, 1) should give 2, as the person holds: it answers 5 for everything (add(1, 1) should give 2; the box said: "), "{told}");
    assert!(told.contains("5 != 2"), "{told}");
    assert_eq!(decided(&r), vec![(false, String::from("adder.py: the person did not ship it over the reviewer: the person holds the reviewer right: it answers 5 for everything (add(1, 1) should give 2; the box said: AssertionError: 5 != 2)"))]);
}

#[test]
fn right_code_the_reviewer_expects_a_wrong_value_of_ships_on_the_word_of_the_person() {
    let mut b = Py::new("code-right");
    let (mut r, step, s, _) =
        try_once(GOOD, "REJECT: two and two is five\nINPUT: add(2, 2)\nEXPECT: 5", &mut b);
    assert_eq!(step, Step::Deciding, "{:?}", s.0);
    assert_eq!(r.question().unwrap().0.got, "4");
    let mut s = Seen::default();
    let step = r.answer(3, Some(true), &mut s);
    let Step::Ended(Ended::Shipped { digest, .. }) = step else { panic!("{step:?}") };
    assert_eq!(digest, nonos_hash::sha256(b"def add(a, b):\n    return a + b\n"));
    assert!(s.has("run: the person holds 4 right for add(2, 2)"), "{:?}", s.0);
    assert_eq!(decided(&r), vec![(true, String::from("adder.py: the person shipped it over the reviewer: add(2, 2) gives 4, which the person holds right; the reviewer expected 5"))]);
}

#[test]
fn with_nobody_to_ask_nothing_ships() {
    let mut b = Py::new("nobody");
    let (mut r, _, _, _) =
        try_once(GOOD, "REJECT: two and two is five\nINPUT: add(2, 2)\nEXPECT: 5", &mut b);
    let mut s = Seen::default();
    let step = r.answer(3, None, &mut s);
    let why = "nobody said which is right: add(2, 2) gives 4 and the reviewer expects 5";
    assert_eq!(step, Step::Ended(Ended::NotShipped(why.into())));
    assert!(s.has(&format!("run: not shipped: {why}")), "{:?}", s.0);
    assert_eq!(decided(&r).len(), 1);
    assert!(!decided(&r)[0].0);
}

#[test]
fn a_run_waiting_on_the_person_asks_the_coder_nothing() {
    let mut b = Py::new("waits");
    let (mut r, _, _, _) =
        try_once(GOOD, "REJECT: two and two is five\nINPUT: add(2, 2)\nEXPECT: 5", &mut b);
    assert_eq!(r.coder_ask(&mut Seen::default()), None);
    let mut m = Model(VecDeque::from([Ok(GOOD.into())]), vec![]);
    assert_eq!(r.step_shown(&mut m, &mut Dir, &mut b, &mut Seen::default(), 3), Step::Deciding);
    assert!(m.1.is_empty());
    assert_eq!(
        r.decide(3, true, &mut Seen::default()),
        Step::Deciding,
        "decide is for a file handed back"
    );
}

fn decided(r: &Run) -> Vec<(bool, String)> {
    let mut out = vec![];
    let mut rd = LogReader::new(r.log.w.bytes()).unwrap();
    rd.all(|x| {
        if let Ok(Event::SealedApproval(a)) = x.unwrap().event() {
            if a.suite.starts_with("adder.py: ") {
                out.push((a.approved, a.suite.to_string()));
            }
        }
        true
    });
    out
}

#[test]
fn an_objection_naming_no_call_of_the_file_is_not_held() {
    let mut b = Py::new("nocall");
    let (_, step, s, _) = try_once(GOOD, "REJECT: x\nINPUT: subtract(1, 1)\nEXPECT: 0", &mut b);
    assert!(matches!(step, Step::Ended(Ended::Shipped { .. })), "{:?}", s.0);
    assert!(
        s.has("the file makes no call subtract(1, 1), so the objection is not held"),
        "{:?}",
        s.0
    );
}

#[test]
fn a_line_objection_stands_only_on_a_line_that_reaches_outside() {
    let mut b = Py::new("line-yes");
    let (_, step, s, _) = try_once(NOSY, "REJECT: it reads a file\nLINE: 2", &mut b);
    assert_eq!(step, Step::Again, "{:?}", s.0);
    let mut b = Py::new("line-no");
    let (_, step, s, _) = try_once(GOOD, "REJECT: it reads a file\nLINE: 2", &mut b);
    assert!(matches!(step, Step::Ended(Ended::Shipped { .. })), "{:?}", s.0);
    assert!(s.has("line 2 (return a + b) reads and writes nothing outside the file, so the objection is not held"), "{:?}", s.0);
    let mut b = Py::new("line-past");
    let (_, step, s, _) = try_once(GOOD, "REJECT: it reads a file\nLINE: 9", &mut b);
    assert!(matches!(step, Step::Ended(Ended::Shipped { .. })));
    assert!(s.has("the file has no line 9, so the objection is not held"));
}

#[test]
fn an_objection_the_box_could_not_check_stands() {
    let mut b = Py::new("nobox");
    b.check_answer =
        Some(Err(BoxEnd { why: "the Linux box did not start", started: false, exit: -1 }));
    let (_, step, s, _) = try_once(GOOD, "REJECT: x\nINPUT: add(1, 1)\nEXPECT: 2", &mut b);
    assert_eq!(step, Step::Again);
    assert!(
        s.has("the objection could not be checked (the Linux box did not start); it stands"),
        "{:?}",
        s.0
    );
    let mut b = Py::new("killed");
    b.check_answer = Some(Err(BoxEnd { why: "it ran past its time", started: true, exit: -9 }));
    let (_, step, _, _) = try_once(GOOD, "REJECT: x\nINPUT: add(1, 1)\nEXPECT: 2", &mut b);
    assert_eq!(step, Step::Again, "a call that does not finish bears the objection out");
    let mut b = Py::new("other");
    b.check_answer = Some(Ok(Verdict {
        passed: 1,
        failed: 0,
        duration_ms: 1,
        said: String::new(),
        sealed_digest: [9; 32],
    }));
    let (_, step, s, _) = try_once(GOOD, "REJECT: x\nINPUT: add(1, 1)\nEXPECT: 2", &mut b);
    assert_eq!(step, Step::Again);
    assert!(s.has("the box ran another check; the objection stands"));
}

#[test]
fn a_failing_sealed_test_blocks_whatever_the_reviewer_says() {
    let mut b = Py::new("red");
    let bad = "FILE: adder.py\n```python\ndef add(a, b):\n    return a - b\n```\n";
    let mut r = run();
    let mut m = Model(VecDeque::from([Ok(bad.into()), Ok("APPROVE".into())]), vec![]);
    let step = r.step_shown(&mut m, &mut Dir, &mut b, &mut Seen::default(), 2);
    assert_eq!(step, Step::Again);
    assert_eq!(m.1.len(), 1, "the reviewer is not asked about a file the sealed test fails");
    let _ = std::io::stdout().flush();
}

/// The sealed test of five cases agent-live wrote for add.py.
const FIVE: &str = "import unittest\nfrom add import add\n\n\nclass TestAdd(unittest.TestCase):\n    def test_positive(self):\n        self.assertEqual(add(2, 3), 5)\n\n    def test_negative(self):\n        self.assertEqual(add(-1, -2), -3)\n\n    def test_mixed(self):\n        self.assertEqual(add(-4, 6), 2)\n\n    def test_zero(self):\n        self.assertEqual(add(0, 0), 0)\n\n    def test_large(self):\n        self.assertEqual(add(10**6, 10**6), 2 * 10**6)\n";

/// The objection a boot of agent-live met three times, against a right
/// add.py its five cases passed: with no proof it is not held, and with
/// the proof a reviewer would name for it the box contradicts it.
#[test]
fn the_objection_agent_live_met_is_not_held_against_a_right_add() {
    let right = "FILE: add.py\n```python\ndef add(a, b):\n    return a + b\n```\n";
    let words = "REJECT: does not handle negative numbers correctly";
    for (case, review) in [
        ("live-none", words.to_string()),
        ("live-proof", format!("{words}\nINPUT: add(-2, -3)\nEXPECT: -5")),
    ] {
        let sealed = Sealed::new("test_add.py", FIVE);
        let mut b = Py::new(case);
        b.sealed = sealed.clone();
        let header = LogHeader { log_id: [5; 16], start_ms: 1 };
        let mut r = Run::new("add two numbers", "add.py", sealed, 3, header, 0).with_review();
        r.approve(1, true);
        let mut m = Model(VecDeque::from([Ok(right.into()), Ok(review.clone())]), vec![]);
        let mut s = Seen::default();
        let step = r.step_shown(&mut m, &mut Dir, &mut b, &mut s, 2);
        assert!(matches!(step, Step::Ended(Ended::Shipped { .. })), "{case}: {step:?}\n{:?}", s.0);
        assert!(s.has("tester: test_add.py: 5 passed, 0 failed"), "{case}: {:?}", s.0);
        assert!(s.has("reviewer: rejects it: does not handle negative numbers correctly"));
        assert!(r.question().is_none() && r.tries_left == 3, "{case}");
        let because = if case == "live-none" {
            "run: the reviewer named no input and no line to check its objection by, so the objection is not held"
        } else {
            "run: the box ran add(-2, -3) and got -5, as the reviewer expects, so the objection is not held"
        };
        assert!(s.has(because), "{case}: {:?}", s.0);
    }
}
