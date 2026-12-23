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

//! The one MSI-X vector of the controller bound.

use nonos_libc::{slice::into::irq_bind_into, IrqBindOut, MK_IRQ_BIND_MSIX};

use crate::discover::Found;

pub fn bind(dev: Found, claim_epoch: u64) -> IrqBindOut {
    let mut out = IrqBindOut { grant_id: 0, vector: 0 };
    let r = irq_bind_into(dev.device_id, claim_epoch, 0, MK_IRQ_BIND_MSIX, 1, &mut out);
    if r < 0 {
        // MSI-X binding is best effort. Every wait polls its completion ring;
        // the I/O waits park on the interrupt between rounds of polling, and
        // with none bound they yield instead (nvm/park.rs), so a failed bind
        // is not fatal. Continue with a zero grant, which BrokerHandles::drop
        // unbinds harmlessly and Device::enable answers by masking INTMS.
        return IrqBindOut { grant_id: 0, vector: 0 };
    }
    out
}
