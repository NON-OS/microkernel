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

//! The context a supervisor hands back for its guest, read from the source
//! of src/process/foreign as it ships. A Deliver or a Sigreturn answer is
//! built in one place only, from what `from_words` of the architecture
//! returned, which takes a context only with its pointers in the user half
//! and the state of user mode alone (x86_64/signal_regs_tests.rs,
//! aarch64_signal_regs_tests.rs). The tick stop and the trap wait enter or
//! resume what those answers carry, so neither can enter a context no
//! `from_words` took.

use std::path::{Path, PathBuf};

const DIR: &str = "../../src/process/foreign";
const VARIANTS: [&str; 2] = ["Answer::Deliver(", "Answer::Sigreturn("];

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a source dir") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The code of a file, line comments dropped.
fn code(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .map(|l| l.split_once("//").map_or(l, |(c, _)| c))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether the answer at `at` in `line` is built there, not matched: a
/// pattern is an arm (`=>` right after it), an `if let` or `while let` on
/// it, the pattern of a `matches!`, or one that binds nothing.
fn built(line: &str, at: usize, variant: &str) -> bool {
    let rest = &line[at + variant.len()..];
    let arg = &rest[..rest.find(')').unwrap_or(rest.len())];
    let after = rest[arg.len()..].trim_start_matches(')').trim_start();
    let before = line[..at].trim_end();
    let matched = arg.trim() == "_"
        || after.starts_with("=>")
        || before.ends_with("if let")
        || before.ends_with("while let")
        || before.contains("matches!(");
    !matched
}

/// Each answer built under src/process/foreign: the file and the line.
fn builds() -> Vec<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(DIR);
    let mut files = Vec::new();
    walk(&root, &mut files);
    let mut out = Vec::new();
    for f in files {
        for line in code(&f).lines() {
            for v in VARIANTS {
                for (at, _) in line.match_indices(v) {
                    if built(line, at, v) {
                        out.push((
                            f.strip_prefix(&root).expect("under").to_path_buf(),
                            line.into(),
                        ));
                    }
                }
            }
        }
    }
    out.sort();
    out
}

#[test]
fn a_deliver_or_sigreturn_is_built_in_one_place() {
    let b = builds();
    assert_eq!(b.len(), 2, "{b:?}");
    for (file, line) in &b {
        assert_eq!(file, Path::new("signal_call.rs"), "{line}");
    }
}

#[test]
fn what_it_carries_is_what_from_words_took() {
    let src = code(&Path::new(env!("CARGO_MANIFEST_DIR")).join(DIR).join("signal_call.rs"));
    let f = &src[src.find("pub fn sys_foreign_signal(").expect("the call")..];
    let f = &f[..f.find("\n}\n").expect("its end")];
    let took = f.find("let Some(ctx) = from_words(&words, fs_base) else {").expect("from_words");
    assert!(f[took..].contains("return ERRNO_INVAL;"), "a context refused is no answer");
    for v in VARIANTS {
        let at = f.find(&format!("{v}ctx)")).unwrap_or_else(|| panic!("{v}ctx)"));
        assert!(took < at, "{v} comes after the context was taken");
    }
    assert!(src.contains("use crate::arch::guest::{from_words"), "the architecture's own");
}

#[test]
fn the_tick_stop_enters_only_a_delivered_answer() {
    let tick = code(&Path::new(env!("CARGO_MANIFEST_DIR")).join(DIR).join("interrupt/tick.rs"));
    let at = tick.find("tick_enter(frame, fx, &to,").expect("the entry");
    let deliver = tick.find("if let Answer::Deliver(to) = trap_wait::wait_raw(pid) {").expect("it");
    assert!(deliver < at && tick.matches("tick_enter(").count() == 1);
}

#[test]
fn a_pattern_is_not_taken_for_a_build() {
    assert!(!built("        Answer::Deliver(ctx) => go(ctx),", 8, VARIANTS[0]));
    assert!(!built("    if let Answer::Deliver(to) = wait() {", 11, VARIANTS[0]));
    assert!(!built("    if matches!(answer, Answer::Deliver(_)) {", 24, VARIANTS[0]));
    assert!(built("        DELIVER => answer_raw(pid, Answer::Deliver(ctx)),", 35, VARIANTS[0]));
    assert!(built("    let again = Answer::Deliver(held);", 16, VARIANTS[0]));
}
