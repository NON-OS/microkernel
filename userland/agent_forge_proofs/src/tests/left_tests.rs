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

//! A build of a folder that the machine going down stopped is taken up by
//! the next build of the folder, in the same run: the plan is not asked
//! again and the coder is told why its last attempt failed. A run that
//! came to its end, code its user changed since, other model files, or a
//! log that does not replay each start a new run.

use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use agent_forge::forge::{build_folder, new_project, Built, Config};
use agent_forge::purse::HostKeyring;

use super::new_tests::{CODE, PLAN, SPEC};
use super::resume_tests::Crash;
use crate::project::{config, APPROVE, KEY};
use crate::scratch::Scratch;
use crate::script::Script;

const WRONG: &str = "FILE: src/double.py\n```\ndef double(n):\n    return 3 * n\n```\n";

/// `forge new` that goes down at the second question to the coder.
fn stopped(folder: &Path, cfg: &Config) {
    let mut first = Script::default().answer("planner", SPEC).answer("planner", PLAN);
    first = first.answer("coder", WRONG);
    let down = catch_unwind(AssertUnwindSafe(|| {
        let mut engine = Crash { inner: &mut first, left: 4 };
        let keyring = &mut HostKeyring::default();
        new_project(&mut engine, keyring, cfg, ("double a number", folder), KEY, &mut |_| true)
    }));
    assert!(down.is_err() && !folder.join(".forge/run-1/ended").exists());
}

fn again(engine: &mut Script, folder: &Path, cfg: &Config) -> (std::path::PathBuf, bool) {
    match build_folder(engine, &mut HostKeyring::default(), cfg, folder, KEY) {
        Ok(Built::Ran { outcome, run, .. }) => (run, outcome.shipped),
        other => panic!("{other:?}"),
    }
}

fn fixer() -> Script {
    Script::default().answer("coder", CODE).answer("reviewer", APPROVE)
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_build_the_machine_stopped_goes_on_in_the_same_run() {
    let s = Scratch::new("left");
    let (folder, cfg) = (s.path().join("double"), config(false));
    stopped(&folder, &cfg);
    let mut second = fixer();
    assert_eq!(again(&mut second, &folder, &cfg), (folder.join(".forge/run-1"), true));
    assert!(second.shown("planner").is_empty(), "the plan is not asked again");
    let told = second.shown("coder").first().cloned().unwrap_or_default();
    assert!(told.contains("The tests failed"), "the failure before the stop is told: {told}");
    let code = fs::read_to_string(folder.join("src/double.py")).unwrap_or_default();
    assert_eq!(code, "def double(n):\n    return 2 * n\n");
    assert!(folder.join(".forge/run-1/ended").exists() && !folder.join(".forge/run-2").exists());
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_run_that_ended_is_not_taken_up() {
    let s = Scratch::new("left-ended");
    let (folder, cfg) = (s.path().join("double"), config(false));
    let mut first =
        Script::default().answer("planner", SPEC).answer("planner", PLAN).answer("coder", WRONG);
    let order = ("double a number", folder.as_path());
    let built =
        new_project(&mut first, &mut HostKeyring::default(), &cfg, order, KEY, &mut |_| true);
    assert!(matches!(built, Ok(Some(Built::Ran { ref outcome, .. })) if !outcome.shipped));
    assert_eq!(again(&mut fixer(), &folder, &cfg), (folder.join(".forge/run-2"), true));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn code_changed_since_the_stop_starts_a_new_run() {
    let s = Scratch::new("left-code");
    let (folder, cfg) = (s.path().join("double"), config(false));
    stopped(&folder, &cfg);
    fs::write(folder.join("notes.py"), "# mine\n").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again(&mut fixer(), &folder, &cfg), (folder.join(".forge/run-2"), true));
    assert!(!folder.join(".forge/run-1/ended").exists(), "the old run is not tried at all");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_run_goes_on_only_with_the_model_files_it_was_made_with() {
    let s = Scratch::new("left-models");
    let (folder, mut cfg) = (s.path().join("double"), config(false));
    let lock = |sha: &str| Some(format!("r m tide {} -\n", sha.repeat(64)).repeat(4));
    cfg.pins = lock("1");
    stopped(&folder, &cfg);
    let kept = fs::read_to_string(folder.join(".forge/run-1/models.lock")).unwrap_or_default();
    assert_eq!(Some(kept), cfg.pins, "the run keeps its model files from its start");
    cfg.pins = lock("2");
    assert_eq!(again(&mut fixer(), &folder, &cfg), (folder.join(".forge/run-2"), true));
    let (other, _) = (s.path().join("same"), stopped(&s.path().join("same"), &cfg));
    assert_eq!(again(&mut fixer(), &other, &cfg), (other.join(".forge/run-1"), true));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_log_that_does_not_replay_is_closed_and_the_build_starts_afresh() {
    let s = Scratch::new("left-log");
    let (folder, cfg) = (s.path().join("double"), config(false));
    stopped(&folder, &cfg);
    let log = folder.join(".forge/run-1/log.ntge");
    let mut bytes = fs::read(&log).unwrap_or_default();
    bytes[40] ^= 0xff;
    fs::write(&log, bytes).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again(&mut fixer(), &folder, &cfg), (folder.join(".forge/run-2"), true));
    assert!(folder.join(".forge/run-1/ended").exists(), "the broken run is closed");
}
