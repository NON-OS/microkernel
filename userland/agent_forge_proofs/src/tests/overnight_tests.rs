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

//! The overnight report says nothing it cannot point to: every claim line
//! names a record that is in the log with that link hash, a run counts as
//! shipped only when its package verifies, and a log that does not read
//! back is refused whole.

use std::fs;

use agent_forge::cli::report;
use agent_graph::hash::hex;

use crate::project::{config, log, run, script, BAD, GOOD};
use crate::scratch::Scratch;

fn built(coder: &[&str], shipped: bool) -> Scratch {
    let (outcome, s) = run(&mut script(coder), &config(false));
    assert_eq!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, shipped);
    s
}

fn told(s: &Scratch) -> String {
    report(s.path()).unwrap_or_else(|e| panic!("{e}"))
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn every_claim_names_a_record_that_is_in_the_log() {
    let s = built(&[BAD, GOOD], true);
    let (out, records) = (told(&s), log(s.path()));
    assert!(out.starts_with("run: shipped and verified\n"), "{out}");
    let cited: Vec<&str> =
        out.lines().filter_map(|l| l.split_once("[record ")?.1.strip_suffix(']')).collect();
    assert_eq!(cited.len(), 4, "approved, the task, used and shipped: {out}");
    for c in cited {
        let (seq, link) = c.split_once(' ').unwrap_or_else(|| panic!("{c}"));
        let r = &records[seq.parse::<usize>().unwrap_or_else(|e| panic!("{c}: {e}"))];
        assert_eq!(link.as_bytes(), &hex(&r.link())[..16], "{out}");
    }
    assert!(out.contains("  task      add merged on attempt 2 [record "), "{out}");
    assert!(out.contains("  receipt  none\n"), "{out}");
    assert!(out.contains("\nruns 1: shipped and verified 1, not shipped 0, refused 0; "), "{out}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_run_that_did_not_ship_is_told_as_it_ended() {
    let (s, stuck) = (built(&[GOOD], true), built(&[BAD, BAD, BAD], false));
    fs::rename(stuck.path().join("run"), s.path().join("stuck")).unwrap_or_else(|e| panic!("{e}"));
    let out = told(&s);
    assert!(out.contains("stuck: not shipped\n"), "{out}");
    assert!(out.contains("  task      add exhausted at attempt "), "{out}");
    assert!(out.contains("runs 2: shipped and verified 1, not shipped 1, refused 0;"), "{out}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_package_changed_after_the_ship_is_not_counted_shipped() {
    let s = built(&[GOOD], true);
    fs::write(s.path().join("run/package/tree/src/add.sh"), "echo 5\n")
        .unwrap_or_else(|e| panic!("{e}"));
    let out = told(&s);
    assert!(out.starts_with("run: not shipped\n"), "{out}");
    assert!(out.contains("  unproved  package ") && out.contains("the tree on disk"), "{out}");
    assert!(out.contains("shipped and verified 0, not shipped 1"), "{out}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_log_that_does_not_read_back_is_refused_whole() {
    let s = built(&[GOOD], true);
    let at = s.path().join("run/log.ntge");
    let mut bytes = fs::read(&at).unwrap_or_else(|e| panic!("{e}"));
    let mid = bytes.len() / 2;
    bytes[mid] ^= 1;
    fs::write(&at, bytes).unwrap_or_else(|e| panic!("{e}"));
    let out = told(&s);
    assert!(out.starts_with("run: refused, record "), "{out}");
    assert!(!out.contains("[record ") && out.contains("refused 1;"), "{out}");
}

#[test]
fn a_folder_with_no_run_is_an_error() {
    let s = Scratch::new("none");
    assert!(report(s.path()).is_err());
}
