// NONOS Operating System (AGPL-3.0-or-later)
//! Waking the SMC under any mailbox contents: the probe never panics and
//! ends by the deadline; every buffer it keeps is one the SMC named an
//! address for; and an answer is taken only after the endpoint start and
//! INITIALIZE were posted.

#![no_main]

use std::cell::{Cell, RefCell};

use apple_proofs::apple::asc_mailbox::*;
use apple_proofs::apple::smc_probe::probe;
use apple_proofs::apple::smc_sram::KEPT;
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

fuzz_target!(|data: &[u8]| {
    let regs = Scripted { data: RefCell::new(data), posted: Cell::new(0) };
    if let Ok(p) = probe(&regs, || regs.data.borrow().is_empty()) {
        assert!(p.buffers.count <= KEPT);
        assert!(
            p.buffers.named[..p.buffers.count].iter().all(|n| n.at != 0),
            "a buffer with no address kept"
        );
        assert!(regs.posted.get() >= 2, "an answer before the start and INITIALIZE were posted");
    }
});
