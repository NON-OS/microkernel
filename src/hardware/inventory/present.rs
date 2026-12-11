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

//! Whether the machine has a device of one family, and how many, from the
//! broker list.

use super::classify_device::classify_device;
use super::family::HardwareFamily;
use crate::hardware::broker::list;

/// A driver capsule for hardware that is not there costs a spawn, an
/// attestation and, for some, a setup loop that never finds its device, so
/// init asks this before starting one.
pub fn present(family: HardwareFamily) -> bool {
    list().iter().any(|rec| classify_device(rec) == family)
}

/// How many devices of `family` the broker lists: a driver that runs one
/// instance per function (virtio-blk) starts this many.
pub fn count(family: HardwareFamily) -> usize {
    list().iter().filter(|rec| classify_device(rec) == family).count()
}
