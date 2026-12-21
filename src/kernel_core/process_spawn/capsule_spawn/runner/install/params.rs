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

//! `InstallParams`: what an install needs beside its image and verdict:
//! names and ports, caps and envelope, an attested parent, the gate proof, argv, stdio routes,
//! the launch trace and the start beside the spec.

use super::super::super::attested_parent::AttestedParent;
use super::super::super::launch_trace::Trace;
use alloc::string::String;
use alloc::vec::Vec;

use super::super::preflighted::Preflighted;
use super::super::start::Start;
use super::install_caps::MaskIn;

pub(crate) struct InstallParams<'a> {
    pub name: &'a str,
    pub service_port: u32,
    pub reply_inbox: &'a str,
    pub reply_port: u32,
    pub caps_bits: u64,
    /// What a later grant may give this process (`process::caps_envelope`).
    pub caps_envelope: u64,
    pub debug_tag: &'static [u8],
    /*
     * Kernel-attested pid to parent the new process to instead of the
     * caller. `None` preserves the default (caller-as-parent) behavior.
     */
    pub on_behalf_of: Option<AttestedParent>,
    /// What the gate proved, the namespace of the capsule and whether it is the
    /// system, all recorded before the pid can run.
    pub gate: &'a Preflighted,
    /// The arguments of the process, set before it is queued to run (admit.rs).
    pub argv: Option<Vec<String>>,
    /// Where its stdout goes and its stdin comes from (process::stdio_route),
    /// set with its arguments.
    pub stdio: crate::process::stdio_route::Routes,
    /// Phase marks for this launch; empty unless `nonos-launch-trace`.
    pub trace: &'a Trace,
    /// The start beside the spec, the tool mark written from it
    /// (tool_finish.rs).
    pub start: Start,
    /// The run a staged image lies in, asked of the quarantine before the
    /// child first runs (`staged_run.rs`); `None` for an image in the heap.
    pub staged: Option<super::staged_run::StagedRun>,
}

impl InstallParams<'_> {
    /// What the mask of the install words learns of this spawn: the holder
    /// and the tool of its start, the namespace and the tree of its gate.
    pub(super) fn mask(&self) -> MaskIn<'_> {
        MaskIn {
            holder: self.start.holder.as_ref(),
            tool: self.start.tool.as_ref(),
            tool_namespace: self.gate.tool_namespace,
            tree: self.gate.tree.is_some(),
        }
    }
}
