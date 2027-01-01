// NONOS Operating System (AGPL-3.0-or-later)
//! A model ANS: its NVMe and NVMMU registers and the commands it runs,
//! written from the register facts of Linux (drivers/nvme/host/apple.c) as
//! plain numbers, not from the constants of the driver. It panics on what
//! could harm the disk: a command to a namespace but the first, any I/O
//! opcode but a read, an admin command but the three of a start, DMA the TCB
//! does not allow, a doorbell before its memory is published, and a tag
//! started while its TCB still stands. `ans_model_iop.rs` has its coprocessor and SART.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};

use crate::apple::coproc_memory_types::DmaFrames;

/// What goes wrong, once armed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Break {
    ResetHold,
    ResetRelease,
    NoWindow,
    NoHello,
    /// The crash log asked for again, in the handshake or once live.
    Crash,
    /// RTKit names the address of its buffer itself.
    OwnAddress,
    NoSleep,
    /// Crashed once the controller is off, before it sleeps.
    CrashQuiet,
    NoBootStatus,
    Enabled,
    /// CAP or CSTS reads all ones, as from a window that went away.
    DeadCap,
    DeadStatus,
    /// The SART keeps the size of an entry and not its address.
    SartSticks,
    ShallowQueue,
    BigPages,
    NoNvm,
    NeverReady,
    Fatal,
    NeverShut,
    NeverOff,
    /// The command of this opcode: no answer, a failure, another tag,
    /// or a TCB that stays.
    Silent(u8),
    Status(u8),
    WrongTag(u8),
    Sticky(u8),
    NoBlocks,
}

#[derive(Default)]
pub struct Machine {
    pub broken: Cell<Option<Break>>,
    /// The pages written, by number; any other reads as zeros.
    pub mem: RefCell<BTreeMap<u64, Box<[u8; 4096]>>>,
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
    /// The whole disk, when a test gives one; `disk` is then not read.
    pub image: RefCell<Vec<u8>>,
    /// Its size in blocks, when not BLOCKS.
    pub size: Cell<Option<u64>>,
    /// A block whose read fails with this status.
    pub bad: Cell<Option<(u64, u16)>>,
    /// A block whose read is said to be done and writes nothing.
    pub lie: Cell<Option<u64>>,
    /// No memory is left to take.
    pub full: Cell<bool>,
    pub cpu: Cell<u32>,
    pub held: Cell<bool>,
    pub sart: RefCell<BTreeMap<u32, u32>>,
    pub to_ap: RefCell<VecDeque<(u64, u64)>>,
    pub first: Cell<u64>,
    pub asleep: Cell<bool>,
}

pub const BLOCKS: u64 = 1000;

/// The machine as a port, a mailbox and a SART.
#[derive(Clone, Copy)]
pub struct Dev<'a>(pub &'a Machine);

/// The memory of the machine, given back only when nothing can reach it.
pub struct Frames<'a> {
    pub m: &'a Machine,
    pub out: BTreeMap<u64, u64>,
    next: u64,
}

impl DmaFrames for Frames<'_> {
    fn take(&mut self, len: u64) -> Option<u64> {
        if self.m.full.get() {
            return None;
        }
        let pa = 0x8_0000_0000 + self.next;
        self.next += len;
        self.m.dirty.set(true);
        self.out.insert(pa, len);
        Some(pa)
    }

    fn write(&mut self, _pa: u64, _bytes: &[u8]) {
        panic!("the SSD is lent no file");
    }
    fn give_back(&mut self, pa: u64, len: u64) {
        assert_eq!(self.out.remove(&pa), Some(len), "memory given back twice or wrong");
        assert!(!self.m.sart_lets(pa, len), "given back while the SART allows it");
        let rings = len == 7 * 0x4000;
        assert!(!rings || !self.m.ready.get(), "the rings given back while it is on");
    }
}

impl Machine {
    pub fn frames(&self) -> Frames<'_> {
        Frames { m: self, out: BTreeMap::new(), next: 0 }
    }

    pub fn is(&self, b: Break) -> bool {
        self.broken.get() == Some(b)
    }

    pub fn reg(&self, at: u32) -> u64 {
        self.regs.borrow().get(&at).copied().unwrap_or(0)
    }

    pub fn bytes(&self, pa: u64, n: u64) -> Vec<u8> {
        let (m, mut out) = (self.mem.borrow(), Vec::with_capacity(n as usize));
        while out.len() < n as usize {
            let at = pa + out.len() as u64;
            let from = (at % 4096) as usize;
            let run = from..4096.min(from + n as usize - out.len());
            match m.get(&(at / 4096)) {
                Some(page) => out.extend_from_slice(&page[run]),
                None => out.resize(out.len() + run.len(), 0),
            }
        }
        out
    }

    pub fn put(&self, pa: u64, bytes: &[u8]) {
        let (mut m, mut done) = (self.mem.borrow_mut(), 0);
        while done < bytes.len() {
            let at = pa + done as u64;
            let from = (at % 4096) as usize;
            let run = (4096 - from).min(bytes.len() - done);
            let page = m.entry(at / 4096).or_insert_with(|| Box::new([0; 4096]));
            page[from..from + run].copy_from_slice(&bytes[done..done + run]);
            done += run;
        }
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
