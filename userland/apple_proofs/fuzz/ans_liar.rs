// NONOS Operating System (AGPL-3.0-or-later)
//! The model machine of the tests with a device that lies when the input says
//! so: completions of any content, a controller that reads as gone or failed,
//! a TCB that stays, SART registers and mailbox words that read as anything.

use std::cell::Cell;

use apple_proofs::apple::aic::Regs;
use apple_proofs::apple::ans_regs::{AnsPort, AnsReg};
use apple_proofs::apple::asc_mailbox::{AscReg, AscRegs};

use crate::ans_model::{Dev, Machine};

/// The machine, and the bytes that say when its device lies and how.
#[derive(Clone, Copy)]
pub struct Liar<'a> {
    dev: Dev<'a>,
    lies: &'a Cell<&'a [u8]>,
    /// The kernel was told what the model never says, and may answer it.
    lost: &'a Cell<bool>,
    /// A lie was told in bytes read from the disk.
    spoiled: &'a Cell<bool>,
}

impl<'a> Liar<'a> {
    pub fn new(
        m: &'a Machine,
        lies: &'a Cell<&'a [u8]>,
        lost: &'a Cell<bool>,
        spoiled: &'a Cell<bool>,
    ) -> Self {
        Liar { dev: Dev(m), lies, lost, spoiled }
    }

    fn lie(&self) -> Option<u64> {
        let (&first, rest) = self.lies.get().split_first()?;
        self.lies.set(rest);
        if first < 0xe0 {
            return None;
        }
        let (v, rest) = rest.split_first_chunk::<8>()?;
        self.lies.set(rest);
        Some(u64::from_le_bytes(*v))
    }
}

impl AnsPort for Liar<'_> {
    fn read32(&self, r: AnsReg) -> u32 {
        let truth = AnsPort::read32(&self.dev, r);
        match (r.offset(), self.lie()) {
            (_, None) => truth,
            // Gone, or failed; never ready before it is.
            (0x1c, Some(v)) if v & 1 == 0 => truth | 2,
            (0x28120, Some(v)) => v as u32,
            (_, Some(_)) => u32::MAX,
        }
    }
    fn write32(&self, r: AnsReg, value: u32) {
        self.dev.write32(r, value)
    }
    fn read64(&self, r: AnsReg) -> u64 {
        self.lie().unwrap_or_else(|| AnsPort::read64(&self.dev, r))
    }
    fn write64(&self, r: AnsReg, value: u64) {
        AnsPort::write64(&self.dev, r, value)
    }
    fn cpu_control(&self) -> u32 {
        self.dev.cpu_control()
    }
    fn set_cpu_control(&self, value: u32) {
        self.dev.set_cpu_control(value)
    }
    fn reset(&self, held: bool) -> bool {
        self.dev.reset(held)
    }
    fn store(&self, pa: u64, bytes: &[u8]) {
        self.dev.store(pa, bytes)
    }
    fn load(&self, pa: u64, bytes: &mut [u8]) {
        self.dev.load(pa, bytes);
        if let Some(v) = self.lie() {
            let at = v as usize % bytes.len();
            bytes[at] ^= (v >> 32) as u8;
            self.spoiled.set(self.spoiled.get() || bytes.len() >= 512);
        }
    }
    fn load16(&self, pa: u64) -> u16 {
        self.dev.load16(pa) ^ self.lie().map_or(0, |v| v as u16)
    }
    fn publish(&self) {
        self.dev.publish()
    }
    fn acquire(&self) {
        self.dev.acquire()
    }
}

impl AscRegs for Liar<'_> {
    fn read32(&self, r: AscReg) -> u32 {
        AscRegs::read32(&self.dev, r)
    }
    fn read64(&self, r: AscReg) -> u64 {
        let truth = AscRegs::read64(&self.dev, r);
        self.lie().map_or(truth, |v| {
            self.lost.set(true);
            // Often a word of RTKit, of an endpoint there is.
            if v & 1 == 0 {
                v >> 1
            } else {
                v % 9
            }
        })
    }
    fn write64(&self, r: AscReg, value: u64) {
        if !self.lost.get() {
            AscRegs::write64(&self.dev, r, value)
        }
    }
    fn barrier(&self) {}
}

impl Regs for Liar<'_> {
    fn read(&self, offset: u32) -> u32 {
        self.lie().map_or_else(|| Regs::read(&self.dev, offset), |v| v as u32)
    }
    fn write(&self, offset: u32, value: u32) {
        Regs::write(&self.dev, offset, value)
    }
}
