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

//! `tool_namespace` (the mask page of the ADR 0006 plan): the prefix rule,
//! then its writer on every install path, each before the pid is queued:
//! `record` for every verified spawn, `copy.rs` from the `Admitted` record
//! of its program, `local_finish.rs` false; a thread copies it, and a pid
//! with no live record reads as of a tool namespace.

use core::sync::atomic::Ordering;

use super::pcb_hold::LocalHold;
use super::{at, body, lines_with, MARK};
use crate::security::local_build::sign_mask::{is_tool_namespace, TOOL_PREFIX};
use crate::security::local_build::tool_trees::TOOL_TREES;

const PREFLIGHT: &str =
    include_str!("../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs");
const RECORD: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs"
);
const COPY: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs"
);
const LOCAL: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs"
);
const CHILD: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs"
);

#[test]
fn a_tool_namespace_is_one_under_the_tool_prefix() {
    assert_eq!(TOOL_PREFIX, "systems.nonos.tool.");
    for t in TOOL_TREES {
        assert!(is_tool_namespace(t.namespace), "{}", t.namespace);
    }
    for ns in ["systems.nonos.tool.cpython", "systems.nonos.tool.install"] {
        assert!(is_tool_namespace(ns), "{ns}");
    }
    let others =
        ["", "systems.nonos.tool", "systems.nonos.toolkit.a", "systems.nonos.app.terminal"];
    for ns in others.into_iter().chain(["systems.nonos.app.linux", "x.systems.nonos.tool.cc"]) {
        assert!(!is_tool_namespace(ns), "{ns}");
    }
}

#[test]
fn every_install_path_writes_it_before_the_queue() {
    let set =
        "tool_namespace: crate::security::local_build::sign_mask::is_tool_namespace(namespace),";
    assert!(body(PREFLIGHT, "pub(crate) fn run(").contains(set));
    let record = body(RECORD, "    pub(super) fn record(&self, pid: u32) {");
    assert!(record.contains("crate::process::mark_tool_namespace(pid, self.tool_namespace);"));
    assert!(record.contains("tool_namespace: self.tool_namespace,"), "a copy loses it");
    assert!(record.contains("tree: self.tree.is_some(),"));
    for (src, head, write) in [
        (COPY, "fn finish(", "crate::process::mark_tool_namespace(pid, params.tool_namespace);"),
        (LOCAL, "pub(super) fn finish(", "crate::process::mark_tool_namespace(pid, false);"),
    ] {
        let f = body(src, head);
        assert!(at(f, write) < at(f, "crate::sched::add_to_run_queue(pid);"), "{write}");
    }
    let params = body(CHILD, "pub(crate) fn spawn_copy_child(");
    assert!(params.contains("tool_namespace: admitted.tool_namespace,"));
    assert!(params.contains("tree: admitted.tree,"));
    assert!(!params.contains("tool_namespace: false") && !params.contains("tool_namespace: true"));
}

#[test]
fn it_has_one_writer_and_a_thread_copies_it() {
    let stores = lines_with(".tool_namespace.store(");
    assert_eq!(stores.len(), 2, "{stores:?}");
    for (file, line) in stores {
        assert!(file == "process/core/pcb_hold.rs" && line.trim().starts_with("self."), "{line}");
    }
    // Its one writer is named at its definition and in tool_mark.rs alone.
    let mut writers: Vec<_> =
        lines_with("set_tool_namespace(").into_iter().map(|(f, _)| f).collect();
    writers.sort();
    assert_eq!(writers, ["process/core/pcb_hold.rs", "process/core/tool_mark.rs"], "{writers:?}");
    let mark = body(MARK, "pub fn mark_tool_namespace(");
    assert!(mark.contains("p.hold.set_tool_namespace(on);"), "{mark}");
    let callers: Vec<_> = lines_with("mark_tool_namespace(")
        .into_iter()
        .filter(|(_, l)| !l.contains("fn mark_tool_namespace("))
        .map(|(f, _)| f)
        .collect();
    let want =
        ["runner/preflighted.rs", "runner/install/copy.rs", "runner/install/local_finish.rs"];
    assert_eq!(callers.len(), 3, "{callers:?}");
    assert!(want.iter().all(|w| callers.iter().any(|c| c.ends_with(w))), "{callers:?}");
    let process = LocalHold::unmarked();
    assert!(!process.tool_namespace.load(Ordering::Acquire));
    for on in [true, false, true] {
        process.set_tool_namespace(on);
        assert_eq!(process.tool_namespace.load(Ordering::Acquire), on, "the writer stores {on}");
    }
    let thread = LocalHold::unmarked();
    thread.inherit_from(&process);
    assert!(thread.tool_namespace.load(Ordering::Acquire), "a thread of a tool namespace");
    let read = body(MARK, "pub fn tool_namespace(");
    assert!(
        read.contains("live(pid).map_or(true, |p| p.hold.tool_namespace.load(Ordering::Acquire))")
    );
}
