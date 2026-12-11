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

//! aarch64 IRQ `poll`: returns the grant pending sequence and overflow
//! counts to its holder, wait-free.

use core::sync::atomic::Ordering;

use crate::hardware::broker::irq::types::{IrqError, IrqPollResult};

use super::pending_find;

// Owner-scoped read of (seq, overflow). The trampoline writes; this
// path only reads, so polling is wait-free.
pub fn poll(pid: u32, grant_id: u64) -> Result<IrqPollResult, IrqError> {
    let e = pending_find::find_by_grant(grant_id).ok_or(IrqError::UnknownGrant)?;
    if e.pid.load(Ordering::Acquire) != pid {
        return Err(IrqError::NotHolder);
    }
    Ok(IrqPollResult {
        seq: e.pending.load(Ordering::Acquire),
        overflow: e.overflow.load(Ordering::Acquire),
    })
}
