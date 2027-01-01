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

//! The kind of a LocalSign holder as the start record keeps it (the hold
//! page of the ADR 0006 plan): `HeldSign`, private to pcb_hold.rs, made only
//! from a token and neither `Clone` nor `Copy`, in a private field whose one
//! writer, `record_holder`, tool_finish.rs alone calls, from the start; a
//! variant of `HolderKind` built only by the token and read only through
//! `starts_tools`, whose one caller is tool_parent.rs.

use super::{at, body, lines_with, HOLD, MARK};

const FINISH: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs"
);
const PARENT: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_parent.rs"
);
const KIND: &str = include_str!("../../../../../src/security/local_build/holder_kind.rs");

#[test]
fn held_sign_is_made_only_from_a_token_and_never_copied() {
    let at_type = at(HOLD, "\nstruct HeldSign {");
    let before = HOLD[..at_type].rsplit("\n\n").next().expect("a block");
    assert!(!before.contains("#[derive"), "HeldSign derives a trait");
    assert!(HOLD[at_type..].starts_with("\nstruct HeldSign {\n    kind: HolderKind,\n}"));
    assert!(!HOLD.contains("impl HeldSign"), "HeldSign gains a way to be made");
    for t in ["Clone", "Copy", "Default"] {
        assert!(lines_with(&format!("impl {t} for HeldSign")).is_empty());
    }
    let named = lines_with("HeldSign");
    assert!(named.iter().all(|(f, _)| f == "process/core/pcb_hold.rs"), "{named:?}");
    assert_eq!(HOLD.matches("HeldSign {").count(), 2, "one type, one literal");
    let record = body(HOLD, "pub struct LocalHold {");
    assert!(
        record.contains("\n    sign_holder: Mutex<Option<HeldSign>>,"),
        "the field is not private"
    );
    assert!(!record.contains("LocalSignHolder"), "the record keeps the token itself");
    let write = body(HOLD, "    pub(crate) fn record_holder(&self, holder: &LocalSignHolder) {");
    assert!(write.contains("*self.sign_holder.lock() = Some(HeldSign { kind: holder.kind() });"));
    let read = body(HOLD, "    pub fn holder_kind(&self) -> Option<HolderKind> {");
    assert!(read.contains("self.sign_holder.lock().as_ref().map(|h| h.kind)"));
}

#[test]
fn sign_holder_is_written_in_tool_finish_alone_from_the_start() {
    const FINISHER: &str = "kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs";
    for (file, line) in lines_with("record_holder(") {
        let def = file == "process/core/pcb_hold.rs" && line.contains("fn record_holder(");
        assert!(file == FINISHER || def, "{file} writes the holder: {line}");
    }
    for (file, line) in lines_with(".sign_holder") {
        assert!(file == "process/core/pcb_hold.rs", "{file} reaches the field: {line}");
    }
    let mark = body(FINISH, "pub(super) fn mark(");
    let written =
        at(mark, "if let Some(holder) = &start.holder {\n        p.hold.record_holder(holder);");
    assert!(written < at(mark, "let Some(tool) = &start.tool else"), "a start that is no tool");
}

#[test]
fn a_holder_kind_is_built_by_the_token_and_gives_a_right_in_tool_parent_alone() {
    for v in ["LinuxInstall", "Terminal", "SpawnProof"] {
        let named = lines_with(&format!("HolderKind::{v}"));
        let where_ = |f: &str| f == "userspace/sign_holder.rs" || f.ends_with("holder_kind.rs");
        assert!(named.iter().all(|(f, _)| where_(f)), "{v}: {named:?}");
    }
    for asks in ["starts_tools(", "types_for_person("] {
        let rule = body(KIND, &format!("pub fn {asks}"));
        assert!(rule.contains("matches!(kind, Some(HolderKind::Terminal))"), "{asks}");
    }
    /* The second gives no right: one reader, the wait of a stdin for its person. */
    let waits: Vec<_> =
        lines_with("types_for_person(").into_iter().filter(|(_, l)| !l.contains("fn ")).collect();
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert!(waits[0].0.ends_with("tool_capsules/runs.rs"));
    let asked: Vec<_> =
        lines_with("starts_tools(").into_iter().filter(|(_, l)| !l.contains("fn ")).collect();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(asked[0].0.ends_with("from_vfs/load/tool_parent.rs"));
    let holds = body(PARENT, "pub(crate) fn holds(");
    let kind = at(holds, "let kind = parent.and_then(crate::process::sign_holder);");
    assert!(kind < at(holds, "if holds_both(held) && starts_tools(kind) {\n        return true;"));
    let reader = body(MARK, "pub fn sign_holder(");
    assert!(reader.contains("live(pid).and_then(|p| p.hold.holder_kind())"));
}
