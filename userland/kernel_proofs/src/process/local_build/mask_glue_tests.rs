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

//! The glue of the mask of the install words (the mask page of the ADR 0006
//! plan): the mask taken from the caps and the envelope before
//! `spawn_word`, from a `MaskIn` each of the three callers of
//! `install_caps` passes, never from a record, by the one call of
//! `cleared`; `copy.rs` and `local_finish.rs` pass no token and no tool.

use super::{at, body, lines_with};

const DIR: &str = "kernel_core/process_spawn/capsule_spawn/runner/install/";
const CAPS: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs"
);
const PARAMS: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/params.rs"
);
const INSTALL: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const COPY: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs"
);
const LOCAL: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs"
);

/// From the inputs of the mask to the one call of `words`, line for line.
const PINNED: &str = "let kind = mask.holder.map(|h| h.kind());
    let by = mask.tool.map(|t| t.started_by);
    let clear = cleared(kind, by, mask.tool_namespace, mask.tree);
    let member = member_grants(pid)?;
    let w = words(clear, caps_bits, envelope, member, super::super::profile_gate::caps);\n";

#[test]
fn install_caps_writes_the_words_of_words_and_no_other() {
    let f = body(CAPS, "pub(super) fn install_caps(");
    assert!(f.contains(PINNED), "the inputs of words changed");
    let binds = [("let kind =", 1), ("let by =", 1), ("let clear =", 1), ("let member =", 1)];
    for (bind, n) in binds.into_iter().chain([("let w =", 1), ("let envelope =", 0)]) {
        assert_eq!(f.matches(bind).count(), n, "{bind}");
    }
    assert_eq!(f.matches("let caps_bits =").count() + f.matches("let (").count(), 0);
    // After the call no input is read again: each word written is one of `w`.
    let after: String = f[at(f, PINNED) + PINNED.len()..]
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    let mut names = after.split(|c: char| !(c.is_alphanumeric() || c == '_'));
    let inputs = ["caps_bits", "envelope", "clear", "kind", "by", "member", "mask", "cleared"];
    assert!(names.all(|n| !inputs.contains(&n)), "an input read after words: {after}");
    let writes = ["install_spawn(pid, w.installed)", "caps_envelope::record(pid, w.bound)"];
    for write in writes.into_iter().chain(["declare(pid, w.declared)", "withholds_debug(w.caps)"]) {
        assert_eq!(after.matches(write).count(), 1, "{write}");
    }
    assert!(after.ends_with("Ok(w.taken)") && !f.contains("deny_lines(") && !f.contains("hold."));
    for read in ["sign_holder(", "started_by(", "tool_namespace(", "PROCESS_TABLE", "spawn_word("] {
        assert!(!f.contains(read), "the mask reads the record, or a word is cut twice: {read}");
    }
    let input = body(CAPS, "pub(super) struct MaskIn<'a> {");
    assert!(input.contains("pub holder: Option<&'a LocalSignHolder>,"), "a kind, not a token");
    assert!(input.contains("pub tool: Option<&'a ToolStart>,"));
}

#[test]
fn each_caller_passes_a_mask_and_the_two_tokenless_pass_none() {
    let calls = lines_with("install_caps::install_caps(");
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert!(INSTALL.contains("install_caps(pid, caps, params.caps_envelope, &params.mask())?;"));
    let mask = body(PARAMS, "    pub(super) fn mask(&self) -> MaskIn<'_> {");
    assert!(mask.contains("holder: self.start.holder.as_ref(),"));
    assert!(mask.contains("tool: self.start.tool.as_ref(),"));
    assert!(mask.contains("tool_namespace: self.gate.tool_namespace,"));
    assert!(mask.contains("tree: self.gate.tree.is_some(),"));
    let copy = body(COPY, "fn finish(");
    let start = at(copy, "let mask = MaskIn {");
    let masked = &copy[start..start + at(&copy[start..], "    };")];
    for field in ["holder: None,", "tool: None,"] {
        assert!(masked.contains(field), "{masked}");
    }
    // A copy is masked as its program was: both from the params, which
    // copy_child.rs fills from Admitted (tool_namespace_tests.rs).
    assert!(masked.contains("tool_namespace: params.tool_namespace,"), "{masked}");
    assert!(masked.contains("tree: params.tree,"), "{masked}");
    assert!(!copy.contains("tree: false") && !copy.contains("tree: true"));
    assert!(copy.contains("install_caps(pid, params.caps, params.caps, &mask)?;"));
    let local = body(LOCAL, "pub(super) fn finish(");
    let none = "MaskIn { holder: None, tool: None, tool_namespace: false, tree: false };";
    assert!(
        local.contains(none)
            && local.contains("install_caps(pid, params.caps, params.caps, &mask)?;")
    );
    for (name, src) in [("copy.rs", COPY), ("local_finish.rs", LOCAL)] {
        for kind in ["ToolStart", "HolderKind", "StartedBy", "cleared("] {
            assert!(!src.contains(kind), "{name} names {kind}");
        }
    }
    let built = lines_with("MaskIn {");
    assert!(built.iter().all(|(f, _)| f.starts_with(DIR)), "{built:?}");
}

#[test]
fn cleared_is_called_in_install_caps_alone() {
    let calls: Vec<_> = lines_with("cleared(")
        .into_iter()
        .filter(|(_, l)| super::holder_pin::bounded(l, "cleared(") > 0 && !l.contains("fn "))
        .collect();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].0, format!("{DIR}install_caps.rs"));
}
