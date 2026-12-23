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

//! Which rows the pass of the toolchain list asks
//! (src/hardware/block_device/boot_rule.rs): a stick holding a copy of the
//! boot partition GUID is never asked on a boot from an internal disk.

use super::boot_rule::asks;

#[test]
fn a_stick_is_asked_only_on_a_stick_boot() {
    assert!(!asks(true, false), "a stick kept on a boot from an internal disk");
    assert!(asks(true, true));
}

#[test]
fn an_internal_disk_is_asked_only_when_the_loader_did_not_come_through_usb() {
    assert!(asks(false, false));
    assert!(!asks(false, true), "an internal copy kept on a stick boot");
}
