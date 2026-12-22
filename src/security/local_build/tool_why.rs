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

//! Which check of the second step of the tool form (tool_again.rs) refused,
//! so the kernel can name it in its `[CAP-DENY]` line, as the local form
//! names its own (from_vfs/load/local_proof.rs). The errno each answers is
//! the one the caller always had: naming a refusal changes no decision.
//! Each line is a fixed string and two numbers the kernel holds, never text
//! a caller gave.

extern crate alloc;

use alloc::string::String;

use super::tool_admit::{EAGAIN, EINVAL, EPERM};
use super::tool_again::EACCES;

/// The check that refused, in the order step two asks them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Parent,
    StartRule,
    Limit,
    Run,
    Root,
    NoRoot,
    Caps,
    Tree,
}

impl Why {
    /// The errno the caller is answered.
    pub const fn errno(self) -> i64 {
        match self {
            Why::Limit => EAGAIN,
            Why::Root => EINVAL,
            Why::NoRoot => EACCES,
            Why::Parent | Why::StartRule | Why::Run | Why::Caps | Why::Tree => EPERM,
        }
    }

    /// The check, as the log names it.
    pub const fn says(self) -> &'static str {
        match self {
            Why::Parent => "the caller is not its attested process",
            Why::StartRule => "the start rule refuses the tool form",
            Why::Limit => "the children or depth of the caller are at the limit",
            Why::Run => "the run of the caller changed since step one",
            Why::Root => "the child root is not strictly below the run",
            Why::NoRoot => "no local root enrolled (Setup kept to NONOS software)",
            Why::Caps => "caps beyond the caller or the ceiling",
            Why::Tree => "the run is in no tool tree of the caller",
        }
    }

    /// The `[CAP-DENY]` line of this refusal for `pid`, which asked `caps`.
    pub fn line(self, pid: u32, caps: u64) -> String {
        let says = self.says();
        alloc::format!("[CAP-DENY] tool spawn: {says} (pid={pid} caps={caps:#x})")
    }
}
