// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The live runs of embedded tools, kept to the rule in runs_rule.rs
//! (NKA-2026-139): a run ends with its parent, an unfed stdin ends after a
//! bound, and a refused run names its holder.

use alloc::vec::Vec;
use spin::Mutex;

use super::runs_rule::{self, Run};
use crate::process::signal::SIGKILL;
use crate::security::local_build::holder_kind::types_for_person;

static RUNS: Mutex<Vec<Run>> = Mutex::new(Vec::new());

/// `pid` is a run of tool `name` that `parent` started just now. The Terminal
/// is known by the site that spawned it, never by a name.
pub(super) fn record(name: &'static str, pid: u32, parent: u32) {
    let started_ms = crate::time::timestamp_millis();
    let by_person = types_for_person(crate::process::sign_holder(parent));
    RUNS.lock().push(Run { name, pid, parent, started_ms, by_person, fed: false });
}

/// A run of `name` was refused as already running: say who holds it, so the
/// person can find it with `ps` and end it.
pub(super) fn note_busy(name: &[u8]) {
    let held = runs_rule::holder(&RUNS.lock(), name).copied();
    if let Some(r) = held {
        crate::log_warn!(
            "[TOOL-BUSY] {} is held by pid {}, run by pid {}; it ends when pid {} ends",
            r.name,
            r.pid,
            r.parent,
            r.parent
        );
    }
}

/// The parent of `pid` wrote to its stdin, a close included.
pub fn stdin_fed(pid: u32) {
    if let Some(r) = RUNS.lock().iter_mut().find(|r| r.pid == pid) {
        r.fed = true;
    }
}

/// Whether `pid`, a tool run whose stdin holds nothing, reads end of input.
pub fn stdin_ended(pid: u32) -> bool {
    let now = crate::time::timestamp_millis();
    RUNS.lock().iter().find(|r| r.pid == pid).is_some_and(|r| runs_rule::stdin_ended(r, now))
}

/// `parent` is exiting: every tool run it started ends with it. Collected
/// first, so the teardown of no run is entered with the table locked.
pub fn end_tool_runs_of(parent: u32) {
    let ending = runs_rule::ended_with(&RUNS.lock(), parent);
    for pid in ending {
        crate::process::exit::teardown(pid, 128 + SIGKILL as i32, true);
    }
}

/// `pid` is gone and its endpoints are unregistered: its slot is free.
pub fn tool_run_gone(pid: u32) {
    RUNS.lock().retain(|r| r.pid != pid);
}
