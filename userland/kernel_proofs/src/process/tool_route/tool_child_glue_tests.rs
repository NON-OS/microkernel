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

//! Where the kernel starts the child of the tool form
//! (from_vfs/load/tool_child.rs, local_proof.rs): one measurement of the
//! one copy, the second step over the kernel reads of the caller, the line,
//! then the start; the root rule asked by the two forms alone, and the
//! build asserts of tool.rs.

use super::super::local_build::{body, lines_with};
use super::tool_grant_glue_tests::in_order;

const TOOL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/tool.rs");
const CHILD: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_child.rs"
);
const PROOF: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs"
);

#[test]
fn the_child_is_measured_once_asked_again_and_started_after_its_line() {
    let spawn = body(CHILD, "pub(crate) fn spawn_tool_child(");
    let steps = [
        "AttestedParent::own_process()",
        "MeasuredImage::of(elf)",
        "dev_grants::granted(&measured)",
        "step_two_why(&live, first, grants)",
        "tool_refused(why, caller, first.caps | grants)",
        "tool_line(tree, caller, &short(measured.digest()), caps, image, root)",
        "println(",
        "start_at(parent, admitted, second.root, args, stdio)",
    ];
    in_order(spawn, &steps);
    assert_eq!(spawn.matches("MeasuredImage::of(").count(), 1);
    assert!(
        CHILD.contains("    (elf, image, no_grant): (&[u8], Option<&str>, bool),"),
        "the name beside the bytes"
    );
    for never in ["sign(", "verify(", "copy_to_user", "read_blob", "local_admit("] {
        assert!(!CHILD.contains(never), "{never}");
    }
}

#[test]
fn each_read_of_the_second_step_is_the_kernel_read_of_the_caller() {
    let reads = [
        ("fn same_parent(", "self.parent.is_some_and(|p| p.pid() == self.caller)"),
        ("fn start_rule(", "check(Form::Tool, Some(self.caller)).is_ok()"),
        ("fn under_limit(", "super::child_limits::still(self.place)"),
        ("fn run(", "crate::process::file_root(self.caller)"),
        ("fn authority(", "developer().ok().map(|(_, authority)| authority)"),
        ("fn held(", "crate::process::caps::bits(self.caller)"),
        ("fn tree(", "crate::process::tool_tree(self.caller)"),
    ];
    let live = body(CHILD, "impl Live for KernelLive<'_> {");
    for (head, read) in reads {
        let at = live.find(head).expect(head);
        let f = &live[at..at + live[at..].find("\n    }").expect("an end")];
        assert_eq!(f.lines().count(), 2, "{head} is one read");
        assert!(f.contains(read), "{head}: {f}");
    }
    let one = body(CHILD, "pub(crate) fn tool_step_one(");
    in_order(one, &["child_limits::check(caller)", "caps::bits(caller)", "file_root(caller)"]);
    assert!(one.contains("step_one(place.is_err(), requested, held, run.as_deref(), root_len,"));
    assert!(one.contains("Ok((first, place.map_err(|_| EAGAIN)?))"), "the place step 1 held");
}

#[test]
fn the_root_rule_is_asked_only_by_the_two_forms() {
    for (file, line) in lines_with("child_root(") {
        let own = file == "security/local_build/child_root.rs";
        let forms = ["security/local_build/named_rule.rs", "security/local_build/tool_again.rs"];
        assert!(own || forms.contains(&file.as_str()), "{file}: {line}");
    }
    for (file, _) in lines_with("run_and_root(") {
        assert!(file.ends_with("child_root.rs") || file.ends_with("tool_admit.rs"), "{file}");
    }
    assert!(TOOL.contains("assert!(super::form::ROOT_MAX <= admit::UNHELD_MAX);"));
    assert!(TOOL.contains("assert!(named_word::ROOT_MAX <= admit::UNHELD_MAX);"));
    assert!(TOOL.contains("admit::EPERM == ERRNO_PERM && admit::EAGAIN == ERRNO_AGAIN"));
    assert!(TOOL.contains("admit::EINVAL == ERRNO_INVAL && tool_again::EACCES == ERRNO_ACCES"));
    assert!(body(PROOF, "pub(super) fn proved(").contains("developer().map_err("));
    assert!(body(PROOF, "pub(super) fn label(").contains("short(measurement)"));
}
