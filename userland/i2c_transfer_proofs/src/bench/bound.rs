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

//! The bench's controller, brought up by the shipping bring-up as
//! bring_up_one.rs brings one up once claimed and mapped, and bound the way
//! setup binds one after a successful probe.

use core::cell::Cell;

use super::controller::{controller, LPSS_PHYS};
use crate::discover::Found;
use crate::driver::Driver;
use crate::regs::Regs;
use crate::setup::brought_up::brought_up;
use crate::transaction::{BusState, Reach, Seats};

/// Run the shipping bring-up against the attached core and bind the result
/// to `bound_addr`, the one address a client may then reach; zero means
/// setup bound no declared device and nothing is in reach.
pub fn driver(clock_hz: u32, bound_addr: u8) -> Result<Driver, &'static str> {
    driver_at(0, clock_hz, bound_addr)
}

/// The same, run against the core attached at the window `base`.
pub fn driver_at(base: u64, clock_hz: u32, bound_addr: u8) -> Result<Driver, &'static str> {
    driver_of(base, &Found { clock_hz, ..controller() }, bound_addr)
}

/// The same for the controller `dev` as discovery listed it, a platform
/// (ACPI) one among them, run against the core attached at `base`.
pub fn driver_of(base: u64, dev: &Found, bound_addr: u8) -> Result<Driver, &'static str> {
    let regs = Regs::new(base, 0x1000);
    // Claimed, the controller's own record shows where its window is.
    let claimed = |_| Some(LPSS_PHYS);
    let (setup, init) = brought_up(dev, claimed, regs, false)?;
    Ok(Driver {
        device_id: dev.device_id,
        pci_device: dev.pci_device,
        claim_epoch: 1,
        mmio_grant: 2,
        setup,
        family: dev.family,
        comp_type: init.comp_type,
        comp_param: init.comp_param,
        tx_depth: init.tx_depth,
        rx_depth: init.rx_depth,
        enabled: init.enabled,
        status: init.status,
        bound_by_probe: bound_addr != 0,
        bound_addr,
        bound_desc_reg: if bound_addr != 0 { 0x0001 } else { 0 },
        bound_pin: 0,
        bound_info: 0,
        reach: Cell::new(Reach::declared([(bound_addr, 0x0001)])),
        fallback: Reach::declared([(bound_addr, 0x0001)]),
        refused: Cell::new(Reach::default()),
        seats: Cell::new(Seats::default()),
        bus: Cell::new(BusState::Ready),
        doorbell: None,
        declared_none: false,
        regs,
    })
}
