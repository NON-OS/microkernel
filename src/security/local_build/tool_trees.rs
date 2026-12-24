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
//! userland/capsule_rustc_test/Capsule.mk, go-test by the go page of ADR 0006).
//! Pure and compiled on every kernel: each rule that reads a tree reads it here.

/// One tool program and the names that are its alone.
#[derive(Debug, PartialEq, Eq)]
pub struct ToolTree {
    pub namespace: &'static str,
    pub tree: &'static str,
    pub service: &'static str,
    pub reply: &'static str,
    /// The toolchain bundle of a tree a start table row needs (ADR 0024,
    /// the table page), none for a tool built into the image.
    pub bundle: Option<&'static str>,
}

pub const TOOL_TREES: &[ToolTree] = &[
    ToolTree {
        namespace: "systems.nonos.tool.cc-test",
        tree: "/tmp/cc",
        service: "tool.cc-test",
        reply: "endpoint.tool.cc-test.reply",
        bundle: None,
    },
    ToolTree {
        namespace: "systems.nonos.tool.rustc-test",
        tree: "/tmp/rustc",
        service: "tool.rustc-test",
        reply: "endpoint.tool.rustc-test.reply",
        bundle: None,
    },
    ToolTree {
        namespace: "systems.nonos.tool.go-test",
        tree: "/tmp/go",
        service: "tool.go-test",
        reply: "endpoint.tool.go-test.reply",
        bundle: None,
    },
];

/// The tool tree of a signed namespace, None for any other namespace.
pub fn tree_of(namespace: &str) -> Option<&'static ToolTree> {
    TOOL_TREES.iter().find(|t| t.namespace == namespace)
}

/// The tool tree of a registered service name, None for any other name. A
/// tool start is chosen by this name; the spawn holds it to the tree of the
/// signed namespace (runner/start.rs).
pub fn tree_of_name(service: &str) -> Option<&'static ToolTree> {
    TOOL_TREES.iter().find(|t| t.service == service)
}

/// Whether `name` is the service or the reply name of a tool tree, or one
/// of the child pairs of a tree with a bundle. Only the registered tool
/// takes one: the names check of a signed start or a load refuses them
/// whatever namespace signs the manifest
/// (capsule_spawn/from_vfs/load/names.rs), so no copy holds the endpoint
/// the next start of the tool registers.
pub fn is_tool_name(name: &str) -> bool {
    TOOL_TREES.iter().any(|t| names_tool(t, name))
}

/// Whether `name` is a name of `tree`: its service, its reply, or, for a
/// tree with a bundle, `<service>.<k>` or `endpoint.<service>.<k>.reply`
/// for a chain child k of 0 to 3 (the chain page).
#[must_use]
pub fn names_tool(tree: &ToolTree, name: &str) -> bool {
    if tree.service == name || tree.reply == name {
        return true;
    }
    if tree.bundle.is_none() {
        return false;
    }
    let child = |rest: &str| matches!(rest, "0" | "1" | "2" | "3");
    let pair = name.strip_prefix(tree.service).and_then(|r| r.strip_prefix('.'));
    let reply = name.strip_prefix("endpoint.").and_then(|r| r.strip_prefix(tree.service));
    let reply = reply.and_then(|r| r.strip_prefix('.')).and_then(|r| r.strip_suffix(".reply"));
    pair.is_some_and(child) || reply.is_some_and(child)
}

/// The trees themselves, which only a process rooted inside one may root a
/// child in (rules_path.rs).
pub fn trees() -> impl Iterator<Item = &'static str> {
    TOOL_TREES.iter().map(|t| t.tree)
}

/// The root of run `n` of this boot, whose word is `boot`, in `tree`:
/// `<tree>/<boot>.<n>`, the word as sixteen hex digits.
pub fn run_root(tree: &str, boot: u64, n: u64) -> alloc::string::String {
    alloc::format!("{tree}/{boot:016x}.{n}")
}
