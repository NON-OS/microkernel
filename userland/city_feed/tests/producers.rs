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
//! The producers against a repository made here: two commits by two
//! authors become two tasks with their edits and blob sizes; the tree
//! becomes one task per folder dealt to the agents; libtest result lines
//! sum into one run.

use std::process::Command;

use city_feed::{git, libtest, tree};
use nonos_eventlog::LogReader;

fn repo(name: &str) -> String {
    let dir = format!("{}/city_feed_{name}_{}", std::env::temp_dir().display(), std::process::id());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(format!("{dir}/src/net")).unwrap();
    let sh = |args: &[&str], who: &str| {
        let ok = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args([
                "-c",
                &format!("user.name={who}"),
                "-c",
                "user.email=x@y",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(ok.status.success(), "{}", String::from_utf8_lossy(&ok.stderr));
    };
    sh(&["init", "-q"], "a");
    std::fs::write(format!("{dir}/src/main.rs"), "fn main() {}\n").unwrap();
    sh(&["add", "."], "a");
    sh(&["commit", "-q", "-m", "first"], "ana");
    std::fs::write(format!("{dir}/src/net/tcp.rs"), "pub fn a() {}\npub fn b() {}\n").unwrap();
    std::fs::write(format!("{dir}/src/main.rs"), "mod net;\nfn main() {}\n").unwrap();
    sh(&["add", "."], "a");
    sh(&["commit", "-q", "-m", "second"], "bo");
    dir
}

fn events(log: &str) -> Vec<String> {
    let bytes = std::fs::read(log).unwrap();
    let reader = LogReader::new(&bytes).unwrap();
    reader.map(|r| format!("{:?}", r.unwrap().event().unwrap())).collect()
}

#[test]
fn commits_become_tasks_with_their_edits() {
    let dir = repo("git");
    let log = format!("{dir}.nevl");
    let _ = std::fs::remove_file(&log);
    git::run(&dir, &log).unwrap();
    let got = events(&log);
    let edits: Vec<&String> = got.iter().filter(|e| e.starts_with("Edit")).collect();
    assert_eq!(edits.len(), 3, "{got:#?}");
    assert!(edits[1].contains("agent: 1") && edits[1].contains("path: \"src/main.rs\""));
    assert!(edits[1].contains("added: 1, removed: 0, size: 22"), "{}", edits[1]);
    assert!(edits[2].contains("size: 28") && edits[2].contains("src/net/tcp.rs"));
    assert!(got.last().unwrap().starts_with("Seal"));
}

#[test]
fn the_tree_is_one_task_per_folder_dealt_in_turn() {
    let dir = repo("tree");
    let log = format!("{dir}.nevl");
    let _ = std::fs::remove_file(&log);
    tree::run(&dir, &log, 4).unwrap();
    let got = events(&log);
    let opens: Vec<&String> = got.iter().filter(|e| e.starts_with("TaskOpen")).collect();
    assert_eq!(opens.len(), 2);
    assert!(opens[1].contains("agent: 1") && opens[1].contains("title: \"src/net\""));
    assert!(!got.iter().any(|e| e.starts_with("TaskClose")), "fewer folders than agents: all open");
}

#[test]
fn libtest_result_lines_sum_into_one_run() {
    let out = "running 3 tests\n\
        test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.97s\n\
        test result: FAILED. 5 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.05s\n";
    let t = libtest::tally(out).unwrap();
    assert_eq!((t.passed, t.failed, t.ignored, t.ms, t.binaries), (8, 2, 1, 13_020, 2));
    assert_eq!(libtest::tally("no tests here").unwrap().binaries, 0);
    let odd = "test result: ok. many passed; 0 failed; 0 ignored; finished in 1s";
    assert!(libtest::tally(odd).is_err(), "a count that does not read is named");
    let odd = "test result: ok. 1 passed; 0 failed; 0 ignored; finished in soon";
    assert!(libtest::tally(odd).is_err(), "and so is a time");
}

#[test]
fn a_question_larger_than_a_pipe_gets_its_whole_answer() {
    let dir = repo("pipe");
    let ask = "HEAD\n".repeat(200_000);
    let answer = city_feed::sh::git(&dir, &["cat-file", "--batch-check"], Some(&ask)).unwrap();
    assert_eq!(answer.lines().count(), 200_000);
}
