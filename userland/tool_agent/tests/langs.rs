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
//! Rust, C and Go goals, start to end, against a stand-in coder and a box that
//! runs the real shell script of the box with the sh, rustc and gcc of the
//! host: the sealed test goes red before any code, red on a wrong file,
//! green on a right one, and the reviewer is held to what the box shows; Go
//! with the go of the host and its library prebuilt by go_std.sh, and a go
//! image without the library ends the box before any build.

use std::collections::{BTreeMap, VecDeque};
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use agent_run::run::Ended;
use agent_run::tide::{Clock, Together};
use agent_run::{Answer, BoxEnd, Engine, Folder, Lang, Sealed, TestBox, Verdict};
use nonos_agent::drive::{goal_in, Boxes, Coder, Logs, Person, Ports, NOT_SHIPPED};
use nonos_agent::print::Printer;
use nonos_agent::script::{build_for, build_of, driver_sh_in, verdict, GO_STD, NO_GO_STD};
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
const GO_PLAN: &str = "TASK calc.go\nFILE: calc_test.go\n```go\npackage calc\n\nimport \"testing\"\n\nfunc TestAdds(t *testing.T) {\n\tif Add(2, 3) != 5 {\n\t\tt.Fatal(\"2+3\")\n\t}\n}\n\nfunc TestNegative(t *testing.T) {\n\tif Add(-1, -2) != -3 {\n\t\tt.Fatal(\"-1+-2\")\n\t}\n}\n```\n";
const GO_WRONG: &str =
    "FILE: calc.go\n```go\npackage calc\n\nfunc Add(a, b int) int { return a - b }\n```\n";
const GO_RIGHT: &str =
    "FILE: calc.go\n```go\npackage calc\n\nfunc Add(a, b int) int { return a + b }\n```\n";

/// The Go build cache of the library, as the go image carries it, laid by
/// go_std.sh with the go of the host, once for all the tests.
fn go_std() -> &'static str {
    static STD: OnceLock<String> = OnceLock::new();
    STD.get_or_init(|| {
        let dir = format!("{}/go-std", env!("CARGO_TARGET_TMPDIR"));
        if !std::path::Path::new(&format!("{dir}/done")).exists() {
            let _ = std::fs::remove_dir_all(&dir);
            let made = Command::new("sh")
                .args([concat!(env!("CARGO_MANIFEST_DIR"), "/go_std.sh"), &dir])
                .status()
                .unwrap();
            assert!(made.success(), "go_std.sh");
            std::fs::write(format!("{dir}/done"), b"").unwrap();
        }
        dir
    })
}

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
        let mut script = driver_sh_in(
            &self.dir,
            build_for(self.lang, test.0).unwrap(),
            files,
            test,
            &word,
            sealed,
        );
        if self.lang == Lang::Go {
            script = script.replace(GO_STD, go_std());
        }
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
fn a_go_goal_builds_goes_red_then_green_and_ships() {
    let (code, ended, out, files, _) =
        run("go", Lang::Go, model(GO_PLAN, &[GO_WRONG, GO_RIGHT], &["APPROVE"]));
    assert_eq!(code, 0, "{out}");
    assert!(matches!(&ended[0], (t, Ended::Shipped { .. }) if t == "calc.go"), "{ended:?}");
    for said in [
        "tester: calc_test.go: 0 passed, 1 failed, 1 ms, before any code",
        "tester: calc_test.go: 0 passed, 2 failed",
        "tester: what failed: the cases TestAdds, TestNegative",
        "tester: calc_test.go: 2 passed, 0 failed",
        "run: calc.go: shipped, sha256 ",
    ] {
        assert!(out.contains(said), "missing {said:?} in:\n{out}");
    }
    assert!(files.0["calc.go"].starts_with(b"package calc"));
    // The library is read through links into the prebuilt cache; what the
    // run writes in its own cache is its files alone.
    let cache = format!("{}/langs-go-1/.gocache", env!("CARGO_TARGET_TMPDIR"));
    let (mut links, mut written) = (0, 0);
    for d in std::fs::read_dir(&cache).unwrap().flatten().filter(|d| d.path().is_dir()) {
        for e in std::fs::read_dir(d.path()).unwrap().flatten() {
            let m = std::fs::symlink_metadata(e.path()).unwrap();
            if m.file_type().is_symlink() {
                links += 1;
            } else {
                written += m.len();
            }
        }
    }
    assert!(links > 100, "{links} links");
    assert!(written < 4 << 20, "{written} bytes written in the cache of the run");
}

#[test]
fn a_go_objection_is_run_as_a_go_test_and_asked_of_the_person() {
    let review = "REJECT: two and two is five\nINPUT: Add(2, 2)\nEXPECT: 5";
    let (code, _, out, _, _) =
        run_says("go-value", Lang::Go, model(GO_PLAN, &[GO_RIGHT], &[review]), &["yes", "yes"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("tester: Add(2, 2): 0 passed, 1 failed"), "{out}");
    assert!(out.contains("tester: the box ran Add(2, 2): the file gives 4"), "{out}");
    let review = "REJECT: it fails for negative numbers\nINPUT: Add(-5, 2)\nEXPECT: -3";
    let (code, _, out, _, _) =
        run("go-contradicted", Lang::Go, model(GO_PLAN, &[GO_RIGHT], &[review]));
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("the box ran Add(-5, 2) and got -3, as the reviewer expects, so the objection is not held"), "{out}");
}

#[test]
fn a_go_box_without_the_prebuilt_library_ends_before_any_build() {
    let dir = format!("{}/langs-go-nostd", env!("CARGO_TARGET_TMPDIR"));
    let files = vec![("calc.go".to_string(), b"package calc\n".to_vec())];
    let script = driver_sh_in(
        &dir,
        build_of(Lang::Go).unwrap(),
        &files,
        ("calc_test.go", "package calc\n"),
        "w",
        true,
    )
    .replace(GO_STD, &format!("{dir}-missing"));
    let mut child =
        Command::new("sh").arg("-s").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(112), "{said}");
    assert!(said.contains(NO_GO_STD), "{said}");
    assert!(verdict(&out.stdout, "w").is_err(), "no verdict: {said}");
    assert!(!std::path::Path::new(&format!("{dir}/calc.go")).exists(), "nothing laid");
}

const RUST_MAIN_TASK: &str = r#"TASK main.rs USES calc.rs
FILE: test_main.rs
```rust
use std::process::Command;

fn run(args: &[&str]) -> String {
    let out = Command::new("./prog").args(args).output().unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

#[test]
fn sums() {
    assert_eq!(run(&["2", "3", "4"]), "9");
}

#[test]
fn none() {
    assert_eq!(run(&[]), "0");
}
```
"#;
const RUST_MAIN: &str = r#"FILE: main.rs
```rust
mod calc;

fn main() {
    let total = std::env::args().skip(1).map(|a| a.parse::<i64>().unwrap()).fold(0, calc::add);
    println!("{total}");
}
```
"#;
const C_MAIN_TASK: &str = r#"TASK main.c USES calc.c
FILE: test_main.c
```c
#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <string.h>

static int says(const char *cmd, const char *want)
{
    char got[64] = "";
    FILE *p = popen(cmd, "r");
    if (!p) return 0;
    if (!fgets(got, sizeof got, p)) got[0] = 0;
    pclose(p);
    got[strcspn(got, "\n")] = 0;
    return strcmp(got, want) == 0;
}

int main(void)
{
    int bad = 0;
    if (says("./prog 2 3 4", "9")) printf("ok sums\n"); else { printf("not ok sums\n"); bad = 1; }
    if (says("./prog", "0")) printf("ok none\n"); else { printf("not ok none\n"); bad = 1; }
    return bad;
}
```
"#;
const C_MAIN: &str = r#"FILE: main.c
```c
#include <stdio.h>
#include <stdlib.h>

int add(int a, int b);

int main(int argc, char **argv)
{
    int total = 0;
    for (int i = 1; i < argc; i++) total = add(total, atoi(argv[i]));
    printf("%d\n", total);
    return 0;
}
```
"#;

/// The goal of a library and a program that uses it, start to end: the
/// program waits for the library, is built as ./prog with it laid beside,
/// goes red before any code and on a wrong program, green on a right one.
fn library_and_program(case: &'static str, lang: Lang, plan: String, files: &[&str]) -> String {
    let model = Model {
        plans: [Ok(plan)].into(),
        files: files.iter().map(|f| Ok(f.to_string())).collect(),
        ..Model::default()
    };
    let (code, ended, out, _, _) = run(case, lang, model);
    assert_eq!(code, 0, "{out}");
    assert_eq!(ended.len(), 2, "{ended:?}");
    assert!(ended.iter().all(|(_, e)| matches!(e, Ended::Shipped { .. })), "{ended:?}");
    out
}

#[test]
fn a_rust_library_and_a_program_that_uses_it_ship_in_order() {
    let wrong = RUST_MAIN.replace("println!(\"{total}\")", "println!(\"{}\", total + 1)");
    let plan = format!("{RUST_PLAN}{RUST_MAIN_TASK}");
    let out = library_and_program("rust-prog", Lang::Rust, plan, &[RUST_RIGHT, &wrong, RUST_MAIN]);
    for said in [
        "run 2: main.rs waits until calc.rs, which it uses, ships",
        "run 2: calc.rs shipped; main.rs, which uses it, starts",
        "tester 2: test_main.rs: 0 passed, 1 failed, 1 ms, before any code",
        "tester 2: test_main.rs: 0 passed, 2 failed",
        "tester 2: test_main.rs: 2 passed, 0 failed",
        "run: main.rs: shipped, sha256 ",
    ] {
        assert!(out.contains(said), "missing {said:?} in:\n{out}");
    }
    // Rust runs the cases on threads of its own, in no fixed order.
    let failed =
        ["none, sums", "sums, none"].map(|c| format!("tester 2: what failed: the cases {c}"));
    assert!(failed.iter().any(|f| out.contains(f.as_str())), "{out}");
}

#[test]
fn a_c_library_and_a_program_that_uses_it_ship_in_order() {
    let wrong = C_MAIN.replace("printf(\"%d\\n\", total);", "printf(\"%d\\n\", total + 1);");
    assert_ne!(wrong, C_MAIN);
    let plan = format!("{C_PLAN}{C_MAIN_TASK}");
    let out = library_and_program("c-prog", Lang::C, plan, &[C_RIGHT, &wrong, C_MAIN]);
    for said in [
        "run 2: main.c waits until calc.c, which it uses, ships",
        "tester 2: test_main.c: 0 passed, 1 failed, 1 ms, before any code",
        "tester 2: test_main.c: 0 passed, 2 failed",
        "tester 2: what failed: the cases sums, none",
        "tester 2: test_main.c: 2 passed, 0 failed",
        "run: main.c: shipped, sha256 ",
    ] {
        assert!(out.contains(said), "missing {said:?} in:\n{out}");
    }
}
