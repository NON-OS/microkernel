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

//! The insert of a new process, and why a create is refused. With
//! `nonos-staged-load`, under a parent override (ADR 0004, checks page, and C2
//! of the fourth review), the parent is read in the hold of the table that
//! adds the child, and one gone, a zombie or terminated refuses it: a child
//! is then refused, or in the table when the finalize of its parent gives
//! its children to pid 1, never linked to a pid no longer there. Without it
//! `create_flagged` adds the child as on main and this insert is not built.

#[cfg(feature = "nonos-staged-load")]
use {
    super::super::pcb::ProcessControlBlock, super::super::types::Pid, super::types::PROCESS_TABLE,
    alloc::sync::Arc,
};

/// Why a create was refused: the attested parent ended (C2), or a refusal
/// with its reason.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Refused {
    #[cfg(feature = "nonos-staged-load")]
    ParentEnded,
    /// No memory for the capability table of the new process.
    NoMemory,
    Create(&'static str),
}

impl From<&'static str> for Refused {
    fn from(why: &'static str) -> Self {
        Refused::Create(why)
    }
}

impl Refused {
    /// The reason, for a caller that keeps a reason alone.
    pub(crate) fn why(self) -> &'static str {
        match self {
            #[cfg(feature = "nonos-staged-load")]
            Refused::ParentEnded => "the attested parent ended",
            Refused::NoMemory => "no memory for the capability table",
            Refused::Create(why) => why,
        }
    }
}

/// Enter `pcb` in the table under `parent`, a parent override, or refuse
/// it, its address space released, when that parent is no longer live.
#[cfg(feature = "nonos-staged-load")]
pub(super) fn enter(pcb: Arc<ProcessControlBlock>, parent: Option<Pid>) -> Result<(), Refused> {
    PROCESS_TABLE.add_under(pcb, parent).map_err(|pcb| {
        crate::process::address_space::lifecycle::release(&pcb);
        Refused::ParentEnded
    })
}
