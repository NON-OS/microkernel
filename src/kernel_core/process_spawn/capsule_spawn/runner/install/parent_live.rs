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

//! The second ask of every install once its child is in the process table:
//! its parent is not yet a zombie (ADR 0006, the tool children page). The
//! teardown of a tool stores the zombie under the state lock of the tool,
//! then lists its children. Read under that same lock after the insert,
//! either the read sees the zombie and the child is refused, or the list
//! comes after the insert and finds the child. A child put in the table
//! after the list would otherwise be given to pid 1 and run on.

use super::super::super::spec::SpawnError;
use crate::process::core::{ProcessState, Refused, PROCESS_TABLE};

/// The error of a create refused: `ParentEnded` when the attested parent
/// ended before the child entered the table (C2, EPERM), `NoMemory` when
/// there was no memory for its capability table (ENOMEM), else
/// `ProcessCreation`.
pub(super) fn refused(why: Refused) -> SpawnError {
    match why {
        #[cfg(feature = "nonos-staged-load")]
        Refused::ParentEnded => SpawnError::ParentEnded,
        Refused::NoMemory => SpawnError::NoMemory,
        Refused::Create(_) => SpawnError::ProcessCreation,
    }
}

/// The error of a create refused for a local build or an admitted copy:
/// `NoMemory` when there was no memory for its capability table (ENOMEM),
/// else `ProcessCreation`, as each was before.
pub(super) fn unmade(why: Refused) -> SpawnError {
    match why {
        Refused::NoMemory => SpawnError::NoMemory,
        _ => SpawnError::ProcessCreation,
    }
}

/// Refuse, `Killed`, the child `pid` of `parent`, the parent it entered
/// the table under, once that parent is ended or gone, or the child is no
/// longer its own. Read from the child, a finalize of the parent could
/// already have given it to pid 1, which is live. A child of the kernel,
/// parent 0, goes on. The lock of the parent is let go before any later
/// step takes the state lock of the child.
pub(super) fn live(pid: u32, parent: u32) -> Result<(), SpawnError> {
    if parent == 0 {
        return Ok(());
    }
    let record = PROCESS_TABLE.find_by_pid(parent).ok_or(SpawnError::Killed)?;
    let ended = {
        let state = record.state.lock();
        matches!(*state, ProcessState::Zombie(_) | ProcessState::Terminated(_))
    };
    let child = PROCESS_TABLE.find_by_pid(pid).ok_or(SpawnError::Killed)?;
    if ended || child.parent_pid() != parent {
        return Err(SpawnError::Killed);
    }
    Ok(())
}
