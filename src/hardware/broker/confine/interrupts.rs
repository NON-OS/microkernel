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

//! On x86 a device that is not behind interrupt remapping can write a
//! compatibility format message, any vector or NMI, INIT or SMI to any
//! CPU, whether or not it is ever bound: its claim is refused, unless the
//! AMD-Vi unit stops every message of each requester id the claim carries
//! (amd_vi/intr_stopped.rs).

use super::refuse::Refused;
use super::say::say;
use crate::memory::iommu::DeviceAddress;

/// `requesters`: the function, its isolation group and its aliases, the
/// very set join.rs attaches (gates.rs).
pub(super) fn admit(requesters: &[DeviceAddress]) -> Result<(), Refused> {
    use super::open::interrupts_confined;
    use crate::memory::iommu::dev_unconfined::PRODUCTION;
    use crate::memory::iommu::dev_unremapped::OPT_IN;
    if !cfg!(target_arch = "x86_64") {
        return Ok(());
    }
    let remapping = crate::memory::iommu::capabilities().interrupt_remapping;
    if remapping {
        return Ok(());
    }
    let posture = crate::memory::iommu::no_iommu::holds();
    if interrupts_confined(remapping, OPT_IN, PRODUCTION, false) {
        say(b"interrupts not remapped, under nonos-dev-unremapped-interrupts");
        return Ok(());
    }
    if interrupts_confined(remapping, false, PRODUCTION, posture) {
        say(b"interrupts not remapped, under the no-IOMMU posture");
        return Ok(());
    }
    at_unit(requesters)
}

/// The AMD-Vi units in service, remapping nothing, asked of every id.
#[cfg(all(target_arch = "x86_64", feature = "nonos-iommu-amdvi"))]
fn at_unit(requesters: &[DeviceAddress]) -> Result<(), Refused> {
    extern crate alloc;
    use crate::arch::x86_64::iommu::amd_vi::intr_stopped::{hold, AtUnit};
    let mut ids = alloc::vec::Vec::with_capacity(requesters.len());
    for r in requesters {
        match (r.segment(), r.rid()) {
            (Some(0), Some(rid)) => ids.push(rid),
            _ => {
                say(b"refused: interrupts of a requester off segment 0, no entry to read");
                return Err(Refused);
            }
        }
    }
    let (words, at): (&[u8], _) = match hold(&ids) {
        AtUnit::Stopped => {
            say(b"interrupts stopped at the unit: none remapped, the driver polls or takes its line");
            return Ok(());
        }
        AtUnit::Passes(at) => (b" pass the unit", at),
        AtUnit::Unread(at) => (b" unread at the unit", at),
        AtUnit::Elsewhere => {
            say(b"refused: interrupts not remapped");
            return Err(Refused);
        }
    };
    let mut line = alloc::vec::Vec::from(&b"refused: interrupts of "[..]);
    line.extend_from_slice(&at);
    line.extend_from_slice(words);
    say(&line);
    Err(Refused)
}

#[cfg(not(all(target_arch = "x86_64", feature = "nonos-iommu-amdvi")))]
fn at_unit(_requesters: &[DeviceAddress]) -> Result<(), Refused> {
    say(b"refused: interrupts not remapped");
    Err(Refused)
}
