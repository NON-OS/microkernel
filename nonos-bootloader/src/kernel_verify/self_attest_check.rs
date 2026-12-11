// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use nonos_boot_measure::gate::kernel_membership;

pub(crate) use nonos_boot_measure::gate::{BOOT_EPOCH, DEPTH};

#[must_use = "the boot chain must halt if the kernel does not self-attest"]
pub fn attests_under(root: &[u8; 32], kernel_bytes: &[u8], trailer: &[u8]) -> bool {
    kernel_membership(root, blake3::hash(kernel_bytes).as_bytes(), trailer).is_ok()
}
