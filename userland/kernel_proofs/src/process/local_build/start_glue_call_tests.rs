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

//! The start rule at every call site (adr/0006-clang-lld-image-bound-plan-rule.md):
//! one call in `sys_proc_spawn`, after the form word and before both the
//! tool refusal and the hold; in `starts_children`; on the parent a load is
//! attributed to, before the hold and again, on the one passed to the spawn,
//! after the copies (condition 4); in `sys_tool_run`. Where the subject is
//! the caller, the pid asked about is its process, never its thread.

use super::{at, body};

const SPAWN: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/call.rs");
const LOAD: &str = include_str!("../../../../../src/syscall/microkernel/capsule_load/handle.rs");
const PARENT: &str = include_str!("../../../../../src/syscall/microkernel/capsule_load/parent.rs");
const RUN: &str = include_str!("../../../../../src/syscall/microkernel/tool_run.rs");
const CHECK: &str = include_str!("../../../../../src/security/local_build/start_check.rs");

const CALLER: &str = "crate::process::current_process_id()";

#[test]
fn proc_spawn_asks_once_after_the_form_word_and_before_the_hold() {
    let run = body(SPAWN, "fn run(");
    assert_eq!(run.matches("check(").count(), 1, "one call of the rule");
    let einval = at(run, "let Some(tool) = tool else { return Err(ERRNO_INVAL) };");
    let form = at(run, "let form = start_form(tool, release, cert, manifest, trailer);");
    let asked = at(run, &format!("check(form, {CALLER}).map_err(|_| ERRNO_PERM)?;"));
    let tool = at(run, "if tool {\n        return tool::start(&req, stdio);");
    assert!(einval < form && form < asked && asked < tool, "the rule is out of order");
    for later in ["let _held = hold(&[", "read_blob(", "copy(&req", "local(&req", "spawn_child("] {
        assert!(tool < at(run, later), "{later} comes before the rule");
    }
}

#[test]
fn a_load_asks_of_its_caller() {
    let starts = body(LOAD, "fn starts_children(");
    let asked = at(starts, &format!("return check(Form::Load, {CALLER}).map_err(|_| ERRNO_PERM);"));
    assert!(at(starts, "held & may != 0") < asked);
    assert!(at(body(LOAD, "fn run("), "starts_children()?;") < at(LOAD, "let _held = hold(&["));
}

#[test]
fn a_load_asks_of_its_parent_before_the_hold_and_after_the_copies() {
    let run = body(LOAD, "fn run(");
    let before = at(run, "let attested = parent::before_copies(req.on_behalf_of)?;");
    assert!(
        at(run, "read_user_value(req_ptr)") < before && before < at(run, "let _held = hold(&[")
    );
    let after = at(run, "let on_behalf_of = parent::after_copies(req.on_behalf_of, attested)?;");
    let last_copy = run.rfind("read_blob(").expect("a copy");
    let spawn =
        at(run, "load_capsule_from_vfs(artifacts, req.requested_caps, &args, on_behalf_of)");
    assert!(last_copy < after && after < spawn, "the parent passed is not the one asked about");
    assert!(!LOAD.contains("AttestedParent::attest"), "a parent attested past the rule");
}

#[test]
fn the_parent_passed_to_the_spawn_is_the_pid_admitted() {
    let before = body(PARENT, "pub(super) fn before_copies(");
    let attest = at(before, "let parent = AttestedParent::attest(raw);");
    assert!(
        attest < at(before, "admit(parent)?;")
            && at(before, "admit(parent)?;") < at(before, "Ok(parent)")
    );
    let after = body(PARENT, "pub(super) fn after_copies(");
    let again = at(after, "let parent = AttestedParent::attest(raw);");
    let same = at(after, "if was != now {");
    let refused = at(after, "return Err(ERRNO_PERM);");
    let admitted = at(after, "admit(parent)?;");
    assert!(
        again < same && same < refused && refused < admitted && admitted < at(after, "Ok(parent)")
    );
    assert!(after.contains("(before.map(AttestedParent::pid), parent.map(AttestedParent::pid))"));
    let admit = body(PARENT, "fn admit(");
    assert!(admit.contains(".or_else(crate::process::current_process_id);"), "{admit}");
    assert!(admit.contains("check(Form::Load, pid).map_err(|_| ERRNO_PERM)"), "{admit}");
}

#[test]
fn tool_run_asks_beside_its_local_check() {
    let f = body(RUN, "pub fn sys_tool_run(");
    let local = at(f, "if crate::process::current_is_local_build() {");
    let asked = at(
        f,
        &format!("if check(Form::ToolRun, {CALLER}).is_err() {{\n        return ERRNO_PERM;"),
    );
    assert!(local < asked && asked < at(f, "let nlen"), "the rule comes after a read");
}

#[test]
fn the_rule_reads_the_root_of_the_pid_asked_about() {
    let check = body(CHECK, "pub fn check(");
    assert!(check.contains("let rooted = pid.map_or(true, crate::process::rooted);"));
    // The tool column is read of the same pid: no record, no tool and no bits.
    assert!(check.contains("let tool = pid.is_some_and(crate::process::tool);"));
    assert!(check.contains("let started_by = pid.and_then(crate::process::started_by);"));
    assert!(check.contains("let caps = pid.and_then(crate::process::caps::bits).unwrap_or(0);"));
    assert!(check.contains("admits(form, rooted, tool, started_by, caps)"));
    assert!(check.contains("\"[CAP-DENY] start: pid={pid} form={}\", form.name()"));
    for site in [SPAWN, LOAD, PARENT, RUN] {
        let asks = site.lines().filter(|l| l.contains("check(") || l.contains(".or_else("));
        assert!(asks.clone().all(|l| !l.contains("current_pid")), "a thread asked about");
    }
}
