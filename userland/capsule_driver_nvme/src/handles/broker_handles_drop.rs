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

//! The broker handles given back when the driver ends, the release last.

use nonos_libc::{mk_device_release, mk_irq_unbind, mk_mmio_unmap};

use super::broker_handles::BrokerHandles;
use super::release::stop_bus_master;

/// The release goes last: it clears Bus Master and reads it back before it
/// drains the device's DMA frames, so nothing the controller still has in
/// flight lands in a freed frame. The driver's own clear ahead of it is
/// defence in depth, in effect once the kernel's K6 is (stop_bus_master).
impl Drop for BrokerHandles {
    fn drop(&mut self) {
        stop_bus_master(self.device_id, self.claim_epoch);
        let _ = mk_irq_unbind(self.irq_grant_id);
        let _ = mk_mmio_unmap(self.mmio_grant_id);
        let _ = mk_device_release(self.device_id);
    }
}
