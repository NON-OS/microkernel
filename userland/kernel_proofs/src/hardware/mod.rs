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

/*
 * The kernel's hardware types the proofs need, by path, and the broker's
 * class table.
 */

pub mod ahci_capsule;
pub mod block_device;
pub mod broker;
pub mod nvme_capsule;
#[path = "../../../../src/hardware/inventory/platform_ps2.rs"]
pub mod platform_ps2;
#[path = "../../../../src/hardware/inventory/platform_sd.rs"]
pub mod platform_sd;
pub mod usb_msc_capsule;
