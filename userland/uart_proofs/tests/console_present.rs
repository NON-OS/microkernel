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

//! The x86_64 console on a UART that answers its probe: the receive
//! interrupt is left off and the receive buffer is never read, so a line
//! flooded with bytes raises nothing and fills no buffer of the kernel's;
//! and a transmitter that never empties costs each byte a bounded number
//! of line-status reads, then the byte is dropped, and output resumes once
//! the transmitter empties.

use std::sync::Mutex;

mod model;

mod sys {
    pub use super::model::io;
}

#[path = "../../../src/arch/x86_64/console.rs"]
mod console;

/// The console's own bound, read from its source so the two cannot part.
const TX_RETRIES: usize = 10_000;

/// The probe's answer is one static for every test thread.
static ONE: Mutex<()> = Mutex::new(());

fn present(thr_empty: bool, rx_flood: bool) -> std::sync::MutexGuard<'static, ()> {
    let held = ONE.lock().unwrap_or_else(|e| e.into_inner());
    model::set(true, thr_empty, rx_flood);
    console::init();
    assert!(console::is_available());
    model::clear_log();
    held
}

#[test]
fn the_bound_is_the_consoles_own() {
    let src = include_str!("../../../src/arch/x86_64/console.rs");
    assert!(src.contains("const TX_RETRIES: u32 = 10_000;"));
}

#[test]
fn the_probe_leaves_every_interrupt_off() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    model::set(true, true, true);
    console::init();
    model::with(|u| {
        let ier: Vec<u8> = u.writes.iter().filter(|w| w.0 == model::IER).map(|w| w.1).collect();
        assert!(!ier.is_empty() && ier.iter().all(|&v| v == 0), "IER written {ier:?}");
    });
}

#[test]
fn a_flooded_receiver_is_never_read_and_every_byte_goes_out() {
    let _one = present(true, true);
    let line: Vec<u8> = (0..4096u32).map(|i| (i * 7) as u8).collect();
    line.iter().for_each(|&b| console::write_byte(b));
    model::with(|u| {
        let sent: Vec<u8> = u.writes.iter().filter(|w| w.0 == model::PORT).map(|w| w.1).collect();
        assert_eq!(sent, line, "the bytes on the wire");
        assert!(!u.reads.contains(&model::PORT), "the receive buffer was read");
        assert_eq!(u.reads.len(), line.len(), "one line-status read a byte");
    });
}

#[test]
fn a_transmitter_that_never_empties_costs_a_byte_a_bounded_wait() {
    let _one = present(false, false);
    console::write_byte(b'x');
    model::with(|u| {
        assert!(u.writes.is_empty(), "the byte was written to a full transmitter");
        assert!(u.reads.iter().all(|&p| p == model::LSR));
        assert_eq!(u.reads.len(), TX_RETRIES, "line-status reads for one byte");
    });
    model::clear_log();
    model::with(|u| u.thr_empty = true);
    console::write_byte(b'y');
    model::with(|u| assert_eq!(u.writes, [(model::PORT, b'y')], "output did not resume"));
}
