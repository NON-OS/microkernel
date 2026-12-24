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

//! Which rows may be the boot disk (identify.rs), and so which the pass of
//! the toolchain list asks (boot_pass.rs), pure, so `kernel_proofs` holds
//! it.

/// Whether a row is asked: a stick only when the loader came through USB,
/// and any other disk only when it did not. The disk the loader came from
/// is of the kind it came through, so a stick that carries a copy of the
/// boot partition GUID on a boot from an internal disk is never asked,
/// and neither is an internal copy on a stick boot.
pub(super) fn asks(usb_row: bool, from_usb: bool) -> bool {
    usb_row == from_usb
}
