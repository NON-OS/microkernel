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

//! Whole goals against a stand-in coder that answers from a list, with a box
//! that runs the real script of the box with the python3 of the host: the
//! sealed test truly fails on the first version and passes on the second.
//! Nothing is written before the yes, a no stops the goal, two tasks are
//! asked for in the same waves, and a planner that gives no plan ends it.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::io::Write;
use std::process::{Command, Stdio};
use std::rc::Rc;

use agent_run::run::Ended;
use agent_run::tide::{Clock, Together};
use agent_run::{Answer, BoxEnd, Engine, Folder, Sealed, TestBox, Verdict};
use nonos_agent::drive::{
    goal, is_yes, Boxes, Coder, Logs, Person, Ports, NOT_SHIPPED, NO_PLAN, SHIP_ASK, VALUE_ASK,
};
use nonos_agent::print::Printer;
use nonos_agent::script::{driver_in, verdict};
use nonos_eventlog::{Event, LogHeader, LogReader};

const PLAN_ONE: &str = "TASK calc.py\nFILE: test_calc.py\n```python\nimport unittest\nimport calc\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertEqual(calc.add(2, 3), 5)\n```\n";
const PLAN_TWO: &str = "TASK calc.py\nFILE: test_calc.py\n```python\nimport unittest\nimport calc\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertEqual(calc.add(2, 3), 5)\n```\nTASK words.py\nFILE: test_words.py\n```python\nimport unittest\nimport words\n\nclass T(unittest.TestCase):\n    def test_up(self):\n        self.assertEqual(words.up('ab'), 'AB')\n```\n";
const WRONG: &str = "FILE: calc.py\n```python\ndef add(a, b):\n    return a - b\n```\n";
const RIGHT: &str = "FILE: calc.py\n```python\ndef add(a, b):\n    return a + b\n```\n";
/// RIGHT written another way: a changed file, which goes to the reviewer.
const RIGHT2: &str = "FILE: calc.py\n```python\ndef add(a, b):\n    \"\"\"The sum of a and b.\"\"\"\n    return a + b\n```\n";
/// A proof under a REJECT that the box bears out against RIGHT: the
/// reviewer is wrong, but the run can only hold a file to what it is told,
/// so the objection stands.
const STANDS: &str = "\nINPUT: add(2, 2)\nEXPECT: 5";
const UP: &str = "FILE: words.py\n```python\ndef up(s):\n    return s.upper()\n```\n";

/// The stand-in coder: each role answers from its own list, in order.
#[derive(Default)]
struct Model {
    plans: VecDeque<Answer>,
    files: BTreeMap<&'static str, VecDeque<Answer>>,
    reviews: VecDeque<Answer>,
    asked: Vec<String>,
    together: Vec<usize>,
    room: usize,
}

impl Engine for Model {
    fn ask(&mut self, prompt: &str, _max_new: u32) -> Answer {
        self.asked.push(prompt.to_string());
        if prompt.starts_with("You plan") {
            return self.plans.pop_front().unwrap_or(Err("no plan left"));
        }
        if prompt.starts_with("You review") {
            return self.reviews.pop_front().unwrap_or(Ok("APPROVE".into()));
        }
        let target = self
            .files
            .keys()
            .copied()
            .find(|t| prompt.contains(&format!("Write the file {t} ")))
            .unwrap();
        self.files.get_mut(target).unwrap().pop_front().unwrap_or(Err("no file left"))
    }
}

impl Coder for Model {
    fn engine(&mut self) -> &mut dyn Engine {
        self
    }
    fn together(&mut self, asks: &[(&str, u32)], piece: &mut dyn FnMut(usize, &str)) -> Together {
        self.together.push(asks.len());
        let answers: Vec<Answer> = asks
            .iter()
            .enumerate()
            .map(|(i, (p, n))| {
                let a = self.ask(p, *n);
                if let Ok(t) = &a {
                    piece(i, t);
                }
                a
            })
            .collect();
        let held = asks.len().min(self.room);
        let refused = (held < asks.len()).then_some("engine.tide is busy with other work");
        Together { answers, held, refused }
    }
}

/// The person: each answer in turn, then the end of input.
struct Says(VecDeque<&'static str>);
impl Person for Says {
    fn answer(&mut self) -> Option<String> {
        self.0.pop_front().map(String::from)
    }
}

#[derive(Default)]
struct Files(BTreeMap<String, Vec<u8>>);
impl Folder for Files {
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), &'static str> {
        self.0.insert(path.to_string(), bytes.to_vec());
        Ok(())
    }
}

/// The box: the script of the box run by python3, in a folder of its own.
struct HostBox {
    dir: String,
    sealed: Sealed,
    runs: Rc<RefCell<u32>>,
    checks: Rc<RefCell<u32>>,
}

impl TestBox for HostBox {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        *self.runs.borrow_mut() += 1;
        let sealed = self.sealed.clone();
        self.run_test(files, &sealed.path, &sealed.text)
    }
    fn check(
        &mut self,
        files: &[(String, Vec<u8>)],
        test: (&str, &str),
    ) -> Result<Verdict, BoxEnd> {
        *self.checks.borrow_mut() += 1;
        self.run_test(files, test.0, test.1)
    }
}

impl HostBox {
    fn run_test(
        &mut self,
        files: &[(String, Vec<u8>)],
        path: &str,
        text: &str,
    ) -> Result<Verdict, BoxEnd> {
        let _ = std::fs::remove_dir_all(&self.dir);
        let script = driver_in(&self.dir, files, path, text, "w");
        let mut child = Command::new("python3")
            .arg("-")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        let v = verdict(&out.stdout, "w").map_err(|why| BoxEnd { why, started: true, exit: 1 })?;
        Ok(Verdict {
            passed: v.passed,
            failed: v.failed,
            duration_ms: 1,
            said: v.said,
            sealed_digest: v.sealed,
        })
    }
}

struct HostBoxes {
    case: &'static str,
    runs: Rc<RefCell<u32>>,
    checks: Rc<RefCell<u32>>,
}
impl Boxes for HostBoxes {
    fn test_box(&mut self, task: usize, sealed: &Sealed) -> Box<dyn TestBox + '_> {
        let dir = format!("{}/drive-{}-{task}", env!("CARGO_TARGET_TMPDIR"), self.case);
        let (runs, checks) = (self.runs.clone(), self.checks.clone());
        Box::new(HostBox { dir, sealed: sealed.clone(), runs, checks })
    }
}

#[derive(Default)]
struct Kept(BTreeMap<usize, Vec<u8>>);
impl Logs for Kept {
    fn header(&mut self, task: usize) -> LogHeader {
        LogHeader { log_id: [task as u8; 16], start_ms: 1 }
    }
    fn keep(&mut self, task: usize, log: &[u8]) {
        self.0.insert(task, log.to_vec());
    }
}

struct Tick(u64);
impl Clock for Tick {
    fn now_ms(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }
}

struct Goal {
    code: i32,
    ended: Vec<(String, Ended)>,
    out: String,
    files: Files,
    kept: Kept,
    model: Model,
    box_runs: u32,
    box_checks: u32,
}

fn run(case: &'static str, model: Model, yes: Option<&'static str>) -> Goal {
    run_says(case, model, yes.as_slice())
}

fn run_says(case: &'static str, mut model: Model, says: &[&'static str]) -> Goal {
    let mut printer = Printer::new(Vec::new());
    let mut files = Files::default();
    let (runs, checks) = (Rc::new(RefCell::new(0)), Rc::new(RefCell::new(0)));
    let mut boxes = HostBoxes { case, runs: runs.clone(), checks: checks.clone() };
    let mut kept = Kept::default();
    let mut clock = Tick(0);
    let ports = Ports { folder: &mut files, boxes: &mut boxes, logs: &mut kept, clock: &mut clock };
    let mut person = Says(says.iter().copied().collect());
    let done = goal("add numbers", &mut model, &mut person, ports, &mut printer);
    let out = String::from_utf8(printer.out).unwrap();
    let (box_runs, box_checks) = (*runs.borrow(), *checks.borrow());
    Goal { code: done.code, ended: done.ended, out, files, kept, model, box_runs, box_checks }
}

fn files(pairs: &[(&'static str, &[&'static str])]) -> BTreeMap<&'static str, VecDeque<Answer>> {
    pairs.iter().map(|(t, a)| (*t, a.iter().map(|s| Ok(s.to_string())).collect())).collect()
}

fn kinds(log: &[u8]) -> Vec<String> {
    let mut r = LogReader::new(log).unwrap();
    let mut out = vec![];
    r.all(|x| {
        out.push(
            format!("{:?}", x.unwrap().event().unwrap())
                .split([' ', '(', '{'])
                .next()
                .unwrap()
                .to_string(),
        );
        true
    });
    out
}

#[test]
fn the_test_goes_red_then_green_and_the_file_ships_after_the_yes() {
    let model = Model {
        plans: [Ok(PLAN_ONE.into())].into(),
        files: files(&[("calc.py", &[WRONG, RIGHT])]),
        room: 2,
        ..Model::default()
    };
    let g = run("green", model, Some("yes"));
    assert_eq!(g.code, 0, "{}", g.out);
    assert!(matches!(&g.ended[0], (t, Ended::Shipped { .. }) if t == "calc.py"));
    assert_eq!(g.box_runs, 3, "red before any code, red, then green");
    assert_eq!(g.files.0["calc.py"], b"def add(a, b):\n    return a + b\n");
    for said in [
        "planner: plans the goal: add numbers",
        "planner: the sealed test of calc.py: test_calc.py",
        "run: type yes to have the coder write calc.py",
        "tester: runs test_calc.py before any code; it must fail",
        "tester: test_calc.py: 0 passed, 1 failed, 1 ms, before any code",
        "coder: writes calc.py (try 1)",
        "coder writes:",
        "tester: runs test_calc.py in the box",
        "tester: test_calc.py: 0 passed, 1 failed",
        "AssertionError",
        "tester: what failed: the cases test_add",
        "run: retry, 3 left",
        "coder: writes calc.py (try 2)",
        "-    return a - b",
        "+    return a + b",
        "tester: test_calc.py: 1 passed, 0 failed",
        "reviewer: approves it",
        "run: shipped calc.py",
        "run: calc.py: shipped, sha256 ",
        "run: the goal took 0.0",
    ] {
        assert!(g.out.contains(said), "missing {said:?} in:\n{}", g.out);
    }
    assert!(!g.out.contains("The goal was"), "a goal met says nothing more:\n{}", g.out);
    let log = &g.kept.0[&1];
    let k = kinds(log);
    for want in
        ["TestSealed", "SealedApproval", "TaskOpen", "Edit", "TestRun", "TaskClose", "BuildDone"]
    {
        assert!(k.iter().any(|x| x == want), "{want} not in {k:?}");
    }
    assert!(matches!(
        LogReader::new(log).unwrap().next().unwrap().unwrap().event().unwrap(),
        Event::TestSealed(_)
    ));
}

#[test]
fn nothing_is_written_before_the_yes_and_a_no_stops_the_goal() {
    for answer in [Some("no"), Some(""), None] {
        let model = Model {
            plans: [Ok(PLAN_ONE.into())].into(),
            files: files(&[("calc.py", &[RIGHT])]),
            ..Model::default()
        };
        let g = run("no", model, answer);
        assert_eq!(g.code, NOT_SHIPPED);
        assert!(g.files.0.is_empty() && g.box_runs == 0);
        assert_eq!(g.model.asked.len(), 1, "only the planner was asked");
        assert!(g.out.contains("run: stopped before any code: the tests were not approved"));
        assert!(g.out.contains("run: The goal was not met: nothing was shipped.\n"), "{}", g.out);
        assert!(kinds(&g.kept.0[&1]).iter().any(|k| k == "SealedApproval"));
    }
}

#[test]
fn two_tasks_are_asked_for_in_the_same_waves() {
    let model = Model {
        plans: [Ok(PLAN_TWO.into())].into(),
        files: files(&[("calc.py", &[RIGHT]), ("words.py", &[UP])]),
        room: 2,
        ..Model::default()
    };
    let g = run("two", model, Some("y"));
    assert_eq!(g.code, 0, "{}", g.out);
    assert_eq!(g.model.together, vec![2]);
    assert!(g.out.contains("run: the coder writes 2 tasks in the same waves of engine.tide"));
    assert!(g.out.contains("coder 1 writes:") && g.out.contains("coder 2 writes:"));
    assert!(g.out.contains("tester 2: test_words.py: 1 passed, 0 failed"));
    assert!(g.out.contains("run: calc.py: shipped") && g.out.contains("run: words.py: shipped"));
    assert_eq!(g.kept.0.len(), 2, "a log for each task");
    assert!(!g.out.contains("sessions at once"));
}

#[test]
fn an_engine_that_holds_fewer_sessions_is_said_with_its_figure() {
    let model = Model {
        plans: [Ok(PLAN_TWO.into())].into(),
        files: files(&[("calc.py", &[RIGHT]), ("words.py", &[UP])]),
        room: 1,
        ..Model::default()
    };
    let g = run("room", model, Some("yes"));
    assert!(g.out.contains("run: engine.tide held 1 of 2 sessions at once (engine.tide is busy with other work); the rest waited"), "{}", g.out);
    assert_eq!(g.code, 0);
}

/// The plans the 1.5B model gives for "add two numbers": a test without
/// unittest, then a file the interpreter has a module for.
#[test]
fn a_planner_told_two_faults_one_at_a_time_still_gives_a_plan() {
    let bare = PLAN_ONE.replace("import unittest\n", "").replace("unittest.TestCase", "object");
    let maths = PLAN_ONE.replace("calc", "math");
    let model = Model {
        plans: [Ok(bare), Ok(maths), Ok(PLAN_ONE.into())].into(),
        files: files(&[("calc.py", &[RIGHT])]),
        ..Model::default()
    };
    let g = run("plans", model, Some("yes"));
    assert!(g.out.contains("the plan was refused: test_calc.py has no unittest test"), "{}", g.out);
    assert!(g.out.contains("the plan was refused: Python has a module named math"), "{}", g.out);
    assert!(g.model.asked[2].contains("give the file another name"));
    assert_eq!(g.code, 0, "{}", g.out);
}

#[test]
fn a_planner_that_never_gives_a_plan_ends_the_goal_before_it_starts() {
    let model = Model {
        plans: [Ok("nothing".into()), Ok("still nothing".into()), Ok("no".into())].into(),
        ..Model::default()
    };
    let g = run("noplan", model, Some("yes"));
    assert_eq!(g.code, NO_PLAN);
    assert!(g.out.contains("planner: the plan was refused:"));
    assert!(g.out.contains("run: not started: no plan the run can hold to:"));
    assert!(g.out.contains("run: The goal was not met: nothing was shipped.\n"), "{}", g.out);
    assert!(g.out.trim_end().ends_with("s, from the plan to the end"), "{}", g.out);
    assert!(g.model.asked[1].contains("Your last plan was refused"));
    let model =
        Model { plans: [Err("engine.tide is busy with other work")].into(), ..Model::default() };
    let g = run("noplan2", model, Some("yes"));
    assert_eq!(g.code, NO_PLAN);
    assert!(g.out.contains(
        "not started: the model did not answer the planner: engine.tide is busy with other work"
    ));
}

#[test]
fn a_model_that_stops_answering_ends_the_task_with_its_reason() {
    let model = Model {
        plans: [Ok(PLAN_ONE.into())].into(),
        files: [("calc.py", [Err("engine.tide has no memory for the coder model")].into())].into(),
        ..Model::default()
    };
    let g = run("gone", model, Some("yes"));
    assert_eq!(g.code, NOT_SHIPPED);
    assert!(g.out.contains(
        "not shipped: the model did not answer: engine.tide has no memory for the coder model"
    ));
    assert!(g.out.contains("run: The goal was not met: nothing was shipped.\n"), "{}", g.out);
}

#[test]
fn a_goal_met_in_part_says_how_many_files_shipped() {
    use nonos_agent::drive::goal_sentence;
    let model = Model {
        plans: [Ok(PLAN_TWO.into())].into(),
        files: [
            ("calc.py", [Ok(RIGHT.into())].into()),
            ("words.py", [Err("engine.tide has no memory for the coder model")].into()),
        ]
        .into(),
        room: 2,
        ..Model::default()
    };
    let g = run("part", model, Some("yes"));
    assert_eq!(g.code, NOT_SHIPPED, "{}", g.out);
    assert!(g.out.contains("run: calc.py: shipped") && g.out.contains("words.py: not shipped:"));
    assert!(g.out.contains("run: The goal was met in part: 1 of 2 files shipped.\n"), "{}", g.out);
    assert_eq!(goal_sentence(2, 2), None);
    assert_eq!(goal_sentence(0, 0).as_deref(), Some("The goal was not met: nothing was shipped."));
    assert_eq!(goal_sentence(0, 3).as_deref(), Some("The goal was not met: nothing was shipped."));
}

#[test]
fn a_reviewer_that_rejects_sends_the_coder_back() {
    let model = Model {
        plans: [Ok(PLAN_ONE.into())].into(),
        files: files(&[("calc.py", &[RIGHT, RIGHT2])]),
        reviews: [Ok(format!("REJECT: it has no docstring{STANDS}")), Ok("APPROVE".into())].into(),
        ..Model::default()
    };
    let g = run_says("review", model, &["yes", "no"]);
    assert_eq!(g.code, 0, "{}", g.out);
    assert!(g.out.contains("reviewer: rejects it: it has no docstring"));
    assert!(g.out.contains(VALUE_ASK), "{}", g.out);
    assert!(!g.out.contains(SHIP_ASK), "a changed file goes round, not to the person");
    assert_eq!(reviews_asked(&g.model), 2);
    assert_eq!(g.box_runs, 3);
}

fn reviews_asked(m: &Model) -> usize {
    m.asked.iter().filter(|a| a.starts_with("You review")).count()
}

/// The texts of the decisions of the person in a log, and whether each shipped.
fn decisions(log: &[u8]) -> Vec<(bool, String)> {
    let mut r = LogReader::new(log).unwrap();
    let mut out = vec![];
    r.all(|x| {
        if let Ok(Event::SealedApproval(a)) = x.unwrap().event() {
            if a.suite.contains("over the reviewer") {
                out.push((a.approved, a.suite.to_string()));
            }
        }
        true
    });
    out
}

/// The coder hands back the file the reviewer rejected, byte for byte.
fn same_twice() -> Model {
    Model {
        plans: [Ok(PLAN_ONE.into())].into(),
        files: files(&[("calc.py", &[RIGHT, RIGHT, RIGHT, RIGHT])]),
        reviews: [Ok(format!("REJECT: the test does not cover negative numbers{STANDS}"))].into(),
        ..Model::default()
    }
}

#[test]
fn the_same_file_handed_back_goes_to_the_person_and_a_yes_ships_it() {
    let g = run_says("same-yes", same_twice(), &["yes", "no", "yes"]);
    assert_eq!(g.code, 0, "{}", g.out);
    assert!(matches!(&g.ended[0], (t, Ended::Shipped { .. }) if t == "calc.py"));
    for said in [
        "reviewer: rejects it: the test does not cover negative numbers",
        "coder: writes calc.py (try 2)",
        "run: the coder handed back the file the reviewer rejected; the person decides",
        "run: calc.py, handed back the same after the reviewer rejected it",
        "tester: test_calc.py passed with this file",
        "reviewer: rejected it: the test does not cover negative numbers",
        SHIP_ASK,
        "run: the person ships calc.py over the reviewer",
        "run: calc.py: shipped, sha256 ",
    ] {
        assert!(g.out.contains(said), "missing {said:?} in:\n{}", g.out);
    }
    assert!(!g.out.contains("try 3"), "no try is spent on the same file:\n{}", g.out);
    assert_eq!(reviews_asked(&g.model), 1, "the reviewer is not asked the same again");
    assert_eq!(g.files.0["calc.py"], b"def add(a, b):\n    return a + b\n");
    let d = decisions(&g.kept.0[&1]);
    assert_eq!(d.len(), 2, "the value, then the file handed back: {d:?}");
    assert!(!d[0].0 && d[1].0, "shipped");
    assert!(d[1].1.starts_with("calc.py: the person shipped it over the reviewer: "), "{d:?}");
}

#[test]
fn the_same_file_handed_back_and_a_no_ends_it_unshipped() {
    for (case, says) in [("same-no", &["yes", "no", "no"][..]), ("same-eof", &["yes", "no"][..])] {
        let g = run_says(case, same_twice(), says);
        assert_eq!(g.code, NOT_SHIPPED, "{case}: {}", g.out);
        let want = "the reviewer rejected it and the person did not ship it: the test does not cover negative numbers (add(2, 2) should give 5; the box said: AssertionError: 4 != 5)";
        assert!(
            matches!(&g.ended[0], (_, Ended::NotShipped(w)) if w == want),
            "{case}: {:?}",
            g.ended
        );
        assert!(g.out.contains(SHIP_ASK), "{case}");
        assert!(!g.out.contains("try 3"), "{case}: {}", g.out);
        let d = decisions(&g.kept.0[&1]);
        assert_eq!(d.len(), 2, "{case}");
        assert!(!d[0].0 && !d[1].0, "{case}: not shipped");
    }
}

#[test]
fn with_two_tasks_each_is_decided_on_its_own() {
    let model = Model {
        plans: [Ok(PLAN_TWO.into())].into(),
        files: files(&[("calc.py", &[RIGHT, RIGHT]), ("words.py", &[UP, UP])]),
        reviews: [
            Ok(format!("REJECT: calc is too short{STANDS}")),
            Ok("REJECT: words is too short\nINPUT: up('ab')\nEXPECT: 'ab'".into()),
        ]
        .into(),
        room: 2,
        ..Model::default()
    };
    let g = run_says("same-two", model, &["yes", "no", "no", "yes", "no"]);
    assert_eq!(g.code, NOT_SHIPPED, "{}", g.out);
    assert!(matches!(&g.ended[0], (t, Ended::Shipped { .. }) if t == "calc.py"), "{:?}", g.ended);
    assert!(
        matches!(&g.ended[1], (t, Ended::NotShipped(w)) if t == "words.py" && w.contains("words is too short")),
        "{:?}",
        g.ended
    );
    assert_eq!(g.out.matches(SHIP_ASK).count(), 2, "{}", g.out);
    assert_eq!(g.out.matches(VALUE_ASK).count(), 2, "{}", g.out);
    assert_eq!(decisions(&g.kept.0[&1]).len(), 2);
    assert_eq!(decisions(&g.kept.0[&2]).len(), 2);
    assert!(decisions(&g.kept.0[&1])[1].0 && !decisions(&g.kept.0[&2])[1].0);
}

/// Right code, and a reviewer that expects a wrong value of it.
fn reviewer_wrong() -> Model {
    Model {
        plans: [Ok(PLAN_ONE.into())].into(),
        files: files(&[("calc.py", &[RIGHT])]),
        reviews: [Ok(format!("REJECT: two and two is five{STANDS}"))].into(),
        ..Model::default()
    }
}

#[test]
fn the_person_says_which_value_is_right_and_right_code_ships() {
    let g = run_says("value-yes", reviewer_wrong(), &["yes", "yes"]);
    assert_eq!(g.code, 0, "{}", g.out);
    for said in [
        "run: calc.py, which the reviewer rejected",
        "tester: test_calc.py passed with this file",
        "reviewer: expects add(2, 2) to give 5",
        "tester: the box ran add(2, 2): the file gives 4",
        "run: which is right for add(2, 2): 4 or 5?",
        VALUE_ASK,
        "run: the person holds 4 right for add(2, 2)",
        "run: calc.py: shipped, sha256 ",
    ] {
        assert!(g.out.contains(said), "missing {said:?} in:\n{}", g.out);
    }
    assert!(!g.out.contains("try 2"), "{}", g.out);
    let d = decisions(&g.kept.0[&1]);
    assert_eq!(d, vec![(true, String::from("calc.py: the person shipped it over the reviewer: add(2, 2) gives 4, which the person holds right; the reviewer expected 5"))]);
}

#[test]
fn with_nobody_to_say_which_value_is_right_nothing_ships() {
    let g = run_says("value-eof", reviewer_wrong(), &["yes"]);
    assert_eq!(g.code, NOT_SHIPPED, "{}", g.out);
    let why = "nobody said which is right: add(2, 2) gives 4 and the reviewer expects 5";
    assert!(matches!(&g.ended[0], (_, Ended::NotShipped(w)) if w == why), "{:?}", g.ended);
    assert!(g.out.contains(&format!("run: calc.py: not shipped: {why}")), "{}", g.out);
    assert_eq!(g.files.0["calc.py"], b"def add(a, b):\n    return a + b\n", "written, not shipped");
}

#[test]
fn only_yes_is_a_yes() {
    for y in ["yes", "y", " YES ", "Yes\n"] {
        assert!(is_yes(y), "{y:?}");
    }
    for n in ["", "no", "yess", "ok", "sure"] {
        assert!(!is_yes(n), "{n:?}");
    }
}

#[test]
fn a_plan_whose_test_passes_with_no_code_is_refused_before_the_coder_writes() {
    // The plan refuses a test that does not import its module at the top,
    // so a test that passes before any code is one that asserts nothing of
    // it: the box shows it, and the task ends refused.
    let plan = "TASK calc.py\nFILE: test_calc.py\n```python\nimport unittest\ntry:\n    import calc\nexcept ImportError:\n    calc = None\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertTrue(True)\n```\n";
    let model = Model {
        plans: [Ok(plan.into())].into(),
        files: files(&[("calc.py", &[RIGHT])]),
        ..Model::default()
    };
    let g = run("vacuous", model, Some("yes"));
    assert_eq!(g.code, NOT_SHIPPED, "{}", g.out);
    assert!(
        g.out.contains("tester: test_calc.py: 1 passed, 0 failed, 1 ms, before any code"),
        "{}",
        g.out
    );
    assert!(g.out.contains(
        "not shipped: the sealed test passes before any code is written, so it proves nothing"
    ));
    assert!(g.files.0.is_empty(), "the coder wrote nothing");
    assert_eq!(g.box_runs, 1);
}

/// The boot that stayed red: the file passes every sealed test, and the
/// reviewer rejects it for a reason it cannot show. It is not held, and the
/// file ships; no check runs, as there is nothing to run.
#[test]
fn an_objection_with_nothing_to_check_is_not_held_and_the_file_ships() {
    let model = Model {
        plans: [Ok(PLAN_ONE.into())].into(),
        files: files(&[("calc.py", &[WRONG, RIGHT])]),
        reviews: [Ok("REJECT: The test_calc.py file does not cover all possible cases for adding two numbers, such as adding negative numbers.".into())].into(),
        ..Model::default()
    };
    let g = run("unheld", model, Some("yes"));
    assert_eq!(g.code, 0, "{}", g.out);
    for said in [
        "reviewer: rejects it: The test_calc.py file does not cover",
        "run: the reviewer named no input and no line to check its objection by, so the objection is not held",
        "run: calc.py: shipped, sha256 ",
    ] {
        assert!(g.out.contains(said), "missing {said:?} in:\n{}", g.out);
    }
    assert_eq!(g.box_checks, 0);
}

#[test]
fn an_objection_the_box_contradicts_is_said_so_and_the_file_ships() {
    let model = Model {
        plans: [Ok(PLAN_ONE.into())].into(),
        files: files(&[("calc.py", &[WRONG, RIGHT])]),
        reviews: [Ok(
            "REJECT: it fails for negative numbers\nINPUT: add(-1, -2)\nEXPECT: -3".into()
        )]
        .into(),
        ..Model::default()
    };
    let g = run("contradicted", model, Some("yes"));
    assert_eq!(g.code, 0, "{}", g.out);
    for said in [
        "tester: runs add(-1, -2) in the box; the reviewer expects -3",
        "tester: add(-1, -2): 1 passed, 0 failed",
        "run: the box ran add(-1, -2) and got -3, as the reviewer expects, so the objection is not held",
        "run: calc.py: shipped, sha256 ",
    ] {
        assert!(g.out.contains(said), "missing {said:?} in:\n{}", g.out);
    }
    assert_eq!((g.box_runs, g.box_checks), (3, 1), "red first, red, green, then the check");
    let k = kinds(&g.kept.0[&1]);
    assert_eq!(k.iter().filter(|x| *x == "TestRun").count(), 4, "{k:?}");
}

/// PLAN_TWO with its second task using the file of the first.
fn plan_uses() -> String {
    PLAN_TWO.replace("TASK words.py\n", "TASK words.py USES calc.py\n")
}

#[test]
fn a_task_that_uses_a_file_waits_until_it_ships() {
    let model = Model {
        plans: [Ok(plan_uses())].into(),
        files: files(&[("calc.py", &[WRONG, RIGHT]), ("words.py", &[UP])]),
        room: 2,
        ..Model::default()
    };
    let g = run("uses", model, Some("yes"));
    assert_eq!(g.code, 0, "{}", g.out);
    let at = |s: &str| g.out.find(s).unwrap_or_else(|| panic!("missing {s:?} in:\n{}", g.out));
    let waits = at("run 2: words.py waits until calc.py, which it uses, ships");
    let shipped = at("run 1: shipped calc.py");
    let starts = at("run 2: calc.py shipped; words.py, which uses it, starts");
    let red = at("tester 2: runs test_words.py before any code; it must fail");
    let writes = at("coder 2: writes words.py (try 1)");
    assert!(waits < shipped && shipped < starts && starts < red && red < writes, "{}", g.out);
    assert!(!g.out.contains("the coder writes 2 tasks in the same waves"), "{}", g.out);
    let asked: Vec<&String> = g.model.asked.iter().filter(|a| a.starts_with("You write")).collect();
    assert_eq!(asked.len(), 3, "calc.py twice, then words.py");
    assert!(asked[2].contains("words.py") && !asked[0].contains("words.py"));
}

#[test]
fn a_task_whose_used_file_is_not_shipped_ends_unshipped_unwritten() {
    let model = Model {
        plans: [Ok(plan_uses())].into(),
        files: files(&[("calc.py", &[WRONG, WRONG, WRONG, WRONG]), ("words.py", &[UP])]),
        room: 2,
        ..Model::default()
    };
    let g = run("uses-not", model, Some("yes"));
    assert_eq!(g.code, NOT_SHIPPED, "{}", g.out);
    let why = "calc.py, the file it uses, was not shipped";
    assert!(
        matches!(&g.ended[1], (t, Ended::NotShipped(w)) if t == "words.py" && w == why),
        "{:?}",
        g.ended
    );
    assert!(g.out.contains(&format!("run 2: not shipped: {why}")), "{}", g.out);
    assert!(!g.out.contains("writes words.py"), "{}", g.out);
    assert!(!g.model.asked.iter().any(|a| a.starts_with("You write") && a.contains("words.py")));
}

/// A program of words that calls the calc.py the first task ships.
const TWICE: &str =
    "FILE: words.py\n```python\nimport calc\n\n\ndef twice(s):\n    return calc.add(s, s)\n```\n";

#[test]
fn the_file_a_task_uses_is_laid_read_only_in_its_box_and_shown_to_the_coder() {
    let plan = plan_uses().replace(
        "self.assertEqual(words.up('ab'), 'AB')",
        "self.assertEqual(words.twice('ab'), 'abab')",
    );
    let model = Model {
        plans: [Ok(plan)].into(),
        files: files(&[("calc.py", &[RIGHT]), ("words.py", &[TWICE])]),
        room: 2,
        ..Model::default()
    };
    let g = run("laid", model, Some("yes"));
    assert_eq!(g.code, 0, "{}", g.out);
    assert!(g.out.contains("tester 2: test_words.py: 0 passed, 1 failed, 1 ms, before any code"));
    assert!(g.out.contains("tester 2: test_words.py: 1 passed, 0 failed"), "{}", g.out);
    let ask = g
        .model
        .asked
        .iter()
        .find(|a| a.starts_with("You write") && a.contains("words.py"))
        .unwrap();
    assert!(
        ask.contains("words.py uses calc.py, shipped already; it is laid beside it, read-only.")
            && ask.contains("def add(a, b):\n    return a + b\n"),
        "{ask}"
    );
    use std::os::unix::fs::PermissionsExt;
    let laid = format!("{}/drive-laid-2/calc.py", env!("CARGO_TARGET_TMPDIR"));
    let mode = std::fs::metadata(&laid).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o444, "{laid}");
    assert_eq!(std::fs::read(&laid).unwrap(), b"def add(a, b):\n    return a + b\n");
}

#[test]
fn the_check_of_an_objection_runs_with_the_file_the_task_uses_laid() {
    let plan = plan_uses().replace(
        "self.assertEqual(words.up('ab'), 'AB')",
        "self.assertEqual(words.twice('ab'), 'abab')",
    );
    let model = Model {
        plans: [Ok(plan)].into(),
        files: files(&[("calc.py", &[RIGHT]), ("words.py", &[TWICE])]),
        reviews: [
            Ok("APPROVE".into()),
            Ok("REJECT: it fails for one letter\nINPUT: twice('a')\nEXPECT: 'aa'".into()),
        ]
        .into(),
        room: 2,
        ..Model::default()
    };
    let g = run("laid-check", model, Some("yes"));
    assert_eq!(g.code, 0, "{}", g.out);
    assert!(g.out.contains("the box ran twice('a') and got 'aa', as the reviewer expects, so the objection is not held"), "{}", g.out);
}
