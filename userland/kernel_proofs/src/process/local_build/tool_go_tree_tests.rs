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

//! The third tool tree, `/tmp/go` of go-test
//! (adr/0006-clang-lld-image-bound-go.md): its namespace is a tool
//! namespace, its service and reply names are tool names, which the names
//! check refuses to the signed form and to a load (tool_root_tests.rs), and
//! only a process rooted in it roots a child there. A name that only
//! begins as the tree does, `/tmp/gox`, is outside.

use alloc::format;

use crate::security::local_build::sign_mask::is_tool_namespace;
use crate::security::local_build::tool_trees::{is_tool_name, run_root, tree_of, trees};
use crate::security::local_build_rules::rules::narrow_root;

const NS: &str = "systems.nonos.tool.go-test";

#[test]
fn go_test_is_a_tool_namespace_with_its_own_tree() {
    assert!(is_tool_namespace(NS));
    let tree = tree_of(NS).expect("go-test has a tree");
    assert_eq!((tree.tree, tree.service), ("/tmp/go", "tool.go-test"));
    assert_eq!(tree.reply, "endpoint.tool.go-test.reply");
    assert!(trees().any(|t| t == "/tmp/go"));
}

#[test]
fn the_names_check_refuses_the_names_of_go_test_alone() {
    for name in ["tool.go-test", "endpoint.tool.go-test.reply"] {
        assert!(is_tool_name(name), "{name}");
    }
    let others = ["tool.go", "go-test", "tool.go-test.1", "endpoint.tool.go-test", "tool.gox"];
    for name in others {
        assert!(!is_tool_name(name), "{name}");
    }
}

#[test]
fn a_root_in_go_is_refused_to_a_parent_not_rooted_in_it() {
    let run = run_root("/tmp/go", 0x5a, 1);
    let dotted = format!("/tmp/./x/../go/{}", &run["/tmp/go/".len()..]);
    let cc = run_root("/tmp/cc", 0x5a, 1);
    for asked in ["/tmp/go", run.as_str(), &format!("{run}/child/1"), &dotted] {
        assert_eq!(narrow_root(None, asked, trees()), None, "the whole store, {asked}");
        assert_eq!(narrow_root(Some("/"), asked, trees()), None, "the root /, {asked}");
        assert_eq!(narrow_root(Some("/tmp"), asked, trees()), None, "/tmp, {asked}");
        assert_eq!(narrow_root(Some(&cc), asked, trees()), None, "a run of cc, {asked}");
    }
    let into_go = format!("{cc}/../../go/{}", &run["/tmp/go/".len()..]);
    assert_eq!(narrow_root(Some(&cc), &into_go, trees()), None);
}

#[test]
fn a_go_run_roots_its_children_in_it_and_gox_is_outside() {
    let run = run_root("/tmp/go", 0xab, 3);
    let child = format!("{run}/child/1");
    assert_eq!(narrow_root(Some(&run), &child, trees()).as_deref(), Some(child.as_str()));
    assert_eq!(narrow_root(Some("/tmp/go"), &run, trees()).as_deref(), Some(run.as_str()));
    for beside in ["/tmp/gox", "/tmp/gox/a.1", "/tmp/go.1"] {
        assert_eq!(narrow_root(None, beside, trees()).as_deref(), Some(beside), "{beside}");
    }
    assert_eq!(narrow_root(Some(&run), "/tmp/gox", trees()), None, "never wider than the parent");
}
