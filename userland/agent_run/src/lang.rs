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

//! The language a run writes in: how its files and sealed tests are named,
//! what a test must hold to prove its task, how the coder and the reviewer
//! are told, and the image of the toolchain its box runs in. Python runs in
//! the python3 of the strict box; Rust, C and Go in the rust, gcc and go
//! images of the same strict box, built by a shell of the box. A Go build
//! fits the box only with the standard library prebuilt in its image
//! (tool_agent `script::GO_STD`).

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The name of the file a goal builds as its program (`Lang::program`).
pub const PROGRAM: &str = "main";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Python,
    Rust,
    C,
    Go,
}

impl Lang {
    /// The language a word names: `python`, `rust`, `c` or `go`.
    pub fn parse(word: &str) -> Option<Lang> {
        match word.trim().to_ascii_lowercase().as_str() {
            "python" | "python3" | "py" => Some(Lang::Python),
            "rust" | "rs" => Some(Lang::Rust),
            "c" => Some(Lang::C),
            "go" | "golang" => Some(Lang::Go),
            _ => None,
        }
    }

    /// Its name as a person reads it.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Python => "Python",
            Lang::Rust => "Rust",
            Lang::C => "C",
            Lang::Go => "Go",
        }
    }

    /// The extension of its files, without the dot.
    pub fn ext(self) -> &'static str {
        match self {
            Lang::Python => "py",
            Lang::Rust => "rs",
            Lang::C => "c",
            Lang::Go => "go",
        }
    }

    /// The word of its fenced blocks.
    pub fn fence(self) -> &'static str {
        match self {
            Lang::Python => "python",
            Lang::Rust => "rust",
            Lang::C => "c",
            Lang::Go => "go",
        }
    }

    /// The file a task of module `stem` is written in.
    pub fn target(self, stem: &str) -> String {
        format!("{stem}.{}", self.ext())
    }

    /// The module of the task file `target`, when it is one of this language.
    pub fn stem(self, target: &str) -> Option<&str> {
        target.strip_suffix(self.ext())?.strip_suffix('.')
    }

    /// The sealed test of module `stem`.
    pub fn test(self, stem: &str) -> String {
        match self {
            Lang::Go => format!("{stem}_test.go"),
            _ => format!("test_{stem}.{}", self.ext()),
        }
    }

    /// The image of the toolchain its box runs in; None for the python3 the
    /// strict box has of its own.
    pub fn image(self) -> Option<&'static str> {
        match self {
            Lang::Python => None,
            Lang::Rust => Some("rust"),
            Lang::C => Some("gcc"),
            Lang::Go => Some("go"),
        }
    }

    /// Whether a file of the folder named `stem` would not be the one a test
    /// imports: the language has a module of that name.
    pub fn taken(self, stem: &str) -> bool {
        self == Lang::Python && crate::py_names::taken(stem)
    }

    /// Whether the file `stem` is a program in this language: a Rust or C
    /// file named main, which has its own main, is built as `./prog` with
    /// the file it uses, and is proved by a test that runs `./prog`.
    pub fn program(self, stem: &str) -> bool {
        stem == PROGRAM && matches!(self, Lang::Rust | Lang::C)
    }

    /// How a program is built and tested, for the planner; None for a
    /// language whose files are not built as programs here.
    pub fn program_harness(self) -> Option<&'static str> {
        match self {
            Lang::Rust => Some(
                "A program is the task file main.rs, with `fn main()` and `mod <module>;` for \
                 the file it uses: it is built as ./prog, and its test is test_main.rs, which \
                 runs ./prog with arguments by std::process::Command in `#[test]` functions \
                 and holds what it prints with assert_eq!.",
            ),
            Lang::C => Some(
                "A program is the task file main.c, with `int main(int argc, char **argv)` and \
                 the prototypes of the file it uses: it is built as ./prog with that file, and \
                 its test is test_main.c, whose main runs ./prog with arguments by popen, reads \
                 what it prints, and prints `ok <case>` or `not ok <case>` for each case.",
            ),
            Lang::Python | Lang::Go => None,
        }
    }

    /// How a sealed test of this language is written, for the planner.
    pub fn harness(self, stem: &str) -> String {
        match self {
            Lang::Python => {
                format!(
                    "a test with the unittest module that imports the module {stem} by name, \
                     a name no module of Python has (not math.py)"
                )
            }
            Lang::Rust => format!(
                "a Rust test file that starts with the two lines `#[path = \"{stem}.rs\"]` and \
                 `mod {stem};`, calls the functions as `{stem}::name(...)`, and holds each case \
                 in a `#[test]` function with assert_eq!; it is built with `rustc --test` and \
                 uses no crates"
            ),
            Lang::C => format!(
                "a C file with an `int main(void)` that declares the functions of {stem}.c it \
                 calls (their prototypes), prints `ok <case>` or `not ok <case>` for each case, \
                 and returns 0 only when every case is ok; it is built with `cc test_{stem}.c \
                 {stem}.c` and does not include {stem}.c"
            ),
            Lang::Go => format!(
                "a Go test file in package {stem} with `func TestX(t *testing.T)` functions"
            ),
        }
    }

    /// What the coder is told of the language.
    pub fn coder(self) -> &'static str {
        match self {
            Lang::Python => "You write Python 3 with no packages outside the standard library.",
            Lang::Rust => {
                "You write Rust with the standard library alone: no crates, no main, only the \
                 public functions the test calls."
            }
            Lang::C => {
                "You write C with the standard library alone: no main, only the functions the \
                 test calls."
            }
            Lang::Go => {
                "You write Go with the standard library alone, in the package the test names."
            }
        }
    }

    /// Whether `text`, the sealed test of module `stem`, holds the shape a
    /// run can prove its task with; why not, when it does not.
    pub fn proves(self, text: &str, stem: &str, path: &str) -> Result<(), String> {
        let lines = || text.lines().map(str::trim);
        if self.program(stem) && !text.contains("./prog") {
            return Err(format!("{path} does not run ./prog, the program it proves"));
        }
        match self {
            Lang::Python => {
                let imports = lines().any(|l| {
                    l == format!("import {stem}")
                        || l.starts_with(&format!("import {stem} "))
                        || l.starts_with(&format!("import {stem},"))
                        || l.starts_with(&format!("from {stem} import "))
                });
                if !imports {
                    return Err(format!("{path} does not import {stem}, so it cannot prove it"));
                }
                if !text.contains("unittest") || !text.contains("def test") {
                    return Err(format!("{path} has no unittest test in it"));
                }
            }
            Lang::Rust if self.program(stem) => {
                if !text.contains("#[test]") {
                    return Err(format!("{path} has no #[test] function in it"));
                }
                if text.contains("extern crate") {
                    return Err(format!("{path} uses a crate outside the standard library"));
                }
            }
            Lang::Rust => {
                let module = lines().any(|l| l == format!("mod {stem};"))
                    && lines().any(|l| l.replace(' ', "") == format!("#[path=\"{stem}.rs\"]"));
                if !module {
                    return Err(format!(
                        "{path} does not bring in {stem}.rs with #[path] and mod {stem};"
                    ));
                }
                if !text.contains("#[test]") {
                    return Err(format!("{path} has no #[test] function in it"));
                }
                if text.contains("extern crate") {
                    return Err(format!("{path} uses a crate outside the standard library"));
                }
            }
            Lang::C => {
                if !text.contains("main(") {
                    return Err(format!("{path} has no main"));
                }
                if text.contains(&format!("\"{stem}.c\"")) {
                    return Err(format!("{path} includes {stem}.c, which is built beside it"));
                }
                if !text.contains("not ok") || !text.contains("ok ") {
                    return Err(format!("{path} does not print ok and not ok for its cases"));
                }
            }
            Lang::Go => {
                if !lines().any(|l| l == format!("package {stem}")) {
                    return Err(format!("{path} is not in package {stem}"));
                }
                if !text.contains("testing.T") {
                    return Err(format!("{path} has no test function in it"));
                }
            }
        }
        Ok(())
    }

    /// What failed in `said`, what a run of a test printed, in a line a
    /// person reads: the cases that failed, by name, or the first error of a
    /// build that did not finish, or else its last line.
    pub fn failures(self, said: &str) -> String {
        let lines = || said.lines().map(str::trim).filter(|l| !l.is_empty());
        let names: Vec<String> = match self {
            Lang::Python => lines()
                .filter_map(|l| l.strip_prefix("FAIL: ").or_else(|| l.strip_prefix("ERROR: ")))
                .map(|l| l.split(' ').next().unwrap_or(l).to_string())
                .collect(),
            Lang::Rust => lines()
                .filter_map(|l| l.strip_prefix("test ")?.strip_suffix(" ... FAILED"))
                .map(|l| l.to_string())
                .collect(),
            Lang::C => {
                lines().filter_map(|l| l.strip_prefix("not ok ")).map(|l| l.to_string()).collect()
            }
            Lang::Go => lines()
                .filter_map(|l| l.strip_prefix("--- FAIL: "))
                .map(|l| l.split(' ').next().unwrap_or(l).to_string())
                .collect(),
        };
        if !names.is_empty() {
            return format!("the cases {}", names.join(", "));
        }
        match lines().find(|l| l.contains("error")) {
            Some(e) => format!("it did not build: {e}"),
            None => lines().next_back().unwrap_or("nothing was said").to_string(),
        }
    }
}
