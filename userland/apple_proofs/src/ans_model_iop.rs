// NONOS Operating System (AGPL-3.0-or-later)
//! The coprocessor of the model ANS (ans_model.rs), answering RTKit messages
//! over its mailbox, and its SART in the version 3 layout. It asks for a
//! crash log and a syslog buffer, and panics on one its SART does not allow.

use crate::ans_model::{Break, Dev, Machine};
use crate::apple::aic::Regs;
use crate::apple::asc_mailbox::{AscReg, AscRegs};

fn mgmt(kind: u64, low: u64) -> (u64, u64) {
    ((kind << 52) | low, 0)
}

fn request(endpoint: u64, pages: u64, at: u64) -> (u64, u64) {
    ((1 << 52) | (pages << 44) | at, endpoint)
}

impl Machine {
    /// Whether an entry of the SART lets `[pa, pa + len)` through.
    pub fn sart_lets(&self, pa: u64, len: u64) -> bool {
        self.sart_live().iter().any(|&(a, n)| a <= pa && pa + len <= a + n)
    }

    pub fn sart_live(&self) -> Vec<(u64, u64)> {
        let s = self.sart.borrow();
        let r = |at: u32| s.get(&at).copied().unwrap_or(0);
        (0..16)
            .filter(|i| r(4 * i) != 0)
            .map(|i| (u64::from(r(0x40 + 4 * i)) << 12, u64::from(r(0x80 + 4 * i)) << 12))
            .collect()
    }

    /// The coprocessor crashes: its crash log asks for a buffer again.
    pub fn crash(&self) {
        self.to_ap.borrow_mut().push_back(request(1, 1, 0));
    }

    fn hear(&self, payload: u64, endpoint: u64) {
        let (kind, low) = (payload >> 52 & 0xff, payload & 0xffff);
        let mut say = self.to_ap.borrow_mut();
        match (endpoint, kind, low) {
            (0, 6, 0x220) if self.is(Break::NoHello) => {}
            (0, 6, 0x220) => say.push_back(mgmt(1, 12 << 16 | 11)),
            (0, 2, _) => say.push_back(mgmt(8, 1 << 51 | 0b111)),
            (0, 8, _) => say.push_back(mgmt(7, 0x20)),
            (0, 5, _) => {}
            (0, 0xb, 0x20) => {
                let at = if self.is(Break::OwnAddress) { 0x7000_0000 } else { 0 };
                say.push_back(request(1, 1, at));
                say.push_back(request(2, 5, 0));
                if self.is(Break::Crash) {
                    say.push_back(request(1, 1, 0));
                }
                say.push_back(mgmt(0xb, 0x20));
            }
            (0, 0xb, 0x10) if self.is(Break::CrashQuiet) => say.push_back(request(1, 1, 0)),
            (0, 0xb, 0x10) => say.push_back(mgmt(0xb, 0x10)),
            (0, 6, 1) if self.is(Break::NoSleep) => {}
            (0, 6, 1) => {
                self.asleep.set(true);
                say.push_back(mgmt(7, 1));
            }
            (1 | 2, 1, _) => {
                let (pages, at) = (payload >> 44 & 0xff, payload & ((1 << 44) - 1));
                assert!(self.sart_lets(at, pages * 4096), "a buffer outside the SART");
            }
            other => panic!("message {other:x?}"),
        }
    }
}

impl AscRegs for Dev<'_> {
    fn read32(&self, r: AscReg) -> u32 {
        match r.offset() {
            0x110 => 0,
            0x114 => u32::from(self.0.to_ap.borrow().is_empty()) << 17,
            o => panic!("mailbox read32 at {o:#x}"),
        }
    }

    fn read64(&self, r: AscReg) -> u64 {
        let mut q = self.0.to_ap.borrow_mut();
        match r.offset() {
            0x830 => q.front().unwrap().0,
            0x838 => q.pop_front().unwrap().1,
            o => panic!("mailbox read64 at {o:#x}"),
        }
    }

    fn write64(&self, r: AscReg, value: u64) {
        match r.offset() {
            0x800 => self.0.first.set(value),
            0x808 => self.0.hear(self.0.first.get(), value),
            o => panic!("mailbox write64 at {o:#x}"),
        }
    }

    fn barrier(&self) {}
}

impl Regs for Dev<'_> {
    fn read(&self, offset: u32) -> u32 {
        assert!(offset < 0xc0 && offset.is_multiple_of(4));
        self.0.sart.borrow().get(&offset).copied().unwrap_or(0)
    }

    fn write(&self, offset: u32, value: u32) {
        assert!(offset < 0xc0 && offset.is_multiple_of(4));
        let sticks = self.0.is(Break::SartSticks);
        if !sticks || offset >= 0x80 && value != 0 {
            self.0.sart.borrow_mut().insert(offset, value);
        }
    }
}
