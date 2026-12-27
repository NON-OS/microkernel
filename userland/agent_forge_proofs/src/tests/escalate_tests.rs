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
//! A task that repeats a failed change asks the larger coder `coder_up`
//! names from then on; without one, or before a repeat, the coder is the
//! own of the role. The larger coder sees the failure without the code that
//! failed. A coder told that its failure is the one before is stuck too, and
//! is asked of the larger coder as well.

use std::fs;

use agent_forge::forge::{RETOLD, SAME, STILL};
use agent_graph::Unit;

use crate::project::{config, run, script, BAD, GOOD};

fn coders(engine: &crate::script::Script) -> Vec<String> {
    engine.asked.iter().map(|(m, _)| m.clone()).filter(|m| m.starts_with("coder")).collect()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_repeat_escalates_to_the_larger_coder() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    // The first coder only ever writes the bad script; the larger one fixes it.
    let mut engine = script(&[BAD]).answer("coder-up", GOOD);
    let (outcome, _dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder", "coder-up"]);
    let up = engine.shown("coder-up").concat();
    assert!(up.contains("same change as an attempt that failed"), "{up}");
    assert!(!up.contains("echo $(($1 - $2))"), "the failing code is not shown: {up}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn without_coder_up_the_coder_stays() {
    let mut engine = script(&[BAD, BAD, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder", "coder"]);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_coder_told_the_same_error_again_asks_the_larger_coder() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    cfg.limit.set(Unit::Attempts, 4);
    // Two scripts, each failing with the same named error.
    let raised = "FILE: src/add.sh\n```\necho 'ValueError: no sum' >&2\n```\n";
    let again = "FILE: src/add.sh\n```\necho 'ValueError: no sum' >&2\nexit 1\n```\n";
    let mut engine = script(&[raised, again]).answer("coder-up", GOOD);
    let (outcome, _dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder", "coder-up"]);
    assert!(engine.shown("coder-up").concat().contains(SAME));
    assert!(!engine.shown("coder")[1].contains(SAME), "a first failure is no repeat");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_coder_told_a_note_again_asks_the_larger_coder() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    cfg.limit.set(Unit::Attempts, 4);
    // Two scripts that fail in two ways, each with the bash `echo -e`.
    let minus = "FILE: src/add.sh\n```\necho -e $(($1 - $2))\n```\n";
    let times = "FILE: src/add.sh\n```\necho -e $(($1 * $2))\n```\n";
    let mut engine = script(&[minus, times]).answer("coder-up", GOOD);
    let (outcome, _dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder", "coder-up"]);
    let up = engine.shown("coder-up").concat();
    let want = format!("{RETOLD} `src/add.sh is run by a strict POSIX sh, which does not take all of it` as well, and its change did not act on it.");
    assert!(up.contains(&want) && !up.contains(SAME), "{up}");
    assert!(!engine.shown("coder")[1].contains(RETOLD), "a first note is no repeat");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_task_once_stuck_stays_with_the_larger_coder() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    cfg.limit.set(Unit::Attempts, 5);
    let minus = "FILE: src/add.sh\n```\necho -e $(($1 - $2))\n```\n";
    let times = "FILE: src/add.sh\n```\necho -e $(($1 * $2))\n```\n";
    let less = "FILE: src/add.sh\n```\necho $(($1 + $2 - 1))\n```\n";
    let mut engine = script(&[minus, times])
        .answer("coder-up", BAD)
        .answer("coder-up", less)
        .answer("coder-up", GOOD);
    let (outcome, dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder", "coder-up", "coder-up", "coder-up"]);
    let up = engine.shown("coder-up");
    assert!(up[1].contains(STILL) && up[2].contains(STILL), "{}", up[1]);
    assert!(!up[0].contains(STILL), "told it was stuck itself: {}", up[0]);
    let talk = fs::read_dir(dir.path().join("run/talk")).unwrap_or_else(|e| panic!("{e}"));
    let mut said: Vec<(String, String)> = (talk.flatten())
        .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
        .map(|(name, p)| (name, fs::read_to_string(p).unwrap_or_default()))
        .map(|(name, text)| (name, text.rsplit("=== model\n").next().unwrap_or("").into()))
        .collect();
    said.sort();
    let models: Vec<&str> = said.iter().map(|(_, m)| m.as_str()).collect();
    let want = ["planner\n", "coder\n", "coder\n", "coder-up\n", "coder-up\n", "coder-up\n"];
    assert_eq!(models[..6], want, "{said:?}");
}
