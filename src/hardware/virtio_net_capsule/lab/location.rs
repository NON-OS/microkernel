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
//! A PCI location as the lab boot line says it (driver.rs).

/// `segment:bus:device.function` in hex, as lspci writes one: 0000:00:04.0.
pub(super) fn location(seg: u16, bus: u8, dev: u8, func: u8) -> [u8; 12] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digit = |v: u32, at: u32| HEX[((v >> (4 * at)) & 0xF) as usize];
    let (s, b, d) = (u32::from(seg), u32::from(bus), u32::from(dev));
    [
        digit(s, 3),
        digit(s, 2),
        digit(s, 1),
        digit(s, 0),
        b':',
        digit(b, 1),
        digit(b, 0),
        b':',
        digit(d, 1),
        digit(d, 0),
        b'.',
        digit(u32::from(func), 0),
    ]
}
