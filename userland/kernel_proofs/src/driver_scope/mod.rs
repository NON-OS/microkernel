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

//! K6f: which devices each driver may claim, the kernel
//! table run on the host. Before K6f any Driver capsule claimed any device.

#[path = "../../../../src/hardware/broker/scope.rs"]
mod scope;

#[cfg(test)]
mod blk_instances;
mod claims_nothing;
mod display_rows;
mod edges;
mod host_rows;
mod hostile;
#[cfg(test)]
#[path = "../../../../src/hardware/virtio_blk_capsule/instances.rs"]
mod instances;
mod lab_pins;
#[cfg(test)]
mod nic_rows;
mod ranges;
mod spawned;
mod virt_rows;
#[cfg(test)]
mod wifi_rows;
#[cfg(test)]
mod wifi_rows_8852;
