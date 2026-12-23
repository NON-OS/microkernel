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

//! The controller interrupt bound when it can be; the driver polls each
//! command and works without it.

use nonos_libc::{slice::into::irq_bind_into, IrqBindOut};

use crate::discover::Found;

/// Bind the controller interrupt. Best-effort: the driver polls each command
/// completion and never waits on the interrupt, so a controller whose legacy
/// line reads 0xFF on real UEFI, or whose bind otherwise fails, still works
/// over polling. A zero grant means no interrupt was bound.
pub fn bind(dev: Found, claim_epoch: u64) -> IrqBindOut {
    let mut out = IrqBindOut { grant_id: 0, vector: 0 };
    if irq_bind_into(dev.device_id, claim_epoch, dev.irq_line as u32, 0, 0, &mut out) < 0 {
        return IrqBindOut { grant_id: 0, vector: 0 };
    }
    out
}
