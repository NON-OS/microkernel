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

//! The port of the ACPI owner writes, held to the PIO broker reset rule
//! (NKA-2026-085). The ACPI path judged a write by its own rules, which name
//! no i8042 port, so with port 0x64 granted as an AML region its owner could
//! write 0xFE or 0xD1 and reset the processor with no ZeroState wipe.

use super::reset_rule::resets_machine;

const ACPI: &str = include_str!("../../../../src/hardware/broker/acpi/port_access.rs");
const ERRNO: &str = include_str!("../../../../src/syscall/microkernel/acpi/errno.rs");

#[test]
fn the_audits_writes_through_an_aml_region_are_reset_commands() {
    for (port, width, value) in [(0x64u16, 1u8, 0xFEu32), (0x64, 1, 0xD1), (0x64, 2, 0xFE), (0x62, 4, 0xD1 << 16)] {
        assert!(resets_machine(port, width, value), "{port:#x}/{width} {value:#x}");
    }
}

#[test]
fn the_acpi_port_write_asks_the_rule_before_it_writes() {
    let body = &ACPI[ACPI.find("pub fn port_write(").expect("port_write")..];
    let ask = body.find("crate::hardware::broker::pio::resets_machine(p, width, value)").expect("the rule");
    let out = body.find("outb(p, value as u8)").expect("the write");
    assert!(ask < out);
    assert!(body[ask..out].contains("return Err(RegionError::ResetsMachine);"));
    assert!(ERRNO.contains("| RegionError::ResetsMachine => ERRNO_ACCES,"));
}
