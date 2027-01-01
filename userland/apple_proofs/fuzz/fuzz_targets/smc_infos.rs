// NONOS Operating System (AGPL-3.0-or-later)
//! The SMC session of the kernel with the region of the shared buffer known,
//! under any answers and clock: no panic; nothing but reads of four bytes
//! or less and questions about a key goes out after INITIALIZE, a key that is
//! not polled only as a question; and a buffer that is used lies in the region,
//! in one page.

#![no_main]

use apple_proofs::apple::asc_mailbox::{
    AscReg, AscRegs, A2I_SEND0, A2I_SEND1, CONTROL_EMPTY, I2A_CONTROL, I2A_RECV0,
};
use apple_proofs::apple::smc_infos::PAD_LINE;
use apple_proofs::apple::smc_link::{Link, Told};
use apple_proofs::apple::smc_own_memory::OwnMemory;
use libfuzzer_sys::fuzz_target;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

const RAM: (u64, u64) = (0x100_0000_0000, 0x4_0000_0000);
const REGION: (u64, u64) = (0x3_8de0_0000, 0x12_0000);

#[derive(Default)]
struct Regs {
    to_ap: RefCell<VecDeque<(u64, u64)>>,
    first: Cell<u64>,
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
        q.pop_front().unwrap().1
    }

    fn write64(&self, r: AscReg, v: u64) {
        if r == A2I_SEND0 {
            self.first.set(v);
        }
        if r != A2I_SEND1 || v as u8 != 0x20 {
            return;
        }
        let m = self.first.replace(0);
        let (size, key) = ((m >> 16) as u16, (m >> 32) as u32);
        match m as u8 {
            0x17 => assert_eq!(self.last.get(), 0, "once, and first"),
            0x10 => assert!((1..=4).contains(&size) && key != PAD_LINE),
            0x13 => assert_eq!(size, 0),
            cmd => panic!("command {cmd:#x}"),
        }
        self.last.set(m);
    }

    fn barrier(&self) {}
}

fuzz_target!(|data: &[u8]| {
    let Some((at, data)) = data.split_first_chunk::<4>() else { return };
    let regs = Regs::default();
    let mgmt = |kind: u64, low: u64| ((kind << 52) | low, 0);
    regs.to_ap.borrow_mut().extend([
        mgmt(1, (12 << 16) | 11),
        mgmt(8, (1 << 51) | (1 << 32) | 0xff),
        mgmt(7, 0x20),
        mgmt(0xb, 0x20),
    ]);
    let mut link = Link::wake(&regs, OwnMemory::beside([RAM].into_iter()), 0).within(Some(REGION));
    let buffer = REGION.0 - 0x1_0000 + u64::from(u32::from_le_bytes(*at) % 0x16_0000);
    let (mut now, mut up) = (0u64, false);
    for c in data.chunks(2) {
        let last = regs.last.get();
        if last as u8 == 0x17 && !up {
            regs.to_ap.borrow_mut().push_back((buffer, 0x20));
        } else if last != 0 {
            // Most are the answer of the command out; the rest refuse it,
            // notify, or are of another id.
            let odd = [0, 0, 0, 0, 0x84, 0x18, 1 << 12, 0];
            let m = (last & 0xf_f000) ^ odd[usize::from(c[0] & 7)];
            if c[0] & 7 != 7 {
                regs.to_ap.borrow_mut().push_back((m | u64::from(c[0]) << 32, 0x20));
            }
        }
        now += u64::from(c.get(1).copied().unwrap_or(1)) * 3_000_000;
        for _ in 0..4 {
            let Ok(told) = link.step(now) else { return };
            let _ = link.asked();
            if told == Told::Up {
                up = true;
                link.ask_infos();
            }
            if told == Told::Nothing {
                break;
            }
        }
        if let Some(at) = link.placed() {
            assert!(at == buffer && at >= REGION.0 && at + 0x4000 <= REGION.0 + REGION.1);
            assert!(at % 0x4000 <= 0x3000);
        }
    }
});
