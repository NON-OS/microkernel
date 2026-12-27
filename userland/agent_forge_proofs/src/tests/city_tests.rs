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

//! A shipped run keeps its whole log in the city folder, named by its
//! package hash; a file already there is never overwritten, a log over the
//! city limit is refused rather than cut, and a run that did not ship keeps
//! nothing there.

use std::fs;
use std::path::Path;

use agent_forge::forge::{keep, Kept, CITY_LOG_LIMIT};

use crate::project::{config, run, script, BAD, GOOD};
use crate::scratch::Scratch;

/// The package hash `package/MANIFEST.json` of the run in `dir` names.
fn package(dir: &Path) -> String {
    let text = fs::read_to_string(dir.join("run/package/MANIFEST.json")).unwrap_or_default();
    let at = text.find("\"package\":\"").map(|at| at + 11).unwrap_or(0);
    text.get(at..at + 64).unwrap_or_default().to_string()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_shipped_run_keeps_its_whole_log_in_the_city() {
    let city = Scratch::new("city");
    let mut cfg = config(false);
    cfg.city = Some(city.path().join("home/.city"));
    let (outcome, s) = run(&mut script(&[GOOD]), &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let name = package(s.path());
    assert_eq!(name.len(), 64);
    let kept = fs::read(city.path().join(format!("home/.city/{name}.nevl")));
    let log = fs::read(s.path().join("run/log.nevl")).unwrap_or_default();
    assert!(!log.is_empty());
    assert_eq!(kept.ok(), Some(log));
}

#[test]
fn a_run_that_did_not_ship_keeps_nothing_in_the_city() {
    let city = Scratch::new("city");
    let mut cfg = config(false);
    cfg.city = Some(city.path().join(".city"));
    let (outcome, _s) = run(&mut script(&[BAD, BAD, BAD]), &cfg);
    assert!(!outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert!(!city.path().join(".city").exists());
}

#[test]
fn a_log_already_in_the_city_is_never_overwritten() {
    let s = Scratch::new("keep");
    fs::write(s.path().join("log.nevl"), b"new log").unwrap_or_default();
    let city = s.path().join("city");
    let first = keep(s.path(), &city, [0xab; 32]).ok();
    let to = city.join(format!("{}.nevl", "ab".repeat(32)));
    assert_eq!(first, Some(Kept::Written(to.clone())));
    fs::write(&to, b"old log").unwrap_or_default();
    assert_eq!(keep(s.path(), &city, [0xab; 32]).ok(), Some(Kept::Taken(to.clone())));
    assert_eq!(fs::read(&to).ok(), Some(b"old log".to_vec()));
}

#[test]
fn a_log_over_the_city_limit_is_refused_not_cut() {
    let s = Scratch::new("keep");
    let city = s.path().join("city");
    let log = s.path().join("log.nevl");
    let full = fs::File::create(&log).and_then(|f| f.set_len(CITY_LOG_LIMIT));
    assert!(full.is_ok());
    assert!(matches!(keep(s.path(), &city, [1; 32]), Ok(Kept::Written(_))));
    let over = fs::File::create(&log).and_then(|f| f.set_len(CITY_LOG_LIMIT + 5));
    assert!(over.is_ok());
    assert_eq!(keep(s.path(), &city, [2; 32]).ok(), Some(Kept::TooBig(CITY_LOG_LIMIT + 5)));
    assert!(!city.join(format!("{}.nevl", "02".repeat(32))).exists());
}
