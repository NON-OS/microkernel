// NONOS Operating System (AGPL-3.0-or-later)
//! The rings of the ANS over completion memory that says anything, a TCB
//! that may stay and a clock that jumps, under any sequence of reads: no
//! panic; every completion taken is for a tag that was out on the I/O ring,
//! once; its TCB was dropped, then cleared in memory, before its buffer came
//! back; a fault is for good; and no buffer comes back by any other way.

#![no_main]

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use apple_proofs::apple::ans_command::Buffer;
use apple_proofs::apple::ans_namespace::Namespace;
use apple_proofs::apple::ans_queue::{Queues, Rings, SendError};
use apple_proofs::apple::ans_regs::{AnsPort, AnsReg};
use apple_proofs::apple::ans_tags::Ring;
use libfuzzer_sys::fuzz_target;

const AT: u64 = 0x8000_0000;

#[derive(Default)]
struct Port {
    mem: RefCell<BTreeMap<u64, u8>>,
    dropped: Cell<Option<u32>>,
    started: Cell<Option<u32>>,
    sticky: Cell<bool>,
    /// TCBs in memory that name a buffer, by tag.
    named: RefCell<BTreeMap<u8, u64>>,
}

impl AnsPort for Port {
    fn read32(&self, r: AnsReg) -> u32 {
        assert_eq!(r.offset(), 0x28120);
        u32::from(self.sticky.get())
    }
    fn write32(&self, r: AnsReg, value: u32) {
        match r.offset() {
            0x28118 => self.dropped.set(Some(value)),
            0x24910 => self.started.set(Some(value)),
            0x100c => assert!(value < 64 && !self.sticky.get()),
            o => panic!("write at {o:#x}"),
        }
    }
    fn read64(&self, _: AnsReg) -> u64 {
        panic!("no 64-bit register here")
    }
    fn write64(&self, _: AnsReg, _: u64) {
        panic!("no 64-bit register here")
    }
    fn cpu_control(&self) -> u32 {
        0
    }
    fn set_cpu_control(&self, _: u32) {}
    fn reset(&self, _: bool) -> bool {
        true
    }
    fn store(&self, pa: u64, bytes: &[u8]) {
        assert!(pa >= AT && pa + bytes.len() as u64 <= AT + 6 * 0x4000);
        let (run, at) = ((pa - AT) / 0x4000, (pa - AT) % 0x4000);
        assert_ne!(run, 4, "the ring of the controller");
        if run == 5 {
            assert_eq!((at % 128, bytes.len()), (0, 128));
            let prp1 = u64::from_le_bytes(bytes[24..32].try_into().unwrap());
            self.named.borrow_mut().insert((at / 128) as u8, prp1);
            self.named.borrow_mut().retain(|_, p| *p != 0);
        }
    }
    fn load(&self, pa: u64, bytes: &mut [u8]) {
        for (a, b) in (pa..).zip(bytes) {
            *b = self.mem.borrow().get(&a).copied().unwrap_or(0);
        }
    }
    fn load16(&self, pa: u64) -> u16 {
        let mut b = [0; 2];
        self.load(pa, &mut b);
        u16::from_le_bytes(b)
    }
    fn publish(&self) {}
    fn acquire(&self) {}
}

fuzz_target!(|data: &[u8]| {
    let mut page = [0; 192];
    (page[1], page[130]) = (1, 12);
    let n = Namespace::parse(&page).unwrap();
    let (p, mut q) = (Port::default(), Queues::new(Rings::at(AT)));
    let mut out: BTreeMap<u8, u64> = BTreeMap::new();
    let (mut now, mut next, mut faulted, mut slot) = (0u64, AT, None, 0u64);
    for op in data.chunks_exact(4) {
        let v = u16::from_le_bytes([op[1], op[2]]);
        match op[0] % 4 {
            0 => {
                next += 0x1000;
                // SAFETY: the port never writes to the address.
                let b = unsafe { Buffer::new(next, 4096) }.unwrap();
                match q.submit(&p, &n, n.read(3, b).unwrap(), now + u64::from(v)) {
                    Ok(tag) => {
                        assert!(faulted.is_none() && (2..63).contains(&tag));
                        assert_eq!(p.started.take(), Some(u32::from(tag)));
                        assert_eq!(out.insert(tag, next), None, "a tag out twice");
                    }
                    Err((SendError::Fault(f), _)) => assert_eq!(Some(f), faulted),
                    Err((e, _)) => assert!(e == SendError::Busy && out.len() == 61),
                }
            }
            // A completion where the next is read, or anywhere.
            1 => {
                let at = if op[3] & 0x80 == 0 { slot % 64 } else { u64::from(op[3] & 63) };
                let phase = u16::from(slot / 64 % 2 == 0) ^ u16::from(op[3] & 0x40 != 0);
                let base = AT + 4 * 0x4000 + 16 * at + 12;
                let bytes = v.to_le_bytes().into_iter().chain(phase.to_le_bytes());
                p.mem.borrow_mut().extend((base..).zip(bytes));
            }
            2 => now = now.saturating_add(u64::from(v)),
            _ => {
                p.sticky.set(op[3] == 0xff);
                p.dropped.set(None);
                match q.poll(&p, now) {
                    Ok(None) => assert!(faulted.is_none()),
                    Ok(Some(d)) => {
                        assert!(faulted.is_none() && !p.sticky.get() && d.ring == Ring::Io);
                        assert_eq!(p.dropped.get(), Some(u32::from(d.tag)));
                        assert_eq!(d.buffer.map(|b| b.pa()), out.remove(&d.tag));
                        slot += 1;
                    }
                    Err(f) => assert_eq!(*faulted.get_or_insert(f), f, "a fault changed"),
                }
            }
        }
        assert_eq!(q.out(), out.len());
        assert_eq!(*p.named.borrow(), out, "a TCB names a buffer that is not out");
    }
});
