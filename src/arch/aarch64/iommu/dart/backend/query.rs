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

//! What the DART set answers about itself (set.rs).

use crate::memory::iommu::{DeviceAddress, IommuCapabilities, IommuVendor};

use super::super::geometry::PAGE;
use super::super::left::Left;
use super::super::set::MAX_DOMAINS;
use super::super::unit::Fault;
use super::super::was::{self, Was};
use super::state::{SET, UNTAKEN};

pub fn select_vendor() -> IommuVendor {
    match SET.lock().is_some() {
        true => IommuVendor::AppleDart,
        false => IommuVendor::Absent,
    }
}

/// Only what is in force: nothing before bring-up, then the narrowest
/// DART reach and whole 16 KiB pages. The walk is coherent, so no table
/// store needs cache maintenance (docs/apple/dart.md).
pub fn capabilities() -> IommuCapabilities {
    let Some(ias) = SET.lock().as_ref().and_then(|s| s.ias()) else {
        return IommuCapabilities::none_in_force(IommuVendor::Absent);
    };
    IommuCapabilities {
        vendor: IommuVendor::AppleDart,
        enforcing: true,
        address_width_bits: ias as u8,
        interrupt_remapping: false,
        page_sizes: PAGE,
        snoop_control: true,
        domain_count: MAX_DOMAINS as u32,
    }
}

pub fn translates(device: DeviceAddress) -> bool {
    let DeviceAddress::Dart { unit, stream } = device else { return false };
    SET.lock().as_ref().is_some_and(|s| s.translates(unit, u32::from(stream)))
}

/// True when `phandle` names a DART in service.
pub fn in_service(phandle: u32) -> bool {
    SET.lock().as_ref().is_some_and(|s| s.unit(phandle).is_some())
}

/// How many bits of device address the DART `phandle` names takes: for a
/// device behind it alone, which a narrower DART elsewhere need not hold to
/// less. None when it is not in service.
pub fn address_width(phandle: u32) -> Option<u8> {
    SET.lock().as_ref()?.width(phandle).map(|bits| bits as u8)
}

/// What firmware had stream `stream` of the DART `phandle` names doing
/// before its first reset here; None while that is not known.
pub fn was_left(phandle: u32, stream: u8) -> Option<Was> {
    was::was_left(SET.lock().as_ref(), &UNTAKEN.lock(), phandle, stream)
}

/// The fault the DART `phandle` names recorded since its reset here, read
/// once.
pub fn fault(phandle: u32) -> Option<Fault> {
    SET.lock().as_ref()?.fault(phandle)
}

/// What the DART `phandle` names does before it is taken, by reads alone.
pub fn look(phandle: u32) -> Option<Left> {
    SET.lock().as_ref()?.look(phandle)
}

/// No stream is ever put in bypass.
pub fn identity_devices() -> usize {
    0
}
