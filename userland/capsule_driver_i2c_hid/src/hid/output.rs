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

//! An output report written to the device's output register, the one its
//! HID descriptor names: the register, then the two-byte length that counts
//! itself, then the report (HID over I2C v1.0 section 6.3, as recalled,
//! unverified). Nothing is written where the descriptor names none.

use nonos_hid_decode::report::LEDS_REPORT_MAX;

use crate::i2c_client::write_read;

/// The descriptor's wOutputRegister.
fn output_register(desc: &[u8; 30]) -> u16 {
    u16::from_le_bytes([desc[12], desc[13]])
}

/// Write `report` to the output register; whether the bus took it.
pub fn write_output(port: u32, addr: u8, desc: &[u8; 30], report: &[u8]) -> bool {
    let reg = output_register(desc);
    if reg == 0 || report.len() > LEDS_REPORT_MAX {
        return false;
    }
    let mut tx = [0u8; 4 + LEDS_REPORT_MAX];
    tx[0..2].copy_from_slice(&reg.to_le_bytes());
    tx[2..4].copy_from_slice(&(2 + report.len() as u16).to_le_bytes());
    tx[4..4 + report.len()].copy_from_slice(report);
    write_read(port, addr, &tx[..4 + report.len()], &mut []).is_some()
}
