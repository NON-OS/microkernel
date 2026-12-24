// NONOS Operating System (AGPL-3.0-or-later)
//! The whole ANS, from its reset to live, reads and a stop, over the model
//! machine of the tests with a device that lies: completions of any content,
//! a controller that reads as gone or failed, a TCB that stays, SART
//! registers that read as anything, any mailbox words, a machine broken in
//! one way of the tests and a coprocessor that may crash. The model panics
//! on a command that is not a read of namespace 1 or a step of the start, and
//! on memory given back while the SART still allows it. Beyond that: no
//! panic, every start comes down, and the SART keeps no entry of this kernel
//! that it does not also hold the memory of.

#![no_main]

use std::cell::Cell;

use apple_proofs::apple;
use apple_proofs::apple::aic::Regs;
use apple_proofs::apple::ans_command::Buffer;
use apple_proofs::apple::ans_regs::{AnsModel, AnsPort, AnsReg};
use apple_proofs::apple::ans_start::{Ans, Phase};
use apple_proofs::apple::asc_mailbox::{AscReg, AscRegs};
use apple_proofs::apple::sart::Sart;
use apple_proofs::apple::sart_memory::SartMemory;
use libfuzzer_sys::fuzz_target;

#[path = "../../src/ans_model.rs"]
mod ans_model;
#[path = "../../src/ans_model_iop.rs"]
mod ans_model_iop;
#[path = "../../src/ans_model_port.rs"]
mod ans_model_port;
#[path = "../../src/ans_model_run.rs"]
mod ans_model_run;

use ans_model::Break::*;
use ans_model::{Dev, Machine};

/// The machine, and the bytes that say when its device lies and how.
#[derive(Clone, Copy)]
struct Liar<'a> {
    dev: Dev<'a>,
    lies: &'a Cell<&'a [u8]>,
    /// The kernel was told what the model never says, and may answer it.
    lost: &'a Cell<bool>,
}

impl Liar<'_> {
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

fuzz_target!(|data: &[u8]| {
    let Some((head, lies)) = data.split_at_checked(4) else { return };
    let (m, lies, lost) = (Machine::default(), Cell::new(lies), Cell::new(false));
    let dev = Liar { dev: Dev(&m), lies: &lies, lost: &lost };
    let chip = [&b"apple,t8103-nvme-ans2"[..], b"apple,t8132-nvme-ans2"][usize::from(head[0] & 1)];
    let at = [6, 5, 1][usize::from(head[3] % 3)];
    let broken = [
        NoHello,
        OwnAddress,
        NoSleep,
        CrashQuiet,
        NoBootStatus,
        Enabled,
        NeverReady,
        Fatal,
        NeverOff,
        NoBlocks,
        Silent(at),
        Status(at),
        WrongTag(at),
        Sticky(at),
    ];
    m.broken.set(broken.get(usize::from(head[3] / 3)).copied());
    let sart = Sart::probe(dev, b"apple,t6000-sart").unwrap();
    let memory = SartMemory::new(sart, m.frames());
    let mut a = Ans::new(dev, dev, AnsModel::select(chip).unwrap(), memory, 0).unwrap();
    let (mut now, mut next, mut sent, mut back) = (0, 0x9000_0000, 0, 0);
    for turn in 0..60_000 {
        now += 8 + u64::from(head[1] & 0x7f);
        match a.advance(now) {
            Phase::Live => {
                m.hold.set(head[2] & 1 != 0);
                next += 0x2000;
                // SAFETY: the address is a number to the model machine.
                let b = unsafe { Buffer::new(next, 4096) }.unwrap();
                if let Some(Ok(c)) = a.namespace().map(|n| n.read(7, b)) {
                    sent += u32::from(a.submit(c, now + u64::from(head[2])).is_ok());
                }
                if head[2] == 0xff && turn % 64 == 63 {
                    m.crash();
                }
                if turn % 3 == 0 {
                    m.finish_one();
                }
                back += u32::from(matches!(a.poll(now), Ok(Some(d)) if d.buffer.is_some()));
                if lies.get().is_empty() {
                    a.stop(now);
                }
            }
            Phase::Down => {
                let ended = a.ended().unwrap();
                while a.take_back().is_some() {
                    back += 1;
                }
                assert!(back == sent || back < sent && ended.rings_kept, "{back} of {sent}");
                let held = a.memory().frames().out.len();
                assert_eq!(held, ended.kept + usize::from(ended.rings_kept));
                assert!(a.memory().sart.held() <= ended.kept);
                return;
            }
            _ => {}
        }
    }
    panic!("never came down: {:?}", a.phase());
});
