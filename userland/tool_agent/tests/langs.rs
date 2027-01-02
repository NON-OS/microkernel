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
//! Rust and C goals, start to end, against a stand-in coder and a box that
//! runs the real shell script of the box with the sh, rustc and gcc of the
//! host: the sealed test goes red before any code, red on a wrong file,
//! green on a right one, the reviewer is held to what the box shows, and
//! Go is refused in words before anything is asked.

use std::collections::{BTreeMap, VecDeque};
use std::io::Write;
use std::process::{Command, Stdio};

use agent_run::run::Ended;
use agent_run::tide::{Clock, Together};
use agent_run::{Answer, BoxEnd, Engine, Folder, Lang, Sealed, TestBox, Verdict};
use nonos_agent::drive::{goal_in, Boxes, Coder, Logs, Person, Ports, NOT_SHIPPED, NO_FIT};
use nonos_agent::print::Printer;
use nonos_agent::script::{build_of, driver_sh_in, verdict};
use nonos_eventlog::LogHeader;

const RUST_PLAN: &str = "TASK calc.rs\nFILE: test_calc.rs\n```rust\n#[path = \"calc.rs\"]\nmod calc;\n\n#[test]\nfn adds() {\n    assert_eq!(calc::add(2, 3), 5);\n}\n\n#[test]\nfn negative() {\n    assert_eq!(calc::add(-1, -2), -3);\n}\n```\n";
const RUST_WRONG: &str =
    "FILE: calc.rs\n```rust\npub fn add(a: i64, b: i64) -> i64 {\n    a - b\n}\n```\n";
const RUST_RIGHT: &str =
    "FILE: calc.rs\n```rust\npub fn add(a: i64, b: i64) -> i64 {\n    a + b\n}\n```\n";
const RUST_BROKEN: &str =
    "FILE: calc.rs\n```rust\npub fn add(a: i64, b: i64) -> i64 {\n    a +\n}\n```\n";
const C_PLAN: &str = "TASK calc.c\nFILE: test_calc.c\n```c\n#include <stdio.h>\nint add(int a, int b);\nint main(void)\n{\n    int bad = 0;\n    if (add(2, 3) == 5) printf(\"ok adds\\n\"); else { printf(\"not ok adds\\n\"); bad = 1; }\n    if (add(-1, -2) == -3) printf(\"ok negative\\n\"); else { printf(\"not ok negative\\n\"); bad = 1; }\n    return bad;\n}\n```\n";
const C_WRONG: &str = "FILE: calc.c\n```c\nint add(int a, int b) { return a - b; }\n```\n";
const C_RIGHT: &str = "FILE: calc.c\n```c\nint add(int a, int b) { return a + b; }\n```\n";

#[derive(Default)]
struct Model {
    plans: VecDeque<Answer>,
    files: VecDeque<Answer>,
    reviews: VecDeque<Answer>,
    asked: Vec<String>,
}

impl Engine for Model {
    fn ask(&mut self, prompt: &str, _: u32) -> Answer {
        self.asked.push(prompt.to_string());
        if prompt.starts_with("You plan") {
            return self.plans.pop_front().unwrap_or(Err("no plan left"));
        }
        if prompt.starts_with("You review") {
            return self.reviews.pop_front().unwrap_or(Ok("APPROVE".into()));
        }
        self.files.pop_front().unwrap_or(Err("no file left"))
    }
}

impl Coder for Model {
    fn engine(&mut self) -> &mut dyn Engine {
        self
    }
    fn together(&mut self, asks: &[(&str, u32)], _: &mut dyn FnMut(usize, &str)) -> Together {
        let answers = asks.iter().map(|(p, n)| self.ask(p, *n)).collect();
        Together { answers, held: asks.len(), refused: None }
    }
}

/// The lines the person types, then the end of input.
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
        self.0.insert(path.into(), bytes.to_vec());
        Ok(())
    }
}

/// The box: the shell script of the box run by the sh of the host.
struct Sh {
    dir: String,
    lang: Lang,
    sealed: Sealed,
    runs: u32,
    checks: u32,
}

impl Sh {
    fn go(
        &mut self,
        files: &[(String, Vec<u8>)],
        test: (&str, &str),
        sealed: bool,
    ) -> Result<Verdict, BoxEnd> {
        let word = format!("w{}", self.runs + self.checks);
        let script =
            driver_sh_in(&self.dir, build_of(self.lang).unwrap(), files, test, &word, sealed);
        let mut child = Command::new("sh")
            .arg("-s")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        let v =
            verdict(&out.stdout, &word).map_err(|why| BoxEnd { why, started: true, exit: 1 })?;
        Ok(Verdict {
            passed: v.passed,
            failed: v.failed,
            duration_ms: 1,
            said: v.said,
            sealed_digest: v.sealed,
        })
    }
}

impl TestBox for Sh {
    fn run(&mut self, files: &[(String, Vec<u8>)]) -> Result<Verdict, BoxEnd> {
        self.runs += 1;
        let s = self.sealed.clone();
        self.go(files, (&s.path, &s.text), true)
    }
    fn check(
        &mut self,
        files: &[(String, Vec<u8>)],
        test: (&str, &str),
    ) -> Result<Verdict, BoxEnd> {
        self.checks += 1;
        self.go(files, test, false)
    }
}

struct ShBoxes {
    case: &'static str,
    lang: Lang,
}
impl Boxes for ShBoxes {
    fn test_box(&mut self, task: usize, sealed: &Sealed) -> Box<dyn TestBox + '_> {
        let dir = format!("{}/langs-{}-{task}", env!("CARGO_TARGET_TMPDIR"), self.case);
        Box::new(Sh { dir, lang: self.lang, sealed: sealed.clone(), runs: 0, checks: 0 })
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

fn run(
    case: &'static str,
    lang: Lang,
    model: Model,
) -> (i32, Vec<(String, Ended)>, String, Files, Model) {
    run_says(case, lang, model, &["yes"])
}

fn run_says(
    case: &'static str,
    lang: Lang,
    mut model: Model,
    says: &[&'static str],
) -> (i32, Vec<(String, Ended)>, String, Files, Model) {
    let mut out = Printer::new(Vec::new());
    let mut files = Files::default();
    let mut boxes = ShBoxes { case, lang };
    let (mut kept, mut clock) = (Kept::default(), Tick(0));
    let ports = Ports { folder: &mut files, boxes: &mut boxes, logs: &mut kept, clock: &mut clock };
    let mut person = Says(says.iter().copied().collect());
    let done = goal_in(lang, "add two numbers", &mut model, &mut person, ports, &mut out);
    (done.code, done.ended, String::from_utf8(out.out).unwrap(), files, model)
}

fn model(plan: &str, files: &[&str], reviews: &[&str]) -> Model {
    Model {
        plans: [Ok(plan.to_string())].into(),
        files: files.iter().map(|f| Ok(f.to_string())).collect(),
        reviews: reviews.iter().map(|r| Ok(r.to_string())).collect(),
        ..Model::default()
    }
}

#[test]
fn a_rust_goal_builds_goes_red_then_green_and_ships() {
    let (code, ended, out, files, m) =
        run("rust", Lang::Rust, model(RUST_PLAN, &[RUST_WRONG, RUST_RIGHT], &["APPROVE"]));
    assert_eq!(code, 0, "{out}");
    assert!(matches!(&ended[0], (t, Ended::Shipped { .. }) if t == "calc.rs"), "{ended:?}");
    for said in [
        "run: the files are Rust; each test is built in the rust image of the box",
        "run: step 1 of 4: the planner writes a sealed test for each file",
        "run: step 2 of 4: you read the tests and say yes or no",
        "run: step 3 of 4: each test runs before any code, and must fail",
        "run: step 4 of 4: the coder writes, the tester builds and runs the test, the reviewer reads",
        "tester: test_calc.rs: 0 passed, 1 failed, 1 ms, before any code",
        "tester: test_calc.rs: 0 passed, 2 failed",
        "tester: test_calc.rs: 2 passed, 0 failed",
        "tester: what failed: the cases ",
        "reviewer: approves it",
        "run: calc.rs: shipped, sha256 ",
    ] {
        assert!(out.contains(said), "missing {said:?} in:\n{out}");
    }
    assert!(files.0["calc.rs"].starts_with(b"pub fn add"));
    assert!(m.asked[0].starts_with("You plan Rust work"), "{}", m.asked[0]);
    assert!(m.asked[1].starts_with("You write Rust"), "{}", m.asked[1]);
    assert!(m.asked.iter().any(|a| a.starts_with("You review Rust code")));
}

#[test]
fn a_rust_file_that_does_not_build_fails_its_try_with_what_rustc_said() {
    let (code, _, out, _, m) =
        run("rust-broken", Lang::Rust, model(RUST_PLAN, &[RUST_BROKEN, RUST_RIGHT], &["APPROVE"]));
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("tester: test_calc.rs: 0 passed, 1 failed"), "{out}");
    assert!(out.contains("tester: what failed: it did not build: error"), "{out}");
    let told = m.asked.iter().filter(|a| a.starts_with("You write Rust")).nth(1).unwrap();
    assert!(told.contains("error"), "the coder is told what rustc said:\n{told}");
}

#[test]
fn a_rust_objection_is_run_as_a_rust_test_and_held_to_what_it_shows() {
    let review = "REJECT: it fails for negative numbers\nINPUT: add(-5, 2)\nEXPECT: -3";
    let (code, _, out, _, _) =
        run("rust-objection", Lang::Rust, model(RUST_PLAN, &[RUST_RIGHT], &[review]));
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("tester: add(-5, 2): 1 passed, 0 failed"), "{out}");
    assert!(out.contains("the box ran add(-5, 2) and got -3, as the reviewer expects, so the objection is not held"), "{out}");
    let review = "REJECT: no\nINPUT: add(1, 2, 3)\nEXPECT: 6";
    let (code, _, out, _, _) =
        run("rust-nobuild", Lang::Rust, model(RUST_PLAN, &[RUST_RIGHT], &[review]));
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(
            "the call add(1, 2, 3) does not build against the file, so the objection is not held"
        ),
        "{out}"
    );
}

#[test]
fn a_c_goal_builds_goes_red_then_green_and_ships() {
    let (code, ended, out, _, _) =
        run("c", Lang::C, model(C_PLAN, &[C_WRONG, C_RIGHT], &["APPROVE"]));
    assert_eq!(code, 0, "{out}");
    assert!(matches!(&ended[0], (t, Ended::Shipped { .. }) if t == "calc.c"), "{ended:?}");
    for said in [
        "tester: test_calc.c: 0 passed, 1 failed, 1 ms, before any code",
        "tester: test_calc.c: 0 passed, 2 failed",
        "not ok negative",
        "tester: what failed: the cases adds, negative",
        "tester: test_calc.c: 2 passed, 0 failed",
        "run: calc.c: shipped, sha256 ",
    ] {
        assert!(out.contains(said), "missing {said:?} in:\n{out}");
    }
}

#[test]
fn a_c_objection_the_box_bears_out_goes_back_to_the_coder() {
    let review = "REJECT: it answers 5 for everything\nINPUT: add(1, 1)\nEXPECT: 2";
    let fixed = "FILE: calc.c\n```c\nint add(int a, int b) { return (a == -1) ? -3 : 5; }\n```\n";
    let (code, _, out, _, m) = run_says(
        "c-objection",
        Lang::C,
        model(C_PLAN, &[fixed, C_RIGHT], &[review, "APPROVE"]),
        &["yes", "no"],
    );
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("tester: add(1, 1): 0 passed, 1 failed"), "{out}");
    assert!(out.contains("tester: the box ran add(1, 1): the file gives 5"), "{out}");
    let told = m.asked.iter().filter(|a| a.starts_with("You write C")).nth(1).unwrap();
    assert!(told.contains("add(1, 1) should give 2"), "{told}");
}

#[test]
fn a_value_the_reviewer_expects_wrongly_is_asked_of_the_person_in_rust_and_c() {
    let review = "REJECT: two and two is five\nINPUT: add(2, 2)\nEXPECT: 5";
    let (code, _, out, _, _) = run_says(
        "rust-value",
        Lang::Rust,
        model(RUST_PLAN, &[RUST_RIGHT], &[review]),
        &["yes", "yes"],
    );
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("tester: the box ran add(2, 2): the file gives 4"), "{out}");
    assert!(out.contains("run: the person holds 4 right for add(2, 2)"), "{out}");
    let (code, ended, out, _, _) =
        run_says("c-value", Lang::C, model(C_PLAN, &[C_RIGHT], &[review]), &["yes"]);
    assert_eq!(code, NOT_SHIPPED, "{out}");
    assert!(out.contains("tester: the box ran add(2, 2): the file gives 4"), "{out}");
    let why = "nobody said which is right: add(2, 2) gives 4 and the reviewer expects 5";
    assert!(matches!(&ended[0], (_, Ended::NotShipped(w)) if w == why), "{ended:?}");
}

#[test]
fn go_is_refused_in_words_before_anything_is_asked() {
    let (code, ended, out, _, m) = run("go", Lang::Go, model("", &[], &[]));
    assert_eq!(code, NO_FIT);
    assert!(ended.is_empty() && m.asked.is_empty());
    assert!(out.contains("run: not started: Go does not fit the box the agent may start"), "{out}");
    assert!(
        out.contains("16 MiB in /tmp") && out.contains("4 GB") && out.contains("8 GB"),
        "{out}"
    );
}
