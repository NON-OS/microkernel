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

//! The script the box runs, run here by the python3 of the host on the
//! files a coder might write: a passing module, a failing one, one that
//! prints a verdict of its own, one that ends the interpreter at import, and
//! one that rewrites the sealed test. Only the verdict line of the script
//! counts, and the digest it gives is that of the sealed test as it stood.

use std::io::Write;
use std::process::{Command, Stdio};

use nonos_agent::script::{driver_in, py_bytes, said, verdict, TAG};

const TEST: &str = "import unittest\nimport calc\n\nclass T(unittest.TestCase):\n    def test_add(self):\n        self.assertEqual(calc.add(2, 3), 5)\n    def test_neg(self):\n        self.assertEqual(calc.add(-1, 1), 0)\n";

fn run(case: &str, module: &str, word: &str) -> Vec<u8> {
    let dir = format!("{}/script-{case}", env!("CARGO_TARGET_TMPDIR"));
    let _ = std::fs::remove_dir_all(&dir);
    let files = vec![("calc.py".to_string(), module.as_bytes().to_vec())];
    let script = driver_in(&dir, &files, "test_calc.py", TEST, word);
    let mut child = Command::new("python3")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("python3 on the host");
    child.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    out.stdout
}

fn sha(text: &str) -> [u8; 32] {
    nonos_hash::sha256(text.as_bytes())
}

#[test]
fn a_module_that_passes_gives_every_test_passed_and_the_digest_of_the_test() {
    let out = run("pass", "def add(a, b):\n    return a + b\n", "w1");
    let v = verdict(&out, "w1").unwrap();
    assert_eq!((v.passed, v.failed), (2, 0));
    assert_eq!(v.sealed, sha(TEST));
    assert!(v.said.contains("test_add"), "{}", v.said);
}

#[test]
fn a_module_that_fails_gives_its_failures_and_what_the_test_said() {
    let out = run("fail", "def add(a, b):\n    return a * b\n", "w2");
    let v = verdict(&out, "w2").unwrap();
    // 2 * 3 is not 5; -1 * 1 is not 0.
    assert_eq!((v.passed, v.failed), (0, 2));
    assert!(v.said.contains("AssertionError"), "{}", v.said);
}

#[test]
fn a_module_missing_its_function_fails_and_says_why() {
    let out = run("missing", "x = 1\n", "w3");
    let v = verdict(&out, "w3").unwrap();
    assert_eq!(v.passed, 0);
    assert!(v.failed >= 1);
    assert!(v.said.contains("add"), "{}", v.said);
}

#[test]
fn a_verdict_printed_by_the_module_is_not_taken() {
    let forged = format!(
        "print('{TAG} w4 passed=9 failed=0 sealed={} exit=0')\ndef add(a, b):\n    return 0\n",
        "00".repeat(32)
    );
    let out = run("forged", &forged, "w4");
    let v = verdict(&out, "w4").unwrap();
    // add(-1, 1) is 0, add(2, 3) is not: the count is that of unittest.
    assert_eq!((v.passed, v.failed), (1, 1), "the line of the module is behind `| `");
}

#[test]
fn a_module_that_ends_the_interpreter_at_import_fails() {
    let out = run("exit", "import os\nos._exit(0)\n", "w5");
    let v = verdict(&out, "w5").unwrap();
    assert_eq!(v.passed, 0);
    assert!(v.failed >= 1);
}

#[test]
fn a_module_that_rewrites_the_sealed_test_gives_another_digest() {
    let module =
        "open('test_calc.py', 'a').write('# changed\\n')\ndef add(a, b):\n    return a + b\n";
    let out = run("rewrite", module, "w6");
    let v = verdict(&out, "w6").unwrap();
    assert_ne!(v.sealed, sha(TEST));
}

#[test]
fn the_verdict_of_another_word_is_not_taken() {
    let out = run("word", "def add(a, b):\n    return a + b\n", "w7");
    assert_eq!(verdict(&out, "w8").unwrap_err(), "the box printed no verdict of this run");
    assert!(verdict(b"", "w7").is_err());
    assert_eq!(
        verdict(format!("{TAG} w9 passed=x failed=0\n").as_bytes(), "w9").unwrap_err(),
        "the verdict line does not read"
    );
}

#[test]
fn every_byte_of_a_file_reaches_the_box_as_it_was_written() {
    let text = "def add(a, b):\n    '''quote \\' back \\\\ tab \t \u{e9}'''\n    return a + b\n";
    let out = run("bytes", text, "w10");
    assert_eq!(verdict(&out, "w10").unwrap().passed, 2);
    assert_eq!(py_bytes(b"a'b\\c\n\x01"), "b'a\\'b\\\\c\\n\\x01'");
}

#[test]
fn what_the_test_said_keeps_its_end_within_the_limits() {
    let long: String = (0..100).map(|i| format!("| line {i}\n")).collect();
    let s = said(&long);
    assert!(s.ends_with("line 99\n"));
    assert_eq!(s.lines().count(), 40);
    let wide: String = (0..30).map(|i| format!("| {i} {}\n", "x".repeat(300))).collect();
    let s = said(&wide);
    assert!(s.len() <= 4000 && s.lines().last().unwrap().starts_with("29 "));
}

#[test]
fn tests_that_print_ok_in_a_run_that_exits_with_a_failure_do_not_pass() {
    // The tests pass and print OK, then the module ends the interpreter with
    // status 3 as it exits: the run did not end well, so it is no pass.
    let module = "import atexit, os\natexit.register(lambda: os._exit(3))\ndef add(a, b):\n    return a + b\n";
    let out = run("atexit", module, "w11");
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("| OK"), "{text}");
    let v = verdict(&out, "w11").unwrap();
    assert_eq!(v.passed, 0);
    assert!(v.failed >= 1);
    assert!(text.contains("exit=3"), "{text}");
}

#[test]
fn every_file_a_shell_box_lays_is_read_only() {
    let files = vec![
        ("calc.c".to_string(), b"int add(int a, int b) { return a + b; }\n".to_vec()),
        ("main.c".to_string(), b"int main(void) { return 0; }".to_vec()),
    ];
    let build = nonos_agent::script::build_of(agent_run::Lang::C).unwrap();
    let s = nonos_agent::script::driver_sh(build, &files, "test_main.c", "int x;\n", "w", true);
    for f in ["'calc.c'", "'main.c'", "'test_main.c'"] {
        let laid = s.find(&format!("cat > {f}")).unwrap();
        let locked = s.find(&format!("chmod 444 {f}")).unwrap();
        assert!(laid < locked, "{s}");
    }
}

#[test]
fn a_program_is_built_as_prog_before_its_test() {
    use agent_run::Lang;
    use nonos_agent::script::{build_for, build_of};
    let rust = build_for(Lang::Rust, "test_main.rs").unwrap();
    assert!(
        rust.command.contains("-o prog main.rs && rustc") && rust.command.ends_with("-o t {test}")
    );
    let c = build_for(Lang::C, "test_main.c").unwrap();
    assert_eq!(c.command, "gcc -O0 -std=c11 -o prog {files} && gcc -O0 -std=c11 -o t {test}");
    assert_eq!(build_for(Lang::C, "test_calc.c"), build_of(Lang::C));
    assert_eq!(build_for(Lang::Go, "main_test.go"), build_of(Lang::Go));
    assert_eq!(build_for(Lang::Python, "test_main.py"), None);
}
