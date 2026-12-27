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

//! A test file in C, Rust or Python is built in the box before it runs, and
//! the build is reported on its own: whether it built, how long it took and
//! the SHA-256 of the source and of what it made, even when the test prints
//! more than the forge keeps.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use agent_forge::check::{run_tests, Outcome};
use agent_forge::jail::Boxed;

use crate::scratch::Scratch;
use crate::sha256::sha256;

/// The Rust toolchain of the host, which the box binds at its own path.
fn sysroot() -> PathBuf {
    let out = Command::new("rustc").args(["--print", "sysroot"]).output();
    let out = out.unwrap_or_else(|e| panic!("rustc: {e}"));
    PathBuf::from(String::from_utf8_lossy(&out.stdout).trim())
}

/// Runs the one test file `name` holding `text` in a fresh box.
pub(super) fn tested(name: &str, text: &str) -> (Outcome, [u8; 32]) {
    let s = Scratch::new("build");
    let (wt, stage) = (s.path().join("wt"), s.path().join("stage"));
    let path = format!("tests/sealed/{name}");
    for d in [wt.join("tests/sealed"), stage.clone()] {
        fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
    }
    fs::write(wt.join(&path), text).unwrap_or_else(|e| panic!("{e}"));
    let tools = [sysroot()];
    let b = Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools: &tools };
    let mut outs = run_tests(&b, &[path]);
    (outs.remove(0), sha256(text.as_bytes()))
}

const C_PASS: &str = "#include <math.h>\nint main(void) { return sqrt(16.0) == 4.0 ? 0 : 1; }\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_c_test_is_built_then_run() {
    let (o, source) = tested("test_sqrt.c", C_PASS);
    assert!(o.passed, "{}", o.output);
    let b = o.build.unwrap_or_else(|| panic!("no build: {}", o.output));
    assert!(b.ok && b.target == "c");
    assert_eq!(b.source, source, "the receipt is the source's SHA-256");
    assert_ne!(b.artifact, [0; 32], "the artifact is the program's SHA-256");
    assert!(!o.output.contains("build-"), "the build's line is not the test's: {}", o.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_c_test_that_fails_fails() {
    let (o, _) = tested("test_bad.c", "int main(void) { return 3; }\n");
    assert!(!o.passed && o.ran);
    assert!(o.build.is_some_and(|b| b.ok), "it built, then failed");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_test_that_does_not_build_fails_and_says_why() {
    let (o, source) = tested("test_broken.c", "int main(void) { return missing(); }\n");
    assert!(!o.passed, "{}", o.output);
    let b = o.build.unwrap_or_else(|| panic!("no build: {}", o.output));
    assert!(!b.ok && b.target == "c");
    assert_eq!((b.artifact, b.source), ([0; 32], source));
    assert!(o.output.contains("missing") && o.output.contains("did not build"), "{}", o.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_rust_test_is_built_with_the_named_toolchain() {
    let text = "#[test]\nfn adds() { assert_eq!(2 + 2, 4); }\n";
    let (o, _) = tested("test_add.rs", text);
    assert!(o.passed, "{}", o.output);
    assert!(o.build.is_some_and(|b| b.ok && b.target == "rust" && b.artifact != [0; 32]));
    let (o, _) = tested("test_add.rs", "#[test]\nfn adds() { assert_eq!(2 + 2, 5); }\n");
    assert!(!o.passed && o.output.contains("panicked at"), "{}", o.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_rust_file_with_no_test_in_it_never_passes() {
    let (o, _) = tested("test_none.rs", "fn main() {}\n");
    assert!(!o.passed, "{}", o.output);
    assert!(o.build.is_some_and(|b| b.ok), "it built, and tested nothing");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_python_test_is_compiled_before_pytest_runs_it() {
    let (o, source) = tested("test_two.py", "def test_two():\n    assert 1 + 1 == 2\n");
    assert!(o.passed, "{}", o.output);
    let b = o.build.unwrap_or_else(|| panic!("no build: {}", o.output));
    assert!(b.ok && b.target == "python" && b.artifact != [0; 32] && b.source == source);
    let (o, _) = tested("test_bad.py", "def test_two(:\n    pass\n");
    assert!(!o.passed && o.build.is_some_and(|b| !b.ok), "{}", o.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_test_that_prints_past_what_is_kept_still_reports_its_build() {
    let text = "#include <stdio.h>\nint main(void) {\n  for (int i = 0; i < 4000; i++) \
                puts(\"line of test output\");\n  return 0;\n}\n";
    let (o, _) = tested("test_loud.c", text);
    assert!(o.passed, "{}", &o.output[o.output.len().saturating_sub(400)..]);
    assert!(o.build.is_some_and(|b| b.ok), "the build's line is kept at the end");
}
