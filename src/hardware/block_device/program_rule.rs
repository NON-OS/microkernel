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
//! Which disk group a program of the inventory stands for: a group is named
//! for the service its driver registers (driver.ahci0, driver.virtio_blk1),
//! the inventory for the program it runs (driver_ahci, driver_virtio_blk).
//! Pure, so `kernel_proofs` holds it.

/// Whether `service` is an instance of `program`: its name with the
/// instance number cut off and the dot as an underscore.
pub(super) fn same_program(service: &str, program: &str) -> bool {
    let base = service.trim_end_matches(|c: char| c.is_ascii_digit());
    base.len() == program.len()
        && base.bytes().zip(program.bytes()).all(|(a, b)| a == b || (a == b'.' && b == b'_'))
        && base.len() < service.len()
}
