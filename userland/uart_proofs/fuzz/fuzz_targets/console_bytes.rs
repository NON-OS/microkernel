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

//! The x86_64 console, `src/arch/x86_64/console.rs` mounted whole, over a
//! UART whose every register read comes from the input: the scratch
//! register at the probe, then each line-status read in turn, the last
//! byte repeating once the input runs out, so a transmitter can stay full
//! for ever and a receiver can report data on every read. Nothing panics;
//! no byte costs more than the console's bound of line-status reads; a
//! byte goes out once, in order, only on a read that showed the
//! transmitter empty; the receive buffer is never read, no interrupt is
//! turned on and no port outside the UART's eight is touched; and with no
//! UART found no byte touches a port.

#![no_main]

mod sys {
    pub mod io {
        use std::cell::RefCell;

        pub struct Bus {
            pub answers: Vec<u8>,
            pub at: usize,
            pub reads: Vec<(u16, u8)>,
            pub writes: Vec<(u16, u8)>,
        }

        thread_local! {
            pub static BUS: RefCell<Bus> =
                const { RefCell::new(Bus { answers: Vec::new(), at: 0, reads: Vec::new(), writes: Vec::new() }) };
        }

        /// # Safety
        /// None needed: the port is a model.
        pub unsafe fn inb(port: u16) -> u8 {
            BUS.with(|b| {
                let mut b = b.borrow_mut();
                let v = match b.answers.len() {
                    0 => 0xFF,
                    n => b.answers[b.at.min(n - 1)],
                };
                b.at += 1;
                b.reads.push((port, v));
                v
            })
        }

        /// # Safety
        /// None needed: the port is a model.
        pub unsafe fn outb(port: u16, value: u8) {
            BUS.with(|b| b.borrow_mut().writes.push((port, value)))
        }
    }
}

#[path = "../../../../src/arch/x86_64/console.rs"]
mod console;

use libfuzzer_sys::fuzz_target;
use sys::io::BUS;

const PORT: u16 = 0x3F8;
const IER: u16 = PORT + 1;
const LSR: u16 = PORT + 5;
const SCRATCH: u16 = PORT + 7;
/// The console's own bound (`TX_RETRIES`), held to its source by the
/// host test `console_present.rs`.
const TX_RETRIES: usize = 10_000;
const THR_EMPTY: u8 = 0x20;
/// Bytes written per input: enough for a line, few enough that a
/// transmitter stuck for ever costs each run a bounded time.
const MOST_BYTES: usize = 8;

/// Port accesses, each its port and the byte read or written.
type Accesses = Vec<(u16, u8)>;

fn take() -> (Accesses, Accesses) {
    BUS.with(|b| {
        let mut b = b.borrow_mut();
        (core::mem::take(&mut b.reads), core::mem::take(&mut b.writes))
    })
}

fuzz_target!(|data: &[u8]| {
    let Some((&first, answers)) = data.split_first() else { return };
    BUS.with(|b| {
        let mut b = b.borrow_mut();
        b.answers = answers.to_vec();
        b.at = 0;
        b.reads.clear();
        b.writes.clear();
    });
    // The probe's answer is a static: once found, the UART stays found
    // in this process, whatever a later input's probe reads.
    let was = console::is_available();
    console::init();
    let (reads, writes) = take();
    assert_eq!(reads.first().map(|r| r.0), Some(SCRATCH), "the probe reads the scratch");
    let answered = reads[0].1 == 0x42;
    assert_eq!(console::is_available(), was || answered);
    assert!(writes.iter().filter(|w| w.0 == IER).all(|w| w.1 == 0), "an interrupt on");
    if !answered {
        assert_eq!(writes, [(SCRATCH, 0x42)], "a UART that did not answer was set up");
    }
    let line: Vec<u8> =
        (0..usize::from(first) % (MOST_BYTES + 1)).map(|i| first ^ i as u8).collect();
    let mut sent = Vec::new();
    for &byte in &line {
        console::write_byte(byte);
        let (reads, writes) = take();
        for &(p, _) in reads.iter().chain(&writes) {
            assert!((PORT..PORT + 8).contains(&p), "port {p:#x}");
        }
        if !console::is_available() {
            assert!(reads.is_empty() && writes.is_empty(), "no UART, and a port was touched");
            continue;
        }
        assert!(reads.len() <= TX_RETRIES, "{} line-status reads for one byte", reads.len());
        assert!(reads.iter().all(|r| r.0 == LSR), "a read of another register");
        match writes[..] {
            [] => {
                assert_eq!(reads.len(), TX_RETRIES, "a byte dropped before the bound");
                assert!(reads.iter().all(|r| r.1 & THR_EMPTY == 0), "dropped while empty");
            }
            [(PORT, b)] => {
                assert_eq!(b, byte, "another byte went out");
                let (last, before) = reads.split_last().expect("written without a look");
                assert!(last.1 & THR_EMPTY != 0, "written to a full transmitter");
                assert!(before.iter().all(|r| r.1 & THR_EMPTY == 0), "waited past an empty one");
                sent.push(b);
            }
            _ => panic!("writes for one byte: {writes:?}"),
        }
    }
    assert!(sent.len() <= line.len());
});
