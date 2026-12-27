// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's SMC session under any mailbox contents, after a handshake
//! or without one, and any clock: no panic; a step takes at most
//! MESSAGES_MAX messages; after INITIALIZE only reads of four bytes or less
//! are sent; RAM is never agreed to; the battery word stays in its bits; and
//! a temperature is the one the FP unit reads, or none, and no mark.

#![no_main]

use apple_proofs::apple::asc_mailbox::{
    AscReg, AscRegs, A2I_SEND0, A2I_SEND1, CONTROL_EMPTY, I2A_CONTROL, I2A_RECV0,
};
use apple_proofs::apple::smc_battery::report_word;
use apple_proofs::apple::smc_heat::{tenths_c, thermal_word};
use apple_proofs::apple::smc_keys::Key;
use apple_proofs::apple::smc_link::{Link, MESSAGES_MAX};
use apple_proofs::apple::smc_own_memory::OwnMemory;
use apple_proofs::apple::smc_value::Value;
use libfuzzer_sys::fuzz_target;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

const RAM: (u64, u64) = (0x100_0000_0000, 0x4_0000_0000);

#[derive(Default)]
struct Regs {
    to_ap: RefCell<VecDeque<(u64, u64)>>,
    taken: Cell<usize>,
    first: Cell<u64>,
    asked: Cell<bool>,
    last: Cell<u64>,
}

impl AscRegs for &Regs {
    fn read32(&self, r: AscReg) -> u32 {
        if r == I2A_CONTROL && self.to_ap.borrow().is_empty() {
            return CONTROL_EMPTY;
        }
        0
    }

    fn read64(&self, r: AscReg) -> u64 {
        let mut q = self.to_ap.borrow_mut();
        if r == I2A_RECV0 {
            return q.front().unwrap().0;
        }
        self.taken.set(self.taken.get() + 1);
        q.pop_front().unwrap().1
    }

    fn write64(&self, r: AscReg, v: u64) {
        if r == A2I_SEND0 {
            self.first.set(v);
        }
        if r != A2I_SEND1 {
            return;
        }
        let m = self.first.get();
        if v as u8 == 0x20 {
            assert!(!self.asked.get() && m as u8 == 0x17 || m as u8 == 0x10);
            assert!((m >> 16) as u8 <= 4, "{m:#x}");
            self.asked.set(true);
            self.last.set(m);
        } else if v != 0 && (m >> 52) & 0xff == 1 && v != 8 {
            let at = m & 0xfff_ffff_ffff;
            assert!(at < RAM.0 || at >= RAM.0 + RAM.1, "RAM given: {at:#x}");
        }
    }

    fn barrier(&self) {}
}

fuzz_target!(|data: &[u8]| {
    let Some((how, data)) = data.split_first() else { return };
    if let Some(b) = data.first_chunk::<4>() {
        let bits = u32::from_le_bytes(*b);
        // Any bits, and as many again within a few binades of a temperature.
        for bits in [bits, 0x3f00_0000 + bits % 0x0600_0000] {
            let c = f64::from(f32::from_bits(bits));
            let want = (1.0..=150.0).contains(&c).then_some((c * 10.0) as u32);
            assert_eq!(tenths_c(Key::FlashHeat, Some(Value::U32(bits))), want, "{bits:#x}");
        }
    }
    let regs = Regs::default();
    if how & 1 == 0 {
        let mgmt = |kind: u64, low: u64| ((kind << 52) | low, 0);
        regs.to_ap.borrow_mut().extend([
            mgmt(1, (12 << 16) | 11),
            mgmt(8, (1 << 51) | (1 << 32) | 0xff),
            mgmt(7, 0x20),
            mgmt(0xb, 0x20),
        ]);
    }
    let mut link = Link::wake(&regs, OwnMemory::beside([RAM].into_iter()), 0);
    let mut now = 0u64;
    for c in data.chunks_exact(10) {
        let m = u64::from_le_bytes(c[..8].try_into().unwrap());
        // Half of them carry the id and the size the last command asked for.
        let answer = ((m & !0xff_ffff) | (regs.last.get() & 0xff_f000), 0x20);
        let any = (m, u64::from(c[8] & 0x3f));
        regs.to_ap.borrow_mut().push_back(if c[8] & 0x80 == 0 { any } else { answer });
        now += u64::from(c[9]) * 5_000_000;
        regs.taken.set(0);
        let r = link.step(now);
        assert!(regs.taken.get() <= MESSAGES_MAX);
        if r.is_err() {
            // Its caller drops it here (smc_service.rs).
            return;
        }
        if let Some(word) = thermal_word(|k| link.got(k)) {
            assert!((2742..=4232).contains(&word), "{word}");
        }
        if let Some(word) = report_word(|k| link.got(k)) {
            let (percent, minutes) = (word & 0xff, word >> 16);
            assert!(word & (1 << 8) != 0 && (percent <= 100 || percent == 0xff));
            let (charged, used) = (word & (1 << 9) != 0, word & (1 << 10) != 0);
            assert!(!(charged && used), "{word:#x}");
            let timed = word & (1 << 13) != 0;
            assert!(!timed || (charged || used) && minutes < 0xffff, "{word:#x}");
            assert!(timed || minutes == 0, "{word:#x}");
            assert!(word & (0b11 << 14) == 0 && word >> 32 == 0, "{word:#x}");
        }
    }
});
