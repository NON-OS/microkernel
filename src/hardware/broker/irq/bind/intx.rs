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

//! x86 `bind_intx`: validates an INTx request against the pin of the device and
//! line, resolves the GSI, takes a broker vector and opens the IOAPIC route
//! for the claimed device.

use super::super::grant::{IrqGrant, IrqGrantKind};
use super::super::types::{IrqBindError, IrqBindRequest, IrqBindResult};
use super::super::validate::validate_intx_request;
use super::super::{records, slots};
use super::intx_line::{intx_refusal, line_free};
use super::intx_open::open_intx;
use super::intx_say::say_route;
use super::sentinels::NO_IRTE;
use crate::arch::interrupt::broker::vector_of;
use crate::arch::interrupt::ioapic;
use crate::hardware::broker::{pio, table};

pub(super) fn bind_intx(
    pid: u32,
    req: IrqBindRequest,
    epoch: u64,
) -> Result<IrqBindResult, IrqBindError> {
    let device = table::list()
        .into_iter()
        .find(|r| r.device_id == req.device_id)
        .ok_or(IrqBindError::UnknownDevice)?;
    let (pin, line) = pio::intx_view(&device, req.irq_source);
    validate_intx_request(&req, pin, line)?;
    // The driver names an ISA IRQ; the IOAPIC is programmed by GSI, the MADT
    // override resolved once, so ack and unmask hit the same entry.
    let gsi = ioapic::gsi_for_irq(req.irq_source);
    line_free(gsi, req.device_id)?;

    let slot = slots::try_alloc_slot().ok_or(IrqBindError::NoVector)?;
    let vector = vector_of(slot).ok_or(IrqBindError::NoVector)?;
    let dest_apic_id = crate::arch::interrupt_controller::local_id();
    let mode = super::intx_mode::described(&device);
    let (rte, irte) = match ioapic::program_route_external(gsi, vector, dest_apic_id, mode) {
        Ok((rte, irte)) => (rte, irte.unwrap_or(NO_IRTE)),
        Err(e) => {
            slots::free_slot(slot);
            return Err(intx_refusal(e));
        }
    };
    let _ = ioapic::mask(gsi, true);
    open_intx(req.device_id);
    say_route(req.device_id, gsi, &rte);
    let grant_id = records::allocate_id();
    // Active before the record is seen: a drain finding it comes after.
    slots::activate(slot, grant_id, gsi);
    super::enter::enter(&[IrqGrant {
        grant_id,
        pid,
        device_id: req.device_id,
        claim_epoch: epoch,
        irq_source: gsi,
        vector,
        flags: req.flags,
        kind: IrqGrantKind::Intx,
        device_vector: 0,
        irte,
    }])?;

    Ok(IrqBindResult { grant_id, vector, grants: 1 })
}
