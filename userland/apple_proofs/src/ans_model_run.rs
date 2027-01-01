// NONOS Operating System (AGPL-3.0-or-later)
//! The model ANS (ans_model.rs) running what its doorbells name: the entry
//! and the TCB read from memory and held against each other.

use crate::ans_model::{Break, Machine, BLOCKS};

struct Cmd {
    opcode: u8,
    nsid: u32,
    prp1: u64,
    prp2: u64,
    dwords: [u32; 3],
}

impl Machine {
    /// The command of a tag, once its TCB allows what it names.
    fn fetch(&self, sq: u64, tcb: u64, tag: u32) -> Cmd {
        let s = self.bytes(sq + 64 * u64::from(tag), 64);
        let t = self.bytes(tcb + 128 * u64::from(tag), 128);
        let d = |at: usize| u32::from_le_bytes(s[at..at + 4].try_into().unwrap());
        let q = |at: usize| u64::from_le_bytes(s[at..at + 8].try_into().unwrap());
        assert_eq!((u32::from(s[2]), s[3], s[1]), (tag, 0, 0), "the tag is the command id");
        assert_eq!((t[0], u32::from(t[2])), (0, tag));
        assert_eq!(t[24..40], s[24..40], "the TCB allows the pages of the command");
        assert_eq!(t[4..6], s[48..50], "and its length");
        let c = Cmd {
            opcode: s[0],
            nsid: d(4),
            prp1: q(24),
            prp2: q(32),
            dwords: [d(40), d(44), d(48)],
        };
        assert_ne!(c.prp1, 0);
        let way = [1, 2][usize::from(c.opcode & 1)];
        assert_eq!(t[1], way, "the direction of the DMA");
        assert!(s[8..24].iter().chain(&s[52..]).all(|&b| b == 0));
        c
    }

    fn start(&self, admin: bool, tag: u32) {
        assert!(self.ready.get() && !self.dirty.get(), "a doorbell too early");
        let mut t = self.tcbs.borrow_mut();
        assert!(t.iter().all(|&(_, o)| o != tag), "tag {tag} started while its TCB stands");
        t.push((admin, tag));
    }

    pub fn admin_bell(&self, tag: u32) {
        self.start(true, tag);
        assert_eq!(tag, 0, "the admin ring has two slots and one tag");
        let c = self.fetch(self.reg(0x28), self.reg(0x28108), tag);
        match (c.opcode, c.nsid) {
            (6, 1) => {
                assert_eq!(c.dwords, [0; 3]);
                let mut page = [0; 4096];
                if !self.is(Break::NoBlocks) {
                    page[..8].copy_from_slice(&self.size.get().unwrap_or(BLOCKS).to_le_bytes());
                }
                page[128 + 2] = 12;
                self.put(c.prp1, &page);
            }
            (5, 0) => {
                assert_eq!(c.dwords, [63 << 16 | 1, 3, 0]);
                self.regs.borrow_mut().insert(0xf001, c.prp1);
            }
            (1, 0) => {
                assert_ne!(self.reg(0xf001), 0, "the submission ring before the completion ring");
                assert_eq!(c.dwords, [63 << 16 | 1, 1 << 16 | 1, 0]);
                self.regs.borrow_mut().insert(0xf002, c.prp1);
            }
            other => panic!("admin command {other:?}"),
        }
        match self.broken.get() {
            Some(Break::Silent(o)) if o == c.opcode => {}
            Some(Break::WrongTag(o)) if o == c.opcode => self.complete(true, 5, 0),
            Some(Break::Status(o)) if o == c.opcode => self.complete(true, 0, 0x4002),
            _ => self.complete(true, 0, 0),
        }
    }

    pub fn io_bell(&self, tag: u32) {
        self.start(false, tag);
        assert!((2..63).contains(&tag), "an I/O tag");
        self.waiting.borrow_mut().push_back(tag);
        if !self.hold.get() {
            self.finish_one();
        }
    }

    pub fn run_io(&self, tag: u32) {
        let c = self.fetch(self.reg(0xf002), self.reg(0x28110), tag);
        assert_eq!((c.opcode, c.nsid), (2, 1), "only a read, and of namespace 1");
        let lba = u64::from(c.dwords[0]) | u64::from(c.dwords[1]) << 32;
        let blocks = u64::from(c.dwords[2]) + 1;
        let page = |i: u64| [c.prp1, c.prp2][i as usize];
        assert!(lba + blocks <= self.size.get().unwrap_or(BLOCKS));
        let names = |b: u64| (lba..lba + blocks).contains(&b);
        if let Some((_, status)) = self.bad.get().filter(|&(b, _)| names(b)) {
            return self.complete(false, tag as u16, status);
        }
        for i in (0..blocks).filter(|_| !self.lie.get().is_some_and(names)) {
            assert!(page(i) != 0 && page(i) % 4096 == 0);
            let image = self.image.borrow();
            if let Some(block) = image.chunks(4096).nth((lba + i) as usize) {
                self.put(page(i), block);
                continue;
            }
            let disk = self.disk.borrow();
            self.put(page(i), &[disk.get(&(lba + i)).copied().unwrap_or(0)]);
        }
        match self.broken.get() {
            Some(Break::Silent(2)) => {}
            Some(Break::WrongTag(2)) => self.complete(false, 63, 0),
            Some(Break::Status(2)) => self.complete(false, tag as u16, 0x281),
            _ => self.complete(false, tag as u16, 0),
        }
    }
}
