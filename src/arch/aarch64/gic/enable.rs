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

//! Enabling and disabling an SGI, PPI or SPI on whichever GIC is in service,
//! and moving an SGI or PPI to Group 0 so a GICv3 delivers it as an FIQ.

use super::device::Gic;
use super::distributor::GicDistributor;
use super::intid::LINES;
use super::state::{dist_base, version};
use super::version::GicVersion;

/// Enable `irq`. An SGI or PPI is enabled for the calling CPU only. An LPI
/// is not a line: its enable bit is in the configuration table the ITS
/// driver keeps, and a distributor register past the SPIs is not its.
pub fn enable_irq(irq: u32) {
    if irq >= LINES {
        return;
    }
    match version() {
        Some(GicVersion::V3) => Gic::new(dist_base()).enable_irq(irq),
        Some(GicVersion::V2) => GicDistributor::new(dist_base()).enable_irq(irq),
        None => {}
    }
}

/// Move SGI or PPI `irq` to Group 0 on this CPU redistributor and signal
/// Group 0 here, so a GICv3 delivers it as an FIQ. False, with nothing
/// changed, on a GICv2, for an SPI, or on a GIC with two security states,
/// where Group 0 belongs to the secure world.
pub fn move_to_group0_here(irq: u32) -> bool {
    if irq >= 32 || version() != Some(GicVersion::V3) {
        return false;
    }
    if !GicDistributor::new(dist_base()).single_security_state() {
        return false;
    }
    let Some(frame) = super::frames::this_cpu() else {
        return false;
    };
    super::icc::enable_group0();
    frame.set_group0(irq);
    true
}

pub fn disable_irq(irq: u32) {
    if irq >= LINES {
        return;
    }
    match version() {
        Some(GicVersion::V3) => Gic::new(dist_base()).disable_irq(irq),
        Some(GicVersion::V2) => GicDistributor::new(dist_base()).disable_irq(irq),
        None => {}
    }
}
