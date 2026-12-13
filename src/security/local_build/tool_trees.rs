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

//! The tool trees of the kernel: for each tool program, the namespace its
//! signed manifest carries, the one tree its runs are rooted in, and the
//! service and reply names it registers (userland/capsule_cc_test/Capsule.mk,
//! userland/capsule_rustc_test/Capsule.mk). Pure, and compiled on every
//! kernel, so each rule that reads a tree reads the same table.

/// One tool program and the names that are its alone.
#[derive(Debug, PartialEq, Eq)]
pub struct ToolTree {
    pub namespace: &'static str,
    pub tree: &'static str,
    pub service: &'static str,
    pub reply: &'static str,
}

pub const TOOL_TREES: &[ToolTree] = &[
    ToolTree {
        namespace: "systems.nonos.tool.cc-test",
        tree: "/tmp/cc",
        service: "tool.cc-test",
        reply: "endpoint.tool.cc-test.reply",
    },
    ToolTree {
        namespace: "systems.nonos.tool.rustc-test",
        tree: "/tmp/rustc",
        service: "tool.rustc-test",
        reply: "endpoint.tool.rustc-test.reply",
    },
];

/// The tool tree of a signed namespace, None for any other namespace.
pub fn tree_of(namespace: &str) -> Option<&'static ToolTree> {
    TOOL_TREES.iter().find(|t| t.namespace == namespace)
}
