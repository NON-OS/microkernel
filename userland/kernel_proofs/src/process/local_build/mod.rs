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

//! A program this machine built is held to the local-build peer list, the
//! file service alone, on every thread and at every IPC entry point. These
//! hold the source of the kernel to that: the mark is set once and copied to a
//! thread before it is published, and each way a process names another to
//! talk to asks the mark first.

mod form_tests;
mod form_word_tests;
mod mark_tests;
mod peer_tests;
mod reach_tests;
mod refusal_tests;
mod root_tests;
mod sign_tests;
mod spawn_tests;
mod start_form_tests;
mod start_glue_call_tests;
mod start_glue_tests;
mod start_glue_tool_tests;
mod start_glue_tree_tests;
mod start_rule_tests;
mod tool_mark_tests;
mod tool_parent_tests;
mod tool_peer_tests;
mod tool_root_tests;
mod tool_tree_tests;

// The record of a start, as the kernel holds it in each process.
#[path = "../../../../../src/process/core/pcb_hold.rs"]
mod pcb_hold;
// The start a spawn carries beside its spec, as the kernel defines it.
#[path = "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs"]
mod start;

const PCB: &str = include_str!("../../../../../src/process/core/pcb.rs");
const BUILD: &str = include_str!("../../../../../src/process/core/table/build_pcb.rs");
const THREAD: &str = include_str!("../../../../../src/process/core/table/thread_spawn.rs");
const LOCAL: &str = include_str!("../../../../../src/process/core/local_build.rs");
const HOLD: &str = include_str!("../../../../../src/process/core/pcb_hold.rs");
const MARK: &str = include_str!("../../../../../src/process/core/tool_mark.rs");
const PEERS: &str = include_str!("../../../../../src/services/registry/peers.rs");
const CHECK: &str = include_str!("../../../../../src/services/registry/peers_check.rs");
const HELD: &str = include_str!("../../../../../src/services/registry/peers_local.rs");
const INBOX: &str = include_str!("../../../../../src/services/registry/peers_inbox.rs");
const LOOKUP: &str = include_str!("../../../../../src/syscall/microkernel/ipc/lookup.rs");
const REGISTER: &str = include_str!("../../../../../src/syscall/microkernel/ipc/register.rs");
const SEND: &str = include_str!("../../../../../src/syscall/microkernel/ipc/send_address.rs");
const TO_PID: &str = include_str!("../../../../../src/syscall/microkernel/ipc/send_to_pid.rs");

/// The function in `src` that starts at `head`, to its closing brace.
fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("no {head}"));
    &src[at..at + src[at..].find("\n}\n").expect("no end")]
}

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("no {what}"))
}
