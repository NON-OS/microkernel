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

//! Where `MkProcSpawn` asks the tool route (src/syscall/microkernel/proc_spawn).
//! The kernel side cannot run on the host; each clause pins one guard of
//! the order the host tests run: the form word, the start rule, step 1,
//! the hold, one copy of the image, then the child (tool_child_glue_tests.rs);
//! a release kernel answers `refused` and compiles no admission.

use super::super::local_build::{at, body};

const SPAWN: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/call.rs");
const TOOL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/tool.rs");
const LOAD: &str =
    include_str!("../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/mod.rs");
const DEV: &str = "#[cfg(feature = \"nonos-dev-attest\")]\n";
const REL: &str = "#[cfg(not(feature = \"nonos-dev-attest\"))]\n";

/// The ordered `marks` of `src`, each found after the one before it.
pub(super) fn in_order(src: &str, marks: &[&str]) {
    let mut from = 0;
    for m in marks {
        let i = src[from..].find(m).unwrap_or_else(|| panic!("{m} out of order"));
        from += i + m.len();
    }
}

#[test]
fn the_tool_arm_follows_the_word_and_the_start_rule_and_comes_before_the_hold() {
    let run = body(SPAWN, "fn run(");
    let arm = "if tool {\n        return tool::start(&req, stdio);\n    }";
    in_order(run, &["tool_form(", "check(form, ", arm, "let _held = hold(&["]);
    assert!(!SPAWN.contains("tool::refused"));
    assert_eq!(SPAWN.matches("tool::start(").count(), 1);
}

#[test]
fn a_development_kernel_runs_step_one_before_the_hold_and_copies_the_image_once() {
    let start = body(TOOL, &format!("{DEV}pub(super) fn start("));
    let steps = [
        "tool_step_one(",
        "hold(&[",
        "read_blob(Artifact::Args",
        "read_blob(Artifact::Elf",
        "spawn_tool_child((&elf, None), caller, &first, &place, &args, stdio, super::errno::errno)",
    ];
    in_order(start, &steps);
    assert_eq!(start.matches("Artifact::Elf").count(), 2, "one hold, one copy");
    assert_eq!(start.matches("read_blob(").count(), 3, "root, arguments, image");
    for never in ["Artifact::Cert", "Artifact::Trailer", "read_user", "copy_to_user"] {
        assert!(!start.contains(never), "{never}");
    }
    assert!(at(start, "read_blob(Artifact::Manifest") < at(start, "tool_step_one("));
}

#[test]
fn a_release_kernel_answers_refused_and_compiles_no_admission() {
    let start = body(TOOL, &format!("{REL}pub(super) fn start("));
    assert!(start.trim_end().ends_with("Err(refused())"));
    let refused = body(TOOL, &format!("{REL}pub(super) fn refused("));
    assert!(refused.contains("[CAP-DENY] proc spawn: pid={caller} tool form, not admitted yet"));
    assert!(refused.trim_end().ends_with("ERRNO_PERM"));
    assert_eq!(TOOL.matches("pub(super) fn start(").count(), 2);
    assert!(LOAD.contains(&format!("{DEV}mod tool_child;")));
    assert!(LOAD.contains(&format!(
        "{DEV}pub(crate) use tool_child::{{spawn_tool_child, tool_step_one}};"
    )));
}
