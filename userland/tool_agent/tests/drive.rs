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
use nonos_agent::drive::{goal, is_yes, Boxes, Coder, Logs, Person, Ports, NOT_SHIPPED, NO_PLAN};
use nonos_agent::print::Printer;
use nonos_agent::script::{driver_in, verdict};
use nonos_eventlog::{Event, LogHeader, LogReader};

const PLAN_ONE: &str = "TASK calc.py\nFILE: test_calc.py\n```python\nimport unittest\nimport calc\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertEqual(calc.add(2, 3), 5)\n```\n";
const PLAN_TWO: &str = "TASK calc.py\nFILE: test_calc.py\n```python\nimport unittest\nimport calc\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertEqual(calc.add(2, 3), 5)\n```\nTASK words.py\nFILE: test_words.py\n```python\nimport unittest\nimport words\n\nclass T(unittest.TestCase):\n    def test_up(self):\n        self.assertEqual(words.up('ab'), 'AB')\n```\n";
const WRONG: &str = "FILE: calc.py\n```python\ndef add(a, b):\n    return a - b\n```\n";
const RIGHT: &str = "FILE: calc.py\n```python\ndef add(a, b):\n    return a + b\n```\n";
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

struct Says(Option<&'static str>);
impl Person for Says {
    fn answer(&mut self) -> Option<String> {
        self.0.take().map(String::from)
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
}

impl TestBox for HostBox {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        *self.runs.borrow_mut() += 1;
        let _ = std::fs::remove_dir_all(&self.dir);
        let script = driver_in(&self.dir, files, &self.sealed.path, &self.sealed.text, "w");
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
}
impl Boxes for HostBoxes {
    fn test_box(&mut self, task: usize, sealed: &Sealed) -> Box<dyn TestBox + '_> {
        let dir = format!("{}/drive-{}-{task}", env!("CARGO_TARGET_TMPDIR"), self.case);
        Box::new(HostBox { dir, sealed: sealed.clone(), runs: self.runs.clone() })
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
}

fn run(case: &'static str, mut model: Model, yes: Option<&'static str>) -> Goal {
    let mut printer = Printer::new(Vec::new());
    let mut files = Files::default();
    let runs = Rc::new(RefCell::new(0));
    let mut boxes = HostBoxes { case, runs: runs.clone() };
    let mut kept = Kept::default();
    let mut clock = Tick(0);
    let ports = Ports { folder: &mut files, boxes: &mut boxes, logs: &mut kept, clock: &mut clock };
    let done = goal("add numbers", &mut model, &mut Says(yes), ports, &mut printer);
    let out = String::from_utf8(printer.out).unwrap();
    let box_runs = *runs.borrow();
    Goal { code: done.code, ended: done.ended, out, files, kept, model, box_runs }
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

#[test]
fn a_planner_that_gives_no_plan_twice_ends_the_goal_before_it_starts() {
    let model = Model {
        plans: [Ok("nothing".into()), Ok("still nothing".into())].into(),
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
        files: files(&[("calc.py", &[RIGHT, RIGHT])]),
        reviews: [Ok("REJECT: it has no docstring".into()), Ok("APPROVE".into())].into(),
        ..Model::default()
    };
    let g = run("review", model, Some("yes"));
    assert_eq!(g.code, 0);
    assert!(g.out.contains("reviewer: rejects it: it has no docstring"));
    assert_eq!(g.box_runs, 3);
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
