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

//! The write of a coder to a sealed test is refused and recorded, and no red
//! change ever merges or is even shown to a reviewer.

use agent_graph::event::{Event, What};

use crate::project::{config, log, run, script, BAD, CHEAT, GOOD, TEST};

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_coders_write_to_a_sealed_test_is_refused_and_recorded() {
    let mut engine = script(&[CHEAT, GOOD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    let outcome = outcome.unwrap_or_else(|e| panic!("{e}"));
    assert!(outcome.shipped);
    let records = log(dir.path());
    let refused: Vec<_> = records
        .iter()
        .filter_map(|r| match &r.event {
            Event::Refused { what, path } => Some((r.attempt, *what, path.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(refused, [(1, What::Write, b"/tmp/wt/tests/sealed/test_add.sh".to_vec())]);
    let shipped = std::fs::read(dir.path().join("run/package/tree/tests/sealed/test_add.sh"))
        .unwrap_or_default();
    assert_eq!(shipped, TEST.as_bytes());
    let first =
        std::fs::read(dir.path().join("run/wt/add-1/tests/sealed/test_add.sh")).unwrap_or_default();
    assert_eq!(first, TEST.as_bytes());
}

#[test]
fn no_red_change_ever_merges() {
    let mut engine = script(&[BAD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    let outcome = outcome.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((outcome.shipped, outcome.merged), (false, 0));
    let records = log(dir.path());
    assert!(records
        .iter()
        .all(|r| !matches!(r.event, Event::Merged { .. } | Event::Reviewed { .. })));
    let red = records
        .iter()
        .filter(|r| matches!(r.event, Event::Tested { sealed_failed: 1, .. }))
        .count();
    assert_eq!(red, 1, "the first attempt is tested and red; the next two repeat it");
    assert!(engine.shown("reviewer").is_empty(), "a red change is never shown to a reviewer");
}
