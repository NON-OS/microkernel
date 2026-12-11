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

//! aarch64 IRQ `bind`: checks the claim and epoch, hands message binds to
//! the MSI path, and binds an SPI (32..1019) that matches the device
//! published IRQ to a pending slot and the trampoline.

use crate::arch::aarch64::gic;
use crate::hardware::broker::claim;
use crate::hardware::broker::irq::types::{IrqBindError, IrqBindRequest, IrqBindResult};
use crate::hardware::broker::table;

use super::{pending_alloc, pending_find, trampoline};

// SPI range: 32..1019 inclusive. PPIs (16..31) and SGIs (0..15) are
// kernel-owned. 1020..1023 are special IAR values, never bound.
const SPI_MIN: u32 = 32;
const SPI_MAX: u32 = 1019;

pub fn bind(pid: u32, req: IrqBindRequest) -> Result<IrqBindResult, IrqBindError> {
    let claim = claim::lookup(req.device_id).ok_or(IrqBindError::NotClaimed)?;
    if claim.pid != pid {
        return Err(IrqBindError::NotClaimed);
    }
    if claim.epoch != req.claim_epoch {
        return Err(IrqBindError::StaleEpoch);
    }
    // Any flag asks for messages; their checks refuse an unknown one.
    if req.flags != 0 {
        return super::message::bind(pid, req, claim.epoch);
    }
    if req.vector_count != 0 {
        return Err(IrqBindError::BadVectorCount);
    }
    if req.irq_source < SPI_MIN || req.irq_source > SPI_MAX {
        return Err(IrqBindError::NotDeviceIrq);
    }

    // Match the request against the broker-published device IRQ: the
    // capsule never invents intids, and no published source means no bind.
    let dev = table::list()
        .into_iter()
        .find(|r| r.device_id == req.device_id)
        .ok_or(IrqBindError::UnknownDevice)?;
    if dev.irq_source == 0 {
        return Err(IrqBindError::NotDeviceIrq);
    }
    if dev.irq_source != req.irq_source {
        return Err(IrqBindError::NotDeviceIrq);
    }
    // The slot is taken before the line is touched: configure disables the
    // line to rewrite its trigger, and a second bind refused only after it
    // left the line of the first holder off for good (NKA-2026-088).
    let (e, grant_id) = pending_alloc::alloc(req.irq_source, pid, req.device_id, claim.epoch)
        .ok_or(IrqBindError::AlreadyBound)?;
    if let Err(err) = super::trigger::configure(req.irq_source) {
        pending_find::free(e);
        return Err(err);
    }

    // Capsule-scoped claim on the GIC slot. Fails closed if a kernel
    // driver already owns the line; rolls back the pending slot.
    if gic::register_irq_handler_for_capsule(req.irq_source, trampoline::handle).is_err() {
        pending_find::free(e);
        return Err(IrqBindError::PlatformError);
    }
    gic::enable_irq(req.irq_source);
    super::line_live::keep(pid, req.device_id, claim.epoch, req.irq_source, grant_id)?;
    Ok(IrqBindResult { grant_id, vector: 0, grants: 1 })
}
