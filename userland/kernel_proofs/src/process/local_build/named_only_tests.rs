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

//! The tool form to a tool of a pack tree (src/security/local_build/
//! named_only.rs), C2 of the go run page of ADR 0006: EPERM for a caller
//! whose tool tree has a pack, by the tree alone, asked by the arm of the
//! tool form on a development kernel before it reads a byte the request
//! names, and never by the named arm, which still starts the images of
//! that pack.

use super::named_fixture::{admitted, ask, packs, tree, word};
use super::{at, body, lines_with};
use crate::security::local_build::named_only::{packed, refuses_tool_form};
use crate::security::local_build::named_pack::PACKS;
use crate::security::local_build::named_rule::{decide, GRANTED_ROUTE};

const TOOL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/tool.rs");
const RULE: &str = include_str!("../../../../../src/security/local_build/named_only.rs");
const DEV: &str = "#[cfg(feature = \"nonos-dev-attest\")]\npub(super) fn start(";
const RELEASE: &str = "#[cfg(not(feature = \"nonos-dev-attest\"))]\npub(super) fn start(";

#[test]
fn a_tree_with_a_pack_is_refused_the_tool_form_and_no_other_is() {
    let packs = packs();
    assert!(packed(&packs, Some(tree("go-test"))));
    assert!(packed(&packs, Some(tree("cc-test"))));
    assert!(!packed(&packs, Some(tree("rustc-test"))), "a tree with no pack");
    assert!(!packed(&packs, None), "a process of no tree");
    assert!(!packed(&[], Some(tree("go-test"))), "a kernel with no pack");
    assert!(!packed(&packs[1..], Some(tree("go-test"))), "the pack of another tree");
    for t in ["go-test", "cc-test", "rustc-test"] {
        assert_eq!(refuses_tool_form(Some(tree(t))), packed(PACKS, Some(tree(t))), "{t}");
    }
    assert!(!refuses_tool_form(None));
    // The packs here are none (the images are not built for a host): the
    // answer of the kernel reads the packs of the kernel, whatever they are.
    let answer = body(RULE, "pub fn refuses_tool_form(");
    assert!(answer.ends_with("{\n    packed(PACKS, tree)"), "{answer}");
}

#[test]
fn the_named_arm_still_starts_the_pack_of_a_refused_tree() {
    let packs = packs();
    for (tool, name) in [("go-test", "compile"), ("cc-test", "lld")] {
        assert!(packed(&packs, Some(tree(tool))));
        let (c, a) = (admitted(tool), ask(tool, name.as_bytes()));
        let got = decide(GRANTED_ROUTE, &c, word(name.as_bytes()), a, &packs);
        assert_eq!(got.map(|n| n.image.name), Ok(name), "{tool}");
    }
}

#[test]
fn the_tool_arm_asks_it_first_with_one_line_and_no_other_path_does() {
    let dev = body(TOOL, DEV);
    let ask = at(dev, "if refuses_tool_form(crate::process::tool_tree(caller)) {");
    assert!(at(dev, "let caller = crate::process::current_process_id()") < ask);
    for later in ["tool_step_one(", "hold(&[", "read_blob(", "spawn_tool_child("] {
        assert!(ask < at(dev, later), "{later} before the rule");
    }
    let refusal = &dev[ask..ask + at(&dev[ask..], "\n    }\n")];
    assert!(refusal.contains("[CAP-DENY] proc spawn: pid={caller} tool form, a pack tree"));
    assert!(refusal.contains("return Err(ERRNO_PERM);"), "{refusal}");
    assert!(!body(TOOL, RELEASE).contains("refuses_tool_form"));
    for (file, line) in lines_with("named_only") {
        let own = file == "security/local_build/named_only.rs";
        let root = file == "security/local_build/mod.rs" && line == "pub mod named_only;";
        let arm = file == "syscall/microkernel/proc_spawn/tool.rs";
        assert!(own || root || arm, "{file}: {line}");
    }
    for (file, _) in lines_with("refuses_tool_form(") {
        let ok = ["security/local_build/named_only.rs", "syscall/microkernel/proc_spawn/tool.rs"];
        assert!(ok.contains(&file.as_str()), "{file} asks the rule");
    }
}
