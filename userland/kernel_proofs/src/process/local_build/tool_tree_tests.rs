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

//! The kernel tool trees (src/security/local_build/tool_trees.rs): each
//! entry carries the namespace, service and reply name its Capsule.mk signs,
//! and the tree that Capsule.mk writes under.

use crate::security::local_build_tools::tool_trees::{tree_of, TOOL_TREES};

const MK: &[(&str, &str)] = &[
    ("cc-test", include_str!("../../../../capsule_cc_test/Capsule.mk")),
    ("rustc-test", include_str!("../../../../capsule_rustc_test/Capsule.mk")),
];

fn value<'a>(mk: &'a str, key: &str) -> &'a str {
    let line = mk
        .lines()
        .find(|l| l.split_whitespace().next() == Some(key))
        .unwrap_or_else(|| panic!("no {key}"));
    line.split_once(":=").map(|(_, v)| v.trim()).expect("a value")
}

/// The name of an endpoint line, `kind:port:name`.
fn endpoint(mk: &str, key: &str) -> String {
    String::from(value(mk, key).rsplit(':').next().expect("a name"))
}

#[test]
fn each_entry_is_the_names_its_capsule_signs() {
    assert_eq!(TOOL_TREES.len(), MK.len(), "a tool tree with no Capsule.mk, or the reverse");
    for (handle, mk) in MK {
        let ns = value(mk, "CAPSULE_NAMESPACE");
        let tree = tree_of(ns).unwrap_or_else(|| panic!("{handle}: {ns} has no tree"));
        assert_eq!(tree.service, endpoint(mk, "CAPSULE_SERVICE_ENDPOINT"), "{handle}");
        assert_eq!(tree.reply, endpoint(mk, "CAPSULE_REPLY_ENDPOINT"), "{handle}");
        assert!(mk.contains(&format!("written under {}", tree.tree)), "{handle}: its tree");
    }
}

#[test]
fn no_other_name_has_a_tree() {
    for other in ["systems.nonos.tool", "systems.nonos.tool.cc-test.x", "", "vfs_pool", "/tmp/cc"] {
        assert_eq!(tree_of(other), None, "{other}");
    }
    let trees: Vec<&str> = TOOL_TREES.iter().map(|t| t.tree).collect();
    assert_eq!(trees, ["/tmp/cc", "/tmp/rustc"]);
}
