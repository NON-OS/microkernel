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

//! A tool start and the signed namespace agree, where the kernel compares
//! them (adr/0006-clang-lld-image-bound-plan-run.md): `Preflighted.tree` is
//! the tree of the verified namespace, compared after preflight and before
//! install; a pure `agrees` refuses a `ToolStart` with no tree or another
//! tree; and that refusal is EPERM to MkToolRun (condition 6).

use super::start::{agrees, ToolStart};
use super::{at, body};
use crate::security::local_build::start_rule::StartedBy;
use crate::security::local_build::tool_trees::{tree_of, tree_of_name};

const VERIFIED: &str =
    include_str!("../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs");
const IMAGE_START: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs"
);
const PREFLIGHT: &str =
    include_str!("../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs");
const RUN: &str = include_str!("../../../../../src/userspace/tool_capsules/run.rs");
const TERMINAL: &str = include_str!("../../../../../src/userspace/tool_capsules/linux_terminal.rs");
const ERRNOS: &str = include_str!("../../../../../src/syscall/microkernel/errnos.rs");

#[test]
fn the_tree_of_the_signed_namespace_is_compared_before_install() {
    let run = body(PREFLIGHT, "pub(crate) fn run(");
    assert!(run.contains("tree: crate::security::local_build::tool_trees::tree_of(namespace),"));
    let verified = body(VERIFIED, "pub(crate) fn spawn_verified_start(");
    assert!(verified.contains("super::image_start::spawn_image(launch, trust_anchor, now_ms,"));
    let start = body(IMAGE_START, "pub(super) fn spawn_image(");
    let checked = at(start, "if !agrees(start.tool.as_ref(), preflighted.tree) {");
    assert!(at(start, "preflight::run(") < checked);
    assert!(checked < at(start, "return Err(SpawnError::ToolNamespace);"));
    assert!(
        at(start, "return Err(SpawnError::ToolNamespace);")
            < at(start, "spawn_measured(image, &preflighted.proved, &params)")
    );
    let plain = body(VERIFIED, "pub(crate) fn spawn_verified_as(");
    let none = "Start { tool: None, holder: None, toolchains: None }";
    assert!(plain.contains(none), "the verified spawn carries no tool and no holder");
}

#[test]
fn a_tool_start_agrees_only_with_its_own_tree() {
    let (cc, rustc) = (tree_of_name("tool.cc-test"), tree_of_name("tool.rustc-test"));
    let cc = ToolStart { tree: cc.expect("cc-test"), started_by: StartedBy::Caller };
    assert!(agrees(None, None) && agrees(None, tree_of("systems.nonos.tool.cc-test")));
    assert!(agrees(Some(&cc), tree_of("systems.nonos.tool.cc-test")));
    assert!(!agrees(Some(&cc), None), "a tool start of a namespace with no tree");
    assert!(!agrees(Some(&cc), rustc), "a tool start of another tree");
}

#[test]
fn a_tool_start_of_another_namespace_is_eperm_to_mk_tool_run() {
    // Condition 6 of the plan conditions: mapped, not left to EACCES.
    let errno = body(TERMINAL, "pub(super) fn spawn_errno(");
    let arm = at(errno, "SpawnError::ToolNamespace => ERRNO_PERM,");
    assert!(arm < at(errno, "_ => ERRNO_ACCES,"));
    assert!(ERRNOS.contains("pub const ERRNO_PERM: i64 = -1;"));
    let spawn = body(RUN, "fn spawn(");
    assert!(
        spawn.contains("tool.spawn_with_args(env.start_words(words), by).map_err(")
            && spawn.contains("spawn_errno(&e)")
    );
}
