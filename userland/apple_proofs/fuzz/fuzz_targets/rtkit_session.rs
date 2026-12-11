// NONOS Operating System (AGPL-3.0-or-later)
//! One coprocessor session over a mailbox whose FIFOs say anything and a
//! coprocessor that sends any words: it never panics; each of RTKit
//! endpoints is given a buffer at most once, and only at an address the
//! reply can carry; an application message is handed up only while the
//! session runs; and once a poll fails, every later poll says `Stopped`
//! and nothing more is posted.

#![no_main]

use std::cell::{Cell, RefCell};

use apple_proofs::apple::asc_mailbox::*;
use apple_proofs::apple::rtkit_session::{Buffers, Event, Session, SessionError};
use libfuzzer_sys::fuzz_target;

struct Scripted<'a> {
    data: RefCell<&'a [u8]>,
    posted: Cell<u32>,
}

impl Scripted<'_> {
    fn take(&self, n: usize) -> u64 {
        let mut d = self.data.borrow_mut();
        let mut v = [0u8; 8];
        let k = n.min(d.len());
        v[..k].copy_from_slice(&d[..k]);
        *d = &d[k..];
        u64::from_le_bytes(v)
    }
}

impl AscRegs for &Scripted<'_> {
    /// FULL and EMPTY as the low two bits of the next byte say.
    fn read32(&self, _: AscReg) -> u32 {
        (self.take(1) as u32 & 3) << 16
    }
    fn read64(&self, r: AscReg) -> u64 {
        if r == I2A_RECV1 {
            self.take(1)
        } else {
            self.take(8)
        }
    }
    fn write64(&self, r: AscReg, _: u64) {
        if r == A2I_SEND1 {
            self.posted.set(self.posted.get() + 1);
        }
    }
    fn barrier(&self) {}
}

struct Given(Vec<u8>, u8);

impl Buffers for Given {
    fn give(&mut self, endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        assert!(!self.0.contains(&endpoint), "endpoint {endpoint} given twice");
        self.0.push(endpoint);
        let _ = bytes;
        (self.1 & 1 == 0).then(|| at.unwrap_or(0x10_0000))
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&knob, rest)) = data.split_first() else { return };
    let regs = Scripted { data: RefCell::new(rest), posted: Cell::new(0) };
    let mut s = Session::wake(&regs);
    let mut b = Given(Vec::new(), knob);
    let mut stopped = false;
    for _ in 0..256 {
        if regs.data.borrow().is_empty() {
            break;
        }
        let posted = regs.posted.get();
        let was_running = s.running();
        let r = s.poll(&mut b);
        if stopped {
            assert_eq!(r, Err(SessionError::Stopped));
            assert_eq!(regs.posted.get(), posted, "posted after a stop");
            continue;
        }
        match r {
            Ok(Event::App(m)) => assert!(was_running && m.endpoint >= 0x20),
            Ok(_) => {}
            Err(_) => stopped = true,
        }
    }
});
