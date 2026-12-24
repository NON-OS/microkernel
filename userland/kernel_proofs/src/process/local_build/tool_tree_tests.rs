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
//! and the tree that Capsule.mk writes under. A tree whose capsule is not
//! built yet has its names pinned in `UNBUILT`, and no Capsule.mk may carry
//! them until it moves to `MK`; go-test moved with its capsule
//! (adr/0006-clang-lld-image-bound-go-run.md, G3).

use crate::security::local_build_tools::tool_trees::{tree_of, TOOL_TREES};

#[path = "tool_tree_bundle_tests.rs"]
mod bundle;

const MK: &[(&str, &str)] = &[
    ("cc-test", include_str!("../../../../capsule_cc_test/Capsule.mk")),
    ("rustc-test", include_str!("../../../../capsule_rustc_test/Capsule.mk")),
    ("go-test", include_str!("../../../../capsule_go_test/Capsule.mk")),
];

/// The trees whose capsule is not built: namespace, tree, service, reply.
const UNBUILT: &[[&str; 4]] = &[];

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
    let built = TOOL_TREES.len() - UNBUILT.len();
    assert_eq!(built, MK.len(), "a tool tree with no Capsule.mk, or the reverse");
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
    let go = ["systems.nonos.tool.go", "systems.nonos.tool.go-test.x", "/tmp/go", "tool.go-test"];
    for other in ["systems.nonos.tool", "systems.nonos.tool.cc-test.x", "", "vfs_pool", "/tmp/cc"]
        .into_iter()
        .chain(go)
    {
        assert_eq!(tree_of(other), None, "{other}");
    }
    let trees: Vec<&str> = TOOL_TREES.iter().map(|t| t.tree).collect();
    assert_eq!(trees, ["/tmp/cc", "/tmp/rustc", "/tmp/go"]);
}

#[test]
fn a_tree_with_no_capsule_has_its_names_and_no_capsule_carries_them() {
    let userland = format!("{}/..", env!("CARGO_MANIFEST_DIR"));
    let mks: Vec<String> = std::fs::read_dir(&userland)
        .expect("userland")
        .filter_map(|d| std::fs::read_to_string(d.ok()?.path().join("Capsule.mk")).ok())
        .collect();
    assert!(mks.len() > MK.len(), "no Capsule.mk read from {userland}");
    for [ns, tree, service, reply] in UNBUILT {
        let t = tree_of(ns).unwrap_or_else(|| panic!("{ns} has no tree"));
        assert_eq!([t.tree, t.service, t.reply], [*tree, *service, *reply], "{ns}");
        for mk in &mks {
            let carried = mk.lines().any(|l| l.split_whitespace().last() == Some(*ns));
            assert!(!carried, "a Capsule.mk carries {ns}: move it to MK");
        }
    }
}
