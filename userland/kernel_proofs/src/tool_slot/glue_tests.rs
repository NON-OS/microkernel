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

//! The kernel source is read as text: each hook is where the rule needs it.

const RUN: &str = include_str!("../../../../src/userspace/tool_capsules/run.rs");
const RUNS: &str = include_str!("../../../../src/userspace/tool_capsules/runs.rs");
const BOX: &str = include_str!("../../../../src/userspace/tool_capsules/linux_box.rs");
const FEED: &str = include_str!("../../../../src/syscall/microkernel/proc_stdin.rs");
const READ: &str = include_str!("../../../../src/syscall/microkernel/proc_stdin/read.rs");
const TEARDOWN: &str = include_str!("../../../../src/process/exit/teardown.rs");
const FINALIZE: &str = include_str!("../../../../src/process/exit/finalize.rs");

fn at(text: &str, needle: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("missing: {needle}"))
}

#[test]
fn a_run_is_recorded_with_its_caller_and_a_refusal_names_the_holder() {
    let spawn = at(RUN, "let pid = spawn(&tool, argv, env, StartedBy::Caller)");
    assert!(at(RUN, "super::runs::note_busy(name)") > spawn);
    assert!(at(RUN, "super::runs::record(tool.name, pid,") > spawn);
    assert!(RUNS.contains("[TOOL-BUSY]"));
    assert!(RUNS.contains("let by_person = types_for_person(crate::process::sign_holder(parent));"));
}

#[test]
fn a_box_is_a_run_of_its_caller_and_a_busy_box_names_its_holder() {
    let spawn = at(BOX, "let pid = crate::userspace::capsule_linux_box::spawn_box(words)");
    let caller = at(BOX, "let caller = crate::process::current_pid()");
    let record = at(BOX, "super::runs::record(\"tool.linux.box\", pid, caller);");
    assert!(record > spawn && caller < spawn);
    assert!(at(BOX, "Ok(pid)\n}") > record);
    let busy = at(BOX, "super::runs::note_busy(TOOL);");
    assert!(busy > spawn && busy < record);
    assert!(BOX.contains("const TOOL: &[u8] = b\"tool.linux.box\";"));
}

#[test]
fn a_parent_ending_ends_its_tool_runs_and_frees_the_slot() {
    assert!(
        at(TEARDOWN, "tool_capsules::end_tool_runs_of(pid)")
            > at(TEARDOWN, "ProcessState::Zombie(exit_code)")
    );
    assert!(FINALIZE.contains("tool_capsules::tool_run_gone(pid)"));
    assert!(
        at(FINALIZE, "tool_capsules::tool_run_gone(pid)")
            > at(FINALIZE, "unregister_endpoints_for_pid(pid)")
    );
    assert!(RUNS.contains("crate::process::exit::teardown(pid, 128 + SIGKILL as i32, true)"));
}

#[test]
fn a_write_marks_the_stdin_fed_and_an_empty_read_asks_the_bound() {
    assert!(
        at(FEED, "tool_capsules::stdin_fed(target)")
            > at(FEED, "try_enqueue_strict(name.as_str(), msg)")
    );
    let empty = at(READ, "take_front(name.as_str(), buf_len) else {");
    let asks = at(READ, "tool_capsules::stdin_ended(caller)");
    assert!(asks > empty && asks < at(READ, "        return 0;\n    };"));
}

#[test]
fn a_close_from_a_null_pointer_reaches_the_child_without_a_user_copy() {
    assert!(FEED.contains("if (buf_ptr == 0 && buf_len != 0) ||"));
    let close = at(FEED, "0 => alloc::vec::Vec::new(),");
    assert!(close > at(FEED, "let mut data = match buf_len {"));
    assert!(close > at(FEED, "get_parent_pid(target) != Some(caller)"));
    assert!(close < at(FEED, "crate::usercopy::read_user_bytes(buf_ptr, buf_len)"));
    assert!(at(FEED, "try_enqueue_strict(name.as_str(), msg)") > close);
}
