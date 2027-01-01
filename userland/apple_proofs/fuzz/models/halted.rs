// NONOS Operating System (AGPL-3.0-or-later)
//! A coprocessor whose CPU may be halted, its domain and its memory. It says
//! what the script says, and holds the host to the order of the start and of
//! the end: nothing sent to one started here before its first word, and no
//! run unmapped while it runs.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use apple_proofs::apple::asc_cpu::*;
use apple_proofs::apple::asc_mailbox::*;
use apple_proofs::apple::coproc_memory::{DmaFrames, DmaSpace, Mapped};

pub struct Asc<'a> {
    pub script: RefCell<&'a [u8]>,
    control: Cell<u32>,
    found_running: bool,
    heard: Cell<bool>,
}

impl<'a> Asc<'a> {
    /// One found with `control`, whose mailbox says `script`.
    pub fn new(script: &'a [u8], control: u32) -> Self {
        let found_running = control & CPU_RUN != 0;
        let (script, control) = (RefCell::new(script), Cell::new(control));
        Asc { script, control, found_running, heard: Cell::new(false) }
    }
    fn take(&self, n: usize) -> u64 {
        let mut d = self.script.borrow_mut();
        let mut v = [0u8; 8];
        let k = n.min(d.len());
        v[..k].copy_from_slice(&d[..k]);
        *d = &d[k..];
        u64::from_le_bytes(v)
    }
    pub fn running(&self) -> bool {
        self.control.get() & CPU_RUN != 0
    }
}

impl AscRegs for &Asc<'_> {
    fn read32(&self, _: AscReg) -> u32 {
        (self.take(1) as u32 & 3) << 16
    }
    fn read64(&self, r: AscReg) -> u64 {
        self.heard.set(true);
        self.take(if r == I2A_RECV1 { 1 } else { 8 })
    }
    fn write64(&self, _: AscReg, _: u64) {
        assert!(self.found_running || self.heard.get(), "sent before its first word");
    }
    fn barrier(&self) {}
}

impl CpuRegs for &Asc<'_> {
    fn read(&self, r: CpuReg) -> u32 {
        if r == CPU_CONTROL {
            self.control.get()
        } else {
            0
        }
    }
    fn write(&self, r: CpuReg, value: u32) {
        assert!(!self.found_running, "one that ran was written to");
        if r == CPU_CONTROL {
            self.control.set(value);
        }
    }
    fn barrier(&self) {}
}

pub struct Space<'a> {
    asc: &'a Asc<'a>,
    pub maps: BTreeMap<u64, u64>,
    fail: u8,
}

impl<'a> Space<'a> {
    pub fn new(asc: &'a Asc<'a>, fail: u8) -> Self {
        Space { asc, maps: BTreeMap::new(), fail }
    }
}

impl DmaSpace for Space<'_> {
    fn map(&mut self, iova: u64, pa: u64, _: u64) -> Mapped {
        self.fail = self.fail.rotate_left(1);
        if self.fail & 3 == 1 {
            return Mapped::No;
        }
        self.maps.insert(iova, pa);
        if self.fail & 3 == 2 {
            Mapped::Stranded
        } else {
            Mapped::Yes
        }
    }
    fn unmap(&mut self, iova: u64, _: u64) -> bool {
        self.fail = self.fail.rotate_left(1);
        assert!(self.asc.found_running || !self.asc.running(), "unmapped under a running CPU");
        self.fail & 1 == 0 && self.maps.remove(&iova).is_some()
    }
}

/// The bytes given so far, and each run held with its length.
#[derive(Default)]
pub struct Frames(u64, pub BTreeMap<u64, u64>);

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
