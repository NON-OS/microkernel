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
//! The root of a run (adr/0006-clang-lld-image-bound-plan-run.md): only a
//! process rooted inside a tool tree roots a child there (`narrow_root`,
//! rule 3 of the root page), each tool start of a boot is rooted at a run of
//! its own, `<tree>/<boot>.<n>`, and the names check refuses the names of a
//! tool tree to the signed form and to a load, whatever namespace signs.

use alloc::collections::BTreeSet;
use alloc::format;

use super::{at, body};
use crate::security::local_build::tool_trees::{is_tool_name, run_root, trees, TOOL_TREES};
use crate::security::local_build_rules::rules::{inside_root, narrow_root, normalize};

const FINISH: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs"
);
/// A file of the load of the kernel: the names check, the signed form or a load.
fn load(file: &str) -> String {
    let dir = "../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load";
    std::fs::read_to_string(format!("{}/{dir}/{file}", env!("CARGO_MANIFEST_DIR"))).expect("reads")
}

#[test]
fn a_root_in_a_tool_tree_is_refused_to_a_parent_not_rooted_in_it() {
    for asked in ["/tmp/cc", "/tmp/cc/1.2", "/tmp/./x/../cc/1.2/child", "/tmp/rustc/a.1"] {
        assert_eq!(narrow_root(None, asked, trees()), None, "the whole store, {asked}");
        assert_eq!(narrow_root(Some("/"), asked, trees()), None, "the root /, {asked}");
        assert_eq!(narrow_root(Some("/tmp"), asked, trees()), None, "/tmp, {asked}");
    }
    let other = run_root("/tmp/rustc", 1, 1);
    assert_eq!(narrow_root(Some(&other), &format!("{other}/../../cc/1.1"), trees()), None);
}

#[test]
fn a_run_roots_its_children_in_its_own_run_and_other_roots_are_as_before() {
    let run = run_root("/tmp/cc", 0xab, 3);
    let child = format!("{run}/child/1");
    assert_eq!(narrow_root(Some(&run), &child, trees()).as_deref(), Some(child.as_str()));
    assert_eq!(narrow_root(Some("/tmp/cc"), &run, trees()).as_deref(), Some(run.as_str()));
    assert_eq!(narrow_root(None, "/tmp/ccx", trees()).as_deref(), Some("/tmp/ccx"));
    assert_eq!(narrow_root(Some("/ws"), "/ws/a", trees()).as_deref(), Some("/ws/a"));
    assert_eq!(narrow_root(Some("/ws/a"), "/ws", trees()), None, "never wider than the parent");
}

#[test]
fn the_run_root_has_its_shape_and_two_runs_never_share_one() {
    assert_eq!(run_root("/tmp/cc", 0x0123_4567_89ab_cdef, 7), "/tmp/cc/0123456789abcdef.7");
    let mut seen = BTreeSet::new();
    for t in TOOL_TREES {
        for n in 0..64 {
            let root = run_root(t.tree, 0x5a, n);
            assert!(inside_root(t.tree, &root) && root != t.tree, "{root}");
            assert_eq!(normalize(&root).as_deref(), Some(root.as_str()), "{root}");
            assert!(seen.insert(root), "two runs share a root");
        }
    }
}

#[test]
fn each_run_takes_the_word_of_its_boot_and_a_count_of_its_own() {
    assert!(FINISH.contains("static BOOT: Once<u64> = Once::new();"));
    assert!(FINISH.contains("static RUNS: AtomicU64 = AtomicU64::new(0);"));
    let mark = body(FINISH, "pub(super) fn mark(");
    let boot = at(mark, "let boot = *BOOT.call_once(");
    let n = at(mark, "let n = RUNS.fetch_add(1, Ordering::Relaxed);");
    assert!(boot < n && n < at(mark, "run_root(tool.tree.tree, boot, n)"));
    let no_tool = at(mark, "let Some(tool) = &start.tool else { return Ok(()) };");
    assert!(no_tool < boot, "no tool, no run");
}

#[test]
fn the_names_of_a_tool_tree_are_the_tool_names_and_no_other_is() {
    let cc = ["tool.cc-test", "endpoint.tool.cc-test.reply"];
    for name in cc.into_iter().chain(["tool.rustc-test", "endpoint.tool.rustc-test.reply"]) {
        assert!(is_tool_name(name), "{name}");
    }
    for name in ["tool.cc-test.1", "tool.cc", "endpoint.tool.cc-test", "tool.sd", ""] {
        assert!(!is_tool_name(name), "{name}");
    }
    assert!(TOOL_TREES.iter().all(|t| is_tool_name(t.service) && is_tool_name(t.reply)));
}

#[test]
fn the_names_check_refuses_them_first_by_name_alone() {
    let names = load("names.rs");
    let check = body(&names, "pub(super) fn check(");
    let tool = at(check, "if is_tool_name(service) || is_tool_name(reply) {");
    let refused = at(&check[tool..], "return Err(LoadError::ReservedName);");
    assert!(tool + refused < at(check, "admit_loaded("), "a name of a tool tree is asked first");
    let line = check[tool..].lines().next().expect("the line");
    assert!(!line.contains("namespace") && !line.contains("tree_of"), "keyed on the name: {line}");
}

#[test]
fn the_signed_form_and_a_load_each_ask_the_names_check_before_the_spawn() {
    for (file, head, call) in [
        ("child.rs", "pub(crate) fn spawn_child(", "names::check(slot.service, slot.reply,"),
        ("spawn.rs", "pub(crate) fn load_capsule_from_vfs(", "named::named(&manifest,"),
    ] {
        let src = load(file);
        let f = body(&src, head);
        assert!(at(f, call) < at(f, "spawn_verified_as("), "{head}");
        assert!(at(f, call) < at(f, "let spec = CapsuleSpecVerified"), "{head}");
    }
    // The staged load asks it through the same `named`, before its spawn.
    assert!(body(&load("named.rs"), "pub(super) fn named(").contains("names::check(service.0,"));
    let staged = load("staged.rs");
    let start = body(&staged, "pub(crate) fn start(");
    assert!(at(start, "named(&manifest, requested_caps,") < at(start, "spawn_staged("));
}
