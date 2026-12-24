// NONOS Operating System (AGPL-3.0-or-later)
//! A model ANS: its NVMe and NVMMU registers and the commands it runs,
//! written from the register facts of Linux (drivers/nvme/host/apple.c) as
//! plain numbers, not from the constants of the driver. It panics on what
//! could harm the disk: a command to a namespace but the first, any I/O
//! opcode but a read, an admin command but the three of a start, DMA the TCB
//! does not allow, a doorbell before its memory is published, and a tag
//! started while its TCB still stands.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};

#[derive(Default)]
pub struct Machine {
    pub mem: RefCell<BTreeMap<u64, u8>>,
    pub regs: RefCell<BTreeMap<u32, u64>>,
    pub log: RefCell<Vec<(u32, u64)>>,
    pub dirty: Cell<bool>,
    /// A phase was read, and no barrier has followed it.
    pub unfenced: Cell<bool>,
    pub ready: Cell<bool>,
    /// Tags with a standing TCB: (admin, tag).
    pub tcbs: RefCell<Vec<(bool, u32)>>,
    /// Completions written, of the admin and the I/O ring.
    pub written: RefCell<[u32; 2]>,
    /// I/O commands wait here while `hold` is set.
    pub hold: Cell<bool>,
    pub waiting: RefCell<VecDeque<u32>>,
    pub disk: RefCell<BTreeMap<u64, u8>>,
    pub cpu: Cell<u32>,
}

pub const BLOCKS: u64 = 1000;

/// The machine as a port.
#[derive(Clone, Copy)]
pub struct Dev<'a>(pub &'a Machine);

impl Machine {
    pub fn reg(&self, at: u32) -> u64 {
        self.regs.borrow().get(&at).copied().unwrap_or(0)
    }

    pub fn bytes(&self, pa: u64, n: u64) -> Vec<u8> {
        let m = self.mem.borrow();
        (pa..pa + n).map(|a| m.get(&a).copied().unwrap_or(0)).collect()
    }

    pub fn put(&self, pa: u64, bytes: &[u8]) {
        self.mem.borrow_mut().extend((pa..).zip(bytes.iter().copied()));
    }

    /// Write a completion in the next slot of a ring.
    pub fn complete(&self, admin: bool, tag: u16, status: u16) {
        let (ring, depth) = if admin { (self.reg(0x30), 2) } else { (self.reg(0xf001), 64) };
        let n = self.written.borrow()[usize::from(!admin)];
        self.written.borrow_mut()[usize::from(!admin)] += 1;
        let phase = 1 - (n / depth % 2) as u16;
        let mut b = [0; 16];
        b[12..14].copy_from_slice(&tag.to_le_bytes());
        b[14..16].copy_from_slice(&(status << 1 | phase).to_le_bytes());
        self.put(ring + 16 * u64::from(n % depth), &b);
    }

    /// Finish the I/O command that has waited longest.
    pub fn finish_one(&self) -> bool {
        let Some(tag) = self.waiting.borrow_mut().pop_front() else { return false };
        // A command whose TCB was dropped reaches no memory.
        if self.tcbs.borrow().contains(&(false, tag)) {
            self.run_io(tag);
        }
        true
    }
}
