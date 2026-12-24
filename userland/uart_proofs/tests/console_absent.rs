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

//! The x86_64 console on a machine with no UART at 0x3F8: the probe finds
//! nothing, and no byte written after it touches a port, so a board without
//! a serial port spends nothing on its console. A process of its own: the
//! probe's answer is a static the console never takes back.

mod model;

mod sys {
    pub use super::model::io;
}

#[path = "../../../src/arch/x86_64/console.rs"]
mod console;

#[test]
fn no_uart_is_found_and_no_byte_touches_a_port() {
    model::set(false, false, false);
    console::init();
    assert!(!console::is_available());
    model::with(|u| {
        assert_eq!(u.writes, [(model::SCRATCH, 0x42)], "only the scratch pattern is written");
        assert_eq!(u.reads, [model::SCRATCH], "only the scratch is read back");
        assert!(!u.writes.iter().any(|w| w.0 == model::IER), "an interrupt was set up");
    });
    model::clear_log();
    for b in 0..=255u8 {
        console::write_byte(b);
    }
    model::with(|u| assert!(u.reads.is_empty() && u.writes.is_empty(), "a byte reached a port"));
}
