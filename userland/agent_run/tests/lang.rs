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
//! The language of a run: how its files and tests are named, what a sealed
//! test must hold to prove its task in each language, and how an objection
//! is written as a test of that language, or not at all.

use agent_run::objection::{check_of, outside_in};
use agent_run::plan::{ask_in, tasks_in};
use agent_run::prompt::ask_in as coder_ask;
use agent_run::review::ask_in as review_ask;
use agent_run::{Lang, Sealed};

fn plan(lang: Lang, target: &str, test: &str, body: &str) -> Result<usize, String> {
    let answer = format!("TASK {target}\nFILE: {test}\n```{}\n{body}```\n", lang.fence());
    tasks_in(lang, &answer).map(|t| t.len())
}

#[test]
fn each_language_names_its_files_and_tests() {
    assert_eq!(Lang::parse("Rust"), Some(Lang::Rust));
    assert_eq!(Lang::parse("golang"), Some(Lang::Go));
    assert_eq!(Lang::parse("cobol"), None);
    assert_eq!(
        (Lang::Rust.target("calc"), Lang::Rust.test("calc")),
        ("calc.rs".into(), "test_calc.rs".into())
    );
    assert_eq!(
        (Lang::C.target("calc"), Lang::C.test("calc")),
        ("calc.c".into(), "test_calc.c".into())
    );
    assert_eq!(Lang::Go.test("calc"), "calc_test.go");
    assert_eq!(Lang::Rust.stem("calc.rs"), Some("calc"));
    assert_eq!(Lang::Rust.stem("calc.py"), None);
    assert_eq!(
        (Lang::Python.image(), Lang::Rust.image(), Lang::C.image()),
        (None, Some("rust"), Some("gcc"))
    );
}

#[test]
fn a_rust_test_must_bring_in_its_module_and_hold_a_test() {
    let good = "#[path = \"calc.rs\"]\nmod calc;\n\n#[test]\nfn adds() {\n    assert_eq!(calc::add(2, 3), 5);\n}\n";
    assert_eq!(plan(Lang::Rust, "calc.rs", "test_calc.rs", good), Ok(1));
    let cases = [
        ("calc.rs", "calc_test.rs", good, "not test_calc.rs"),
        ("calc.py", "test_calc.rs", good, "not a Rust module name"),
        ("calc.rs", "test_calc.rs", "mod calc;\n#[test]\nfn a() {}\n", "with #[path]"),
        ("calc.rs", "test_calc.rs", "#[path = \"calc.rs\"]\nmod calc;\nfn a() {}\n", "no #[test]"),
        (
            "calc.rs",
            "test_calc.rs",
            "extern crate rand;\n#[path = \"calc.rs\"]\nmod calc;\n#[test]\nfn a() {}\n",
            "outside the standard library",
        ),
    ];
    for (target, test, body, why) in cases {
        let got = plan(Lang::Rust, target, test, body).unwrap_err();
        assert!(got.contains(why), "{why}: {got}");
    }
}

#[test]
fn a_c_test_has_a_main_prints_its_cases_and_does_not_include_the_file() {
    let good = "#include <stdio.h>\nint add(int, int);\nint main(void) { if (add(1, 1) == 2) printf(\"ok a\\n\"); else { printf(\"not ok a\\n\"); return 1; } return 0; }\n";
    assert_eq!(plan(Lang::C, "calc.c", "test_calc.c", good), Ok(1));
    let inc = good.replace("int add(int, int);", "#include \"calc.c\"");
    assert!(plan(Lang::C, "calc.c", "test_calc.c", &inc).unwrap_err().contains("includes calc.c"));
    assert!(plan(Lang::C, "calc.c", "test_calc.c", "int f(void) { return 0; }\n")
        .unwrap_err()
        .contains("no main"));
    let quiet = "int add(int, int);\nint main(void) { return add(1, 1) != 2; }\n";
    assert!(plan(Lang::C, "calc.c", "test_calc.c", quiet).unwrap_err().contains("ok and not ok"));
}

#[test]
fn the_planner_the_coder_and_the_reviewer_are_told_the_language() {
    let p = ask_in(Lang::Rust, "add", None);
    assert!(
        p.starts_with("You plan Rust work")
            && p.contains("TASK <module>.rs")
            && p.contains("FILE: test_<module>.rs")
            && p.contains("```rust"),
        "{p}"
    );
    assert!(p.contains("#[path = \"<module>.rs\"]"), "{p}");
    let p = ask_in(Lang::C, "add", None);
    assert!(p.contains("prints `ok <case>` or `not ok <case>`"), "{p}");
    assert!(!p.contains("\n         "), "{p}");
    let sealed = Sealed::new("test_calc.rs", "#[test]\nfn a() {}\n");
    let c = coder_ask(Lang::Rust, "add", "calc.rs", &sealed, None);
    assert!(c.starts_with("You write Rust") && c.contains("```rust\n#[test]"), "{c}");
    let r = review_ask(
        Lang::C,
        "add",
        "calc.c",
        "int add(int a, int b) { return a + b; }\n",
        &Sealed::new("test_calc.c", ""),
    );
    assert!(
        r.starts_with("You review C code")
            && r.contains("```c\n")
            && r.contains("strings in double quotes, true and false"),
        "{r}"
    );
}

#[test]
fn an_objection_is_written_in_the_language_of_the_file_or_not_at_all() {
    let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (path, text) = check_of(Lang::Rust, "calc.rs", "add", &args(&["-1", "-2"]), "-3").unwrap();
    assert_eq!(path, "objection_check.rs");
    assert!(
        text.contains("#[path = \"calc.rs\"]\nmod calc;")
            && text.contains("let got = calc::add(-1, -2);")
            && text.contains("println!(\"got: {:?}\", got);")
            && text.contains("assert_eq!(got, -3);"),
        "{text}"
    );
    let (path, text) = check_of(Lang::C, "calc.c", "up", &args(&["'ab'"]), "\"AB\"").unwrap();
    assert_eq!(path, "objection_check.c");
    assert!(
        text.contains("#include \"calc.c\"")
            && text.contains("__typeof__(up(\"ab\")) got = up(\"ab\");")
            && text.contains("GOT(got);")
            && text.contains("got != 0 && strcmp(got, \"AB\") == 0"),
        "{text}"
    );
    let (_, text) = check_of(Lang::C, "calc.c", "even", &args(&["2"]), "True").unwrap();
    assert!(text.contains("got = even(2);") && text.contains("(got == 1)"), "{text}");
    assert_eq!(
        check_of(Lang::Rust, "calc.rs", "sum", &args(&["[1, 2]"]), "3"),
        None,
        "a list is not written in Rust"
    );
    assert_eq!(check_of(Lang::C, "calc.c", "f", &args(&["None"]), "0"), None);
    assert_eq!(check_of(Lang::C, "calc.c", "f", &args(&["'a\"b'"]), "0"), None);
    let (path, text) = check_of(Lang::Go, "calc.go", "Add", &args(&["1", "'a'"]), "true").unwrap();
    assert_eq!(path, "objection_check_test.go");
    assert!(
        text.starts_with("package calc\n")
            && text.contains("got := Add(1, \"a\")")
            && text.contains("fmt.Printf(\"got: %#v\\n\", got)")
            && text.contains("if got != true {"),
        "{text}"
    );
    assert_eq!(check_of(Lang::Go, "calc.go", "Add", &args(&["[1]"]), "1"), None);
    assert!(check_of(Lang::Python, "calc.py", "add", &args(&["[1]"]), "[1]").is_some());
}

#[test]
fn a_line_reaches_outside_by_the_calls_of_its_language() {
    for yes in [
        "    let s = std::fs::read_to_string(\"/etc/passwd\");",
        "use std::process::Command;",
        "    unsafe { x() }",
    ] {
        assert!(outside_in(Lang::Rust, yes), "{yes}");
    }
    for no in ["    a + b", "// std::fs is not used", "let myunsafe = 1;"] {
        assert!(!outside_in(Lang::Rust, no), "{no}");
    }
    for yes in ["\tb, _ := os.ReadFile(\"/etc/passwd\")", "\tc, _ := net.Dial(\"tcp\", a)"] {
        assert!(outside_in(Lang::Go, yes), "{yes}");
    }
    for no in ["\treturn a + b", "// os.ReadFile is not used", "\tx := math.Cos.y"] {
        assert!(!outside_in(Lang::Go, no), "{no}");
    }
    for yes in [
        "    FILE *f = fopen(\"/etc/passwd\", \"r\");",
        "    system(\"ls\");",
        "char *h = getenv(\"HOME\");",
    ] {
        assert!(outside_in(Lang::C, yes), "{yes}");
    }
    for no in ["    return a + b;", "int reopen_count = 0;", "// fopen later"] {
        assert!(!outside_in(Lang::C, no), "{no}");
    }
}

#[test]
fn a_program_is_proved_by_a_test_that_runs_it() {
    assert!(Lang::Rust.program("main") && Lang::C.program("main"));
    assert!(
        !Lang::Rust.program("calc") && !Lang::Python.program("main") && !Lang::Go.program("main")
    );
    let rust = "use std::process::Command;\n#[test]\nfn a() { Command::new(\"./prog\"); }\n";
    assert_eq!(Lang::Rust.proves(rust, "main", "test_main.rs"), Ok(()));
    assert_eq!(
        Lang::Rust.proves("#[test]\nfn a() {}\n", "main", "test_main.rs"),
        Err(String::from("test_main.rs does not run ./prog, the program it proves"))
    );
    assert!(
        Lang::Rust.proves(rust, "calc", "test_calc.rs").is_err(),
        "a library test brings it in"
    );
    let c = "int main(void) { popen(\"./prog 1\", \"r\"); printf(\"ok a\\n\"); printf(\"not ok a\\n\"); }\n";
    assert_eq!(Lang::C.proves(c, "main", "test_main.c"), Ok(()));
    assert!(Lang::C.proves(&c.replace("./prog", "./other"), "main", "test_main.c").is_err());
    assert!(Lang::Rust.program_harness().unwrap().contains("built as ./prog"));
    assert!(Lang::C.program_harness().unwrap().contains("popen"));
    assert_eq!(Lang::Python.program_harness(), None);
    assert!(
        ask_in(Lang::Rust, "a sum program", None).contains("A program is the task file main.rs")
    );
    assert!(ask_in(Lang::C, "a sum program", None).contains("A program is the task file main.c"));
    assert!(!ask_in(Lang::Python, "g", None).contains("A program is"));
    let args = vec![String::from("2")];
    let (_, text) = check_of(Lang::C, "main.c", "twice", &args, "4").unwrap();
    assert!(
        text.contains("#define main main_of_the_program\n#include \"main.c\"\n#undef main"),
        "{text}"
    );
}

#[test]
fn a_name_of_python_is_free_in_another_language() {
    assert!(Lang::Python.taken("math") && !Lang::Python.taken("adder"));
    assert!([Lang::Rust, Lang::C, Lang::Go].iter().all(|l| !l.taken("math")));
    assert!(ask_in(Lang::Python, "g", None).contains("no module of Python has"));
}
