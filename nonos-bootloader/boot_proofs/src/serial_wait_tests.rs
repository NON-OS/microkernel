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

//! The wait for COM1 (src/arch/x86_64/cpu/transmit.rs): a busy port is
//! waited for, a stuck one costs its bound once and not for every byte.

#[path = "../../src/arch/x86_64/cpu/transmit.rs"]
mod transmit;

use transmit::{Transmitter, TRIES};

/// How often `port` is asked for one byte, when it is empty from the ask
/// numbered `at` on.
fn asks(port: &Transmitter, at: u32) -> u32 {
    let mut n = 0;
    port.wait(|| {
        n += 1;
        n >= at
    });
    n
}

#[test]
fn a_port_that_sends_is_waited_for() {
    let port = Transmitter::new();
    for at in [1, 2, 900, TRIES] {
        assert_eq!(asks(&port, at), at);
    }
}

#[test]
fn a_stuck_port_costs_its_bound_once() {
    let port = Transmitter::new();
    let total: u32 = (0..2000).map(|_| asks(&port, u32::MAX)).sum();
    assert_eq!(total, TRIES + 1999, "a screen of 2000 bytes");
    assert_eq!(asks(&port, 1), 1);
    assert_eq!(asks(&port, 500), 500, "it sends again, so it is waited for");
}
