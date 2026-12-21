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
//! The parent that may start a tool (adr/0006-clang-lld-image-bound-plan-run.md):
//! `tool_parent::holds` asks the process of the caller, never its thread,
//! whether it holds LocalSign and ProcessSpawn itself, each by its bit, with
//! no SpawnWindow waiver, before `run_named` looks up the entry, so a parent
//! refused gets EPERM and no tool is started or marked; and whether it was
//! installed with the Terminal holder (unit 4a), so spawn_proof, the install
//! role and a copy, each holding both bits, start no tool.

use super::{at, body};
use crate::security::local_build::holder_kind::{starts_tools, HolderKind};
use crate::security::local_build::start_rule::{holds_both, LOCAL_SIGN, PROCESS_SPAWN};

const PARENT: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_parent.rs"
);
const RUN: &str = include_str!("../../../../../src/userspace/tool_capsules/run.rs");
const DEFS: &str = include_str!("../../../../../src/capabilities/types/defs.rs");
const SPAWN_WINDOW: u64 = 1 << 24;

#[test]
fn a_launcher_with_neither_bit_or_one_bit_is_refused() {
    assert!(DEFS.contains("SpawnWindow = 1 << 24,"));
    assert!(!holds_both(SPAWN_WINDOW), "SpawnWindow lends neither bit");
    assert!(!holds_both(SPAWN_WINDOW | LOCAL_SIGN));
    assert!(!holds_both(SPAWN_WINDOW | PROCESS_SPAWN));
    assert!(holds_both(SPAWN_WINDOW | LOCAL_SIGN | PROCESS_SPAWN));
}

#[test]
fn holds_tests_the_bits_of_the_parent_itself_with_no_waiver() {
    let holds = body(PARENT, "pub(crate) fn holds(");
    assert!(holds.contains("let held = parent.and_then(crate::process::caps::bits).unwrap_or(0);"));
    let tested = at(holds, "if holds_both(held) && starts_tools(kind) {\n        return true;");
    assert!(tested < at(holds, "[CAP-DENY] tool start"));
    assert!(holds.trim_end().ends_with("false"), "a parent not holding both is refused");
    for waiver in ["missing(", "beyond", "SpawnWindow", "strict_missing"] {
        assert!(!holds.contains(waiver), "holds leans on {waiver}");
    }
}

#[test]
fn run_named_asks_holds_of_the_process_before_the_entry_and_the_spawn() {
    let named = body(RUN, "pub fn run_named(");
    let tree = at(named, "let tree = core::str::from_utf8(name).ok().and_then(tree_of_name);");
    let asked = at(
        named,
        "if tree.is_some() && !tool_parent::holds(crate::process::current_process_id()) {\n        \
         return Err(ERRNO_PERM);",
    );
    assert!(tree < asked && asked < at(named, "let tool = embedded(name)?;"));
    assert!(asked < at(named, "spawn(&tool, argv, env, StartedBy::Caller)"));
    assert!(!named.contains("current_pid()"), "the thread is asked, not the process");
    assert_eq!(RUN.matches("tool_parent::holds(").count(), 1);
}

/// The clause `holds` asks, by the kind read off the record of the parent.
fn admitted(held: u64, kind: Option<HolderKind>) -> bool {
    holds_both(held) && starts_tools(kind)
}

#[test]
fn both_bits_start_a_tool_only_with_the_terminal_holder() {
    let both = LOCAL_SIGN | PROCESS_SPAWN;
    for kind in [None, Some(HolderKind::LinuxInstall), Some(HolderKind::SpawnProof)] {
        assert!(!admitted(both, kind), "{kind:?} with both bits starts a tool");
    }
    assert!(admitted(both, Some(HolderKind::Terminal)));
    assert!(!admitted(LOCAL_SIGN, Some(HolderKind::Terminal)), "the bits still count");
    assert!(!admitted(PROCESS_SPAWN | SPAWN_WINDOW, Some(HolderKind::Terminal)));
}
