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
//! What a new process control block stands in, given to `build_pcb` whole.

use super::super::pcb::ProcessControlBlock;
#[cfg(feature = "nonos-staged-load")]
use crate::syscall::microkernel::capsule_load::StageAccount;
#[cfg(feature = "nonos-staged-load")]
use alloc::sync::Arc;

/// What a new block stands in: its capability word and its workbench, and
/// with `nonos-staged-load` the stage account of its process (ADR 0004),
/// given together so no constructor can set one and forget another.
pub(super) struct Standing {
    pub caps: u64,
    pub workbench: Option<u64>,
    #[cfg(feature = "nonos-staged-load")]
    stage: Option<Arc<StageAccount>>,
}

impl Standing {
    /// A new process, with an account of its own.
    pub(super) fn new(caps: u64, workbench: Option<u64>) -> Self {
        Standing {
            caps,
            workbench,
            #[cfg(feature = "nonos-staged-load")]
            stage: None,
        }
    }

    /// A thread of `parent`, in the account of its process.
    #[cfg(feature = "nonos-staged-load")]
    pub(super) fn thread(caps: u64, workbench: Option<u64>, parent: &ProcessControlBlock) -> Self {
        let stage = Some(Arc::clone(&parent.stage_account));
        Standing { caps, workbench, stage }
    }

    /// A thread of a process.
    #[cfg(not(feature = "nonos-staged-load"))]
    pub(super) fn thread(caps: u64, workbench: Option<u64>, _: &ProcessControlBlock) -> Self {
        Standing { caps, workbench }
    }

    /// The account of the new block: that of its process, or a new one.
    #[cfg(feature = "nonos-staged-load")]
    pub(super) fn account(&self) -> Result<Arc<StageAccount>, &'static str> {
        self.stage.clone().map_or_else(StageAccount::open, Some).ok_or("stage tokens spent")
    }
}
