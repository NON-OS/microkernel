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

//! The planner that writes the sealed tests, the reviewer, the diff and what
//! a person watching sees, held with stand-ins for the model and the box.

use std::collections::{BTreeMap, VecDeque};

use agent_run::plan::{self, Task};
use agent_run::review::{self, Said};
use agent_run::{
    diff, Answer, BoxEnd, Ended, Engine, Folder, Role, Run, Sealed, Show, Step, TestBox, Verdict,
};
use nonos_eventlog::LogHeader;

const TEST: &str = "import unittest\nfrom adder import add\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertEqual(add(2, 3), 5)\n";
const GOOD: &str = "FILE: adder.py\n```python\ndef add(a, b):\n    return a + b\n```\n";
const BAD: &str = "FILE: adder.py\n```python\ndef add(a, b):\n    return a - b\n```\n";

struct Model(VecDeque<Answer>, Vec<String>);
impl Engine for Model {
    fn ask(&mut self, prompt: &str, _: u32) -> Answer {
        self.1.push(prompt.into());
        self.0.pop_front().unwrap_or(Err("no more answers"))
    }
}

/// A model that writes its answer in pieces, as engine.tide does.
struct Pieces(VecDeque<Answer>);
impl Engine for Pieces {
    fn ask(&mut self, _: &str, _: u32) -> Answer {
        self.0.pop_front().unwrap_or(Err("no more answers"))
    }
    fn ask_shown(&mut self, p: &str, n: u32, piece: &mut dyn FnMut(&str)) -> Answer {
        let a = self.ask(p, n)?;
        a.split_inclusive('\n').for_each(|l| piece(l));
        Ok(a)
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

struct Box1([u8; 32]);
impl TestBox for Box1 {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        let ok = files.iter().any(|(_, b)| String::from_utf8_lossy(b).contains("a + b"));
        let said = if ok { "Ran 1 test\nOK".into() } else { "AssertionError: -1 != 5".into() };
        Ok(Verdict {
            passed: ok as u32,
            failed: !ok as u32,
            duration_ms: 30,
            said,
            sealed_digest: self.0,
        })
    }
}

#[derive(Default)]
struct Seen(Vec<(Role, String)>);
impl Show for Seen {
    fn line(&mut self, who: Role, text: &str) {
        self.0.push((who, format!("line {text}")));
    }
    fn words(&mut self, who: Role, piece: &str) {
        self.0.push((who, format!("words {piece}")));
    }
    fn block(&mut self, who: Role, title: &str, body: &str) {
        self.0.push((who, format!("block {title}\n{body}")));
    }
}
impl Seen {
    fn has(&self, who: Role, part: &str) -> bool {
        self.0.iter().any(|(w, t)| *w == who && t.contains(part))
    }
}

fn sealed() -> Sealed {
    Sealed::new("test_adder.py", TEST)
}

fn run() -> Run {
    let header = LogHeader { log_id: [7; 16], start_ms: 1_800_000_000_000 };
    let mut r = Run::new("add two numbers", "adder.py", sealed(), 3, header, 0).with_review();
    r.approve(1, true);
    r
}

fn task_answer(target: &str, test: &str) -> String {
    let stem = target.trim_end_matches(".py");
    format!("TASK {target}\nFILE: test_{stem}.py\n```python\n{test}```\n")
}

#[test]
fn the_planner_writes_a_sealed_test_for_each_task() {
    let mul = TEST
        .replace("adder", "times")
        .replace("add(2, 3), 5", "mul(2, 3), 6")
        .replace("import add", "import mul");
    let answer = task_answer("adder.py", TEST) + &task_answer("times.py", &mul);
    let tasks = plan::tasks(&answer).unwrap();
    assert_eq!(tasks.len(), 2);
    assert_eq!(
        tasks[0],
        Task { target: "adder.py".into(), sealed: Sealed::new("test_adder.py", TEST) }
    );
    assert_eq!(tasks[1].sealed.path, "test_times.py");
    assert!(plan::ask("add and multiply", None).contains("Goal: add and multiply"));
    assert!(plan::ask("g", Some("no TASK line")).contains("refused: no TASK line"));
}

#[test]
fn a_plan_the_run_cannot_hold_to_is_refused_by_name() {
    let cases = [
        ("I would write a test.", "names no TASK line"),
        ("TASK adder.py\nno block here\n", "has no test"),
        (task_answer("../adder.py", TEST).as_str().to_owned().leak() as &str, "not a Python module"),
        (task_answer("test_x.py", TEST).as_str().to_owned().leak(), "named as a test"),
        ("TASK adder.py\nFILE: other.py\n```python\nimport adder\n```\n", "not test_adder.py"),
        (task_answer("adder.py", "import unittest\nclass T(unittest.TestCase):\n    def test_x(self):\n        pass\n").leak(), "does not import adder"),
        (task_answer("adder.py", "import adder\nassert adder.add(1, 1) == 2\n").leak(), "no unittest test"),
    ];
    for (answer, why) in cases {
        let err = plan::tasks(answer).unwrap_err();
        assert!(err.contains(why), "{answer:?}: {err}");
    }
    let three = task_answer("adder.py", TEST)
        + &task_answer("b.py", &TEST.replace("adder", "b"))
        + &task_answer("c.py", &TEST.replace("adder", "c"));
    assert!(plan::tasks(&three).unwrap_err().contains("more than 2 tasks"));
    let twice = task_answer("adder.py", TEST) + &task_answer("adder.py", TEST);
    assert!(plan::tasks(&twice).unwrap_err().contains("more than one task"));
}

#[test]
fn the_reviewer_approves_only_by_saying_so() {
    assert_eq!(review::said("APPROVE"), Said::Approve);
    assert_eq!(review::said("\n**Approve.**\n"), Said::Approve);
    assert_eq!(
        review::said("REJECT: it returns 5 for any input"),
        Said::Reject("it returns 5 for any input".into())
    );
    assert_eq!(review::said("reject"), Said::Reject("no reason given".into()));
    assert!(
        matches!(review::said("Looks fine to me"), Said::Reject(w) if w.contains("neither APPROVE nor REJECT"))
    );
    assert!(matches!(review::said("APPROVE, but it only handles 2 and 3"), Said::Reject(_)));
    assert!(matches!(review::said(""), Said::Reject(_)));
}

#[test]
fn a_rejected_version_is_tried_again_with_the_reason_and_an_approved_one_ships() {
    let mut r = run();
    let mut m = Model(
        VecDeque::from([
            Ok(GOOD.into()),
            Ok("REJECT: it only adds 2 and 3".into()),
            Ok(GOOD.into()),
            Ok("APPROVE".into()),
        ]),
        vec![],
    );
    let (mut d, mut b, mut s) = (Dir::default(), Box1(sealed().digest), Seen::default());
    assert_eq!(r.step_shown(&mut m, &mut d, &mut b, &mut s, 2), Step::Again);
    assert!(s.has(Role::Reviewer, "rejects it: it only adds 2 and 3"));
    assert!(s.has(Role::Run, "retry, 2 left"));
    assert!(matches!(
        r.step_shown(&mut m, &mut d, &mut b, &mut s, 3),
        Step::Ended(Ended::Shipped { .. })
    ));
    assert!(m.1[2].contains("the reviewer rejected it: it only adds 2 and 3"), "{}", m.1[2]);
    assert!(s.has(Role::Reviewer, "approves it"));
    assert!(s.has(Role::Run, "block shipped adder.py"));
}

#[test]
fn a_silent_reviewer_ends_the_run_unshipped() {
    let mut r = run();
    let mut m = Model(VecDeque::from([Ok(GOOD.into())]), vec![]);
    let step = r.step_shown(
        &mut m,
        &mut Dir::default(),
        &mut Box1(sealed().digest),
        &mut Seen::default(),
        2,
    );
    assert!(
        matches!(step, Step::Ended(Ended::NotShipped(w)) if w.contains("reviewer was not answered"))
    );
}

#[test]
fn a_person_watching_sees_each_role_the_words_the_diff_and_the_test_output() {
    let mut r = run();
    let mut m = Pieces(VecDeque::from([Ok(BAD.into()), Ok(GOOD.into()), Ok("APPROVE".into())]));
    let (mut d, mut b, mut s) = (Dir::default(), Box1(sealed().digest), Seen::default());
    r.step_shown(&mut m, &mut d, &mut b, &mut s, 2);
    r.step_shown(&mut m, &mut d, &mut b, &mut s, 3);
    assert!(s.has(Role::Coder, "line writes adder.py (try 1)"));
    assert!(s.has(Role::Coder, "words     return a - b"));
    assert!(s.has(Role::Tester, "line runs test_adder.py in the box"));
    assert!(s.has(Role::Tester, "0 passed, 1 failed"));
    assert!(s.has(Role::Tester, "AssertionError: -1 != 5"));
    assert!(s.has(Role::Run, "retry, 2 left: AssertionError: -1 != 5"));
    assert!(s.has(Role::Coder, "line writes adder.py (try 2)"));
    assert!(s.has(Role::Coder, "-    return a - b\n+    return a + b"));
    assert!(s.has(Role::Tester, "1 passed, 0 failed"));
    assert_eq!(d.0["adder.py"], b"def add(a, b):\n    return a + b\n".to_vec());
}

#[test]
fn several_runs_share_one_engine_by_asking_then_answering() {
    let mut a = run();
    let mut b = run();
    let mut s = Seen::default();
    let ask_a = a.coder_ask(&mut s).unwrap();
    let ask_b = b.coder_ask(&mut s).unwrap();
    assert!(ask_a.contains("adder.py") && ask_b.contains("adder.py"));
    let mut reviewer = Model(VecDeque::from([Ok("APPROVE".into())]), vec![]);
    let (mut d, mut bx) = (Dir::default(), Box1(sealed().digest));
    assert_eq!(b.answered(Ok(BAD.into()), &mut reviewer, &mut d, &mut bx, &mut s, 2), Step::Again);
    assert!(matches!(
        a.answered(Ok(GOOD.into()), &mut reviewer, &mut d, &mut bx, &mut s, 3),
        Step::Ended(Ended::Shipped { .. })
    ));
    let mut waiting =
        Run::new("g", "adder.py", sealed(), 2, LogHeader { log_id: [1; 16], start_ms: 0 }, 0);
    assert_eq!(waiting.coder_ask(&mut s), None, "nothing is asked before the yes");
}

#[test]
fn the_diff_shows_what_changed_with_the_lines_around() {
    assert_eq!(diff::lines("a\nb\n", "a\nb\n"), "");
    assert_eq!(diff::lines("", "x\n"), "+x\n");
    let old = "1\n2\n3\n4\n5\n6\n7\n8\n9\n";
    let new = "1\n2\n3\n4\nfive\n6\n7\n8\n9\n";
    assert_eq!(diff::lines(old, new), " 3\n 4\n-5\n+five\n 6\n 7\n");
    let two = "1\nB\n3\n4\n5\n6\n7\n8\nI\n";
    assert_eq!(
        diff::lines("1\n2\n3\n4\n5\n6\n7\n8\n9\n", two),
        " 1\n-2\n+B\n 3\n 4\n...\n 7\n 8\n-9\n+I\n"
    );
}
