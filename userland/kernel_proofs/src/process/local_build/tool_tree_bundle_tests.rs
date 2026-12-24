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

//! The bundle of each kernel tool tree (ADR 0024, the table page): none
//! while no start table row needs a tree, so the names check and the
//! trees answer as before; the child pairs of a tree with a bundle are
//! its names; and no tree holds another.

use crate::security::local_build_tools::tool_trees::{
    is_tool_name, names_tool, ToolTree, TOOL_TREES,
};

const CARGO: ToolTree = ToolTree {
    namespace: "systems.nonos.tool.cargo",
    tree: "/tmp/tc/cargo",
    service: "tool.cargo",
    reply: "endpoint.tool.cargo.reply",
    bundle: Some("rustc"),
};

#[test]
fn with_no_table_every_tree_has_no_bundle_and_no_child_pair() {
    assert!(TOOL_TREES.iter().all(|t| t.bundle.is_none()));
    for t in TOOL_TREES {
        assert!(is_tool_name(t.service) && is_tool_name(t.reply), "{}", t.service);
        for k in 0..4 {
            assert!(!is_tool_name(&format!("{}.{k}", t.service)), "{} {k}", t.service);
            assert!(!is_tool_name(&format!("endpoint.{}.{k}.reply", t.service)));
        }
    }
}

#[test]
fn the_child_pairs_of_a_tree_with_a_bundle_are_its_names() {
    for k in 0..4 {
        assert!(names_tool(&CARGO, &format!("tool.cargo.{k}")), "{k}");
        assert!(names_tool(&CARGO, &format!("endpoint.tool.cargo.{k}.reply")), "{k}");
    }
    for other in [
        "tool.cargo.4",
        "tool.cargo.01",
        "tool.cargo.",
        "tool.cargo0",
        "endpoint.tool.cargo.0",
        "endpoint.tool.cargo.4.reply",
        "endpoint.tool.cargox.0.reply",
        "tool.cargo.0.reply",
    ] {
        assert!(!names_tool(&CARGO, other), "{other}");
    }
    let none = ToolTree { bundle: None, ..CARGO };
    assert!(!names_tool(&none, "tool.cargo.0"));
    assert!(names_tool(&none, "tool.cargo") && names_tool(&none, "endpoint.tool.cargo.reply"));
}

#[test]
fn no_tree_holds_another() {
    let holds =
        |a: &str, b: &str| b.strip_prefix(a).is_some_and(|r| r.is_empty() || r.starts_with('/'));
    for (i, a) in TOOL_TREES.iter().enumerate() {
        for (j, b) in TOOL_TREES.iter().enumerate() {
            assert!(i == j || !holds(a.tree, b.tree), "{} holds {}", a.tree, b.tree);
        }
    }
}
