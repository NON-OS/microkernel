// NONOS Operating System (AGPL-3.0-or-later)
//! A coprocessor bring-up over a mailbox and coprocessor that say
//! anything, a domain whose maps and unmaps may fail, and any clock: it
//! never panics and always ends; after a failure exactly the runs it says
//! it kept stay mapped, each with its memory held, and nothing else is.

#![no_main]

use std::cell::RefCell;
use std::collections::BTreeMap;

use apple_proofs::apple::asc_mailbox::*;
use apple_proofs::apple::coproc_memory::*;
use apple_proofs::apple::mtp_bring_up::*;
use libfuzzer_sys::fuzz_target;

struct Scripted<'a>(RefCell<&'a [u8]>);

impl Scripted<'_> {
    fn take(&self, n: usize) -> u64 {
        let mut d = self.0.borrow_mut();
        let mut v = [0u8; 8];
        let k = n.min(d.len());
        v[..k].copy_from_slice(&d[..k]);
        *d = &d[k..];
        u64::from_le_bytes(v)
    }
}

impl AscRegs for &Scripted<'_> {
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
    fn write64(&self, _: AscReg, _: u64) {}
    fn barrier(&self) {}
}

#[derive(Default)]
struct Space {
    maps: BTreeMap<u64, u64>,
    fail: u8,
}

impl DmaSpace for Space {
    fn map(&mut self, iova: u64, pa: u64, _: u64) -> Mapped {
        self.fail = self.fail.rotate_left(1);
        match self.fail & 3 {
            1 => Mapped::No,
            2 => {
                self.maps.insert(iova, pa);
                Mapped::Stranded
            }
            _ => {
                self.maps.insert(iova, pa);
                Mapped::Yes
            }
        }
    }
    fn unmap(&mut self, iova: u64, _: u64) -> bool {
        self.fail = self.fail.rotate_left(1);
        self.fail & 1 == 0 && self.maps.remove(&iova).is_some()
    }
}

#[derive(Default)]
struct Frames(u64, BTreeMap<u64, u64>);

impl DmaFrames for Frames {
    fn take(&mut self, len: u64) -> Option<u64> {
        let pa = 0x8_0000_0000 + self.0;
        self.0 += len;
        self.1.insert(pa, len);
        Some(pa)
    }
    fn write(&mut self, pa: u64, bytes: &[u8]) {
        assert!(self.1.get(&pa).is_some_and(|&l| bytes.len() as u64 <= l), "past the run");
    }
    fn give_back(&mut self, pa: u64, len: u64) {
        assert_eq!(self.1.remove(&pa), Some(len), "memory given back twice");
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_at_checked(2) else { return };
    let regs = Scripted(RefCell::new(rest));
    let space = Space { maps: BTreeMap::new(), fail: head[0] };
    let mut m = CoprocMemory::new(space, Frames::default(), (0, 0x100_0000)).unwrap();
    let (mut now, pace) = (0u64, 1 + (u64::from(head[1]) << 20));
    let mut waking = BringUp::wake(&regs, now);
    let mut steps = 0u64;
    let ended = loop {
        steps += 1;
        assert!(steps <= BRING_UP_NS / pace + 2 + u64::from(BRING_UP_MESSAGES), "it does not end");
        now = now.saturating_add(pace);
        // The last bytes of the script are zeroes, on which it falls silent.
        if regs.0.borrow().is_empty() {
            now = now.max(BRING_UP_NS);
        }
        match waking.step(&mut m, now) {
            Ok(Came::Waking(w)) => waking = w,
            Ok(Came::Up(_)) => break Ok(()),
            Err(f) => break Err(f),
        }
    };
    if let Err(f) = ended {
        assert_eq!(m.space.maps.len(), f.kept, "mapped runs not the ones kept");
        assert_eq!(m.runs().count(), f.kept);
        for pa in m.space.maps.values() {
            assert!(m.frames.1.contains_key(pa), "memory freed while mapped");
        }
    }
});
