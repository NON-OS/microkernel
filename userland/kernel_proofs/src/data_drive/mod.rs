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
 * A data drive is a second disk holding a package drive image, kept one per
 * role and only read. The rule of the kernel, mounted, against sectors and
 * disks built here, and the select pass held to skipping such a disk.
 */

#[cfg(test)]
#[path = "../../../../src/hardware/block_device/data_drive/floor_rule.rs"]
mod floor_rule;
#[cfg(test)]
mod floor_tests;
#[cfg(test)]
mod generation_tests;
#[path = "../../../../src/hardware/block_device/data_drive/header_rule.rs"]
pub mod header_rule;
#[cfg(test)]
mod header_tests;
#[cfg(test)]
#[path = "../../../../src/security/tpm/boot_reads/index_rule.rs"]
mod index_rule;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod linux_exec_tests;
#[path = "../../../../src/hardware/block_device/data_drive/rule.rs"]
pub mod rule;
#[cfg(test)]
mod seal_kind_tests;
#[cfg(test)]
mod serial_hint_tests;
#[cfg(test)]
#[path = "../../../../src/hardware/block_device/data_drive/serial_rule.rs"]
mod serial_rule;
#[cfg(test)]
mod serial_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod walk_tests;
