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

//! The arm of the named form on a development kernel
//! (proc_spawn/named.rs): the gate of the rule before any byte the request
//! names is read, the name and the root read once each and bounded by the
//! word, the rule in its order, step 1 of the tool form, the hold of the
//! arguments, the root and the name, the tree of the gate read again, and
//! the child from the bytes of the pack, named on its line; the caller as
//! the start rule reads it, from the process table.

use super::body;

const NAMED: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/named.rs");

/// Each of `marks` in `src`, in this order.
fn in_order(src: &str, marks: &[&str]) {
    let mut from = 0;
    for m in marks {
        let i = src[from..].find(m).unwrap_or_else(|| panic!("{m} out of order"));
        from += i + m.len();
    }
}

#[test]
fn the_development_arm_reads_nothing_before_the_gate_and_no_image_bytes() {
    let arm = body(NAMED, "#[cfg(feature = \"nonos-dev-attest\")]\npub(super) fn start(");
    let steps = [
        "gate(ROUTE, &caller, w).map_err(|r| refusal(r, pid))?;",
        "read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?;",
        "read_blob(Artifact::Manifest, req.manifest_ptr, req.manifest_len)?;",
        "named(&caller, w, asked, PACKS).map_err(|r| refusal(r, pid))?.image;",
        "tool_step_one(pid, req.requested_caps, req.manifest_len, || Ok(root))?;",
        "(Artifact::Args, req.args_len),",
        "(Artifact::Manifest, req.manifest_len),",
        "(Artifact::Elf, req.elf_len),",
        "])?;",
        "if !caller.tree.zip(crate::process::tool_tree(pid)).is_some_and(|(a, b)| core::ptr::eq(a, b)) {\n        return Err(refusal(Refusal::Perm, pid));\n    }",
        "read_blob(Artifact::Args, req.args_ptr, req.args_len)?.take()?;",
        "(image.bytes, Some(image.name), false)",
        "spawn_tool_child(bytes, pid, &first, &place, &args, stdio, errno)?;",
    ];
    in_order(arm, &steps);
    assert_eq!(arm.matches("read_blob(").count(), 3, "the name, the root, the arguments");
    assert_eq!(arm.matches("gate(").count(), 1);
    assert_eq!(arm.matches("hold(").count(), 1, "the name and the root counted with the arguments");
    assert_eq!(arm.matches("tool_tree(pid)").count(), 2, "the tree at the gate and once again");
    for (field, read) in [
        ("rooted:", "crate::process::rooted(pid)"),
        ("tool:", "crate::process::tool(pid)"),
        ("started_by:", "crate::process::started_by(pid)"),
        ("caps:", "crate::process::caps::bits(pid).unwrap_or(0)"),
        ("tree:", "crate::process::tool_tree(pid)"),
        ("root:", "run.as_deref()"),
    ] {
        assert!(arm.contains(&format!("{field} {read},")), "{field}");
    }
    assert!(arm.contains("let run = crate::process::file_root(pid).flatten();"));
    let bound = "const _: () = assert!(ROOT_MAX + NAME_MAX <= UNHELD_MAX);";
    assert!(NAMED.contains(bound), "the name and the root copied before the hold, bounded");
}

#[cfg(feature = "nonos-dev-attest")]
#[test]
fn a_development_kernel_grants_the_route_and_keeps_the_order() {
    use super::named_fixture::{admitted, ask, packs, refused, word, BAD};
    use crate::security::local_build::named_rule::{named, Refusal, GRANTED, GRANTED_ROUTE, ROUTE};
    assert!(GRANTED && ROUTE == GRANTED_ROUTE);
    let (packs, go) = (packs(), admitted("go-test"));
    for name in ["compile", "asm", "link"] {
        let got = named(&go, word(name.as_bytes()), ask("go-test", name.as_bytes()), &packs);
        assert_eq!(got.map(|n| n.image.name), Ok(name));
    }
    let compile = ask("go-test", b"compile");
    assert_eq!(named(&refused()[0], BAD, compile, &packs).err(), Some(Refusal::Perm));
    assert_eq!(named(&go, BAD, compile, &packs).err(), Some(Refusal::Inval));
    let nope = ask("go-test", b"nope");
    assert_eq!(named(&go, word(b"nope"), nope, &packs).err(), Some(Refusal::NoEnt));
    let (cc, asked) = (admitted("cc-test"), ask("cc-test", b"compile"));
    assert_eq!(named(&cc, word(b"compile"), asked, &packs).err(), Some(Refusal::NoEnt));
}
